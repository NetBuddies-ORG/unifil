//! Times the native core on the reference project: what the desktop shell asks of it when it opens the project,
//! answers a click, saves and exports the PDF. Every request goes through `Engine::dispatch`, the only door the
//! shells use; the breakdown below calls the public pieces the engine is made of.
//!
//! `cargo run --release -p unifil-perf --bin bench_core -- [fixture] [repetitions] [screen]`
//! `screen` (`Request::Show`, default `home`): the view carries the dossier on `dossier`, one level's plan on `plan`.
//! Release mode of the workspace (`opt-level = "z"`, LTO): the same code generation as the shipped application.

use core_model::{dossier, file, labels, layout, listing, pdf, plan, rules, symbols, Engine};
use std::hint::black_box;
use std::time::{Duration, Instant};
use unifil_perf::stats;

const WARMUP: usize = 3;

fn time<T>(n: usize, mut f: impl FnMut() -> T) -> unifil_perf::Stats {
    for _ in 0..WARMUP {
        black_box(f());
    }
    let samples: Vec<Duration> = (0..n)
        .map(|_| {
            let t = Instant::now();
            black_box(f());
            t.elapsed()
        })
        .collect();
    stats(&samples)
}

fn ok(reply: &str) -> bool {
    reply.contains("\"ok\":true")
}

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .unwrap_or_else(|| format!("{}/fixtures/reference.unifil", env!("CARGO_MANIFEST_DIR")));
    let n: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(30);
    let screen = args.next().unwrap_or_else(|| String::from("home"));
    let show = serde_json::json!({ "op": "show", "screen": screen }).to_string();
    let text = std::fs::read_to_string(&path).expect("read the fixture");
    let open = serde_json::json!({ "op": "open", "file": text }).to_string();

    println!(
        "fixture {path} ({} octets), {n} répétitions après {WARMUP} d'échauffement, écran {screen}",
        text.len()
    );

    // Opening, as `open_path` in src-tauri: read the file from disk, then `open`, then the thumbnail of `remember`.
    let mut e = Engine::new();
    assert!(ok(&e.dispatch(&show)), "unknown screen {screen}");
    println!(
        "lecture disque (read_to_string)    {}",
        time(n, || std::fs::read_to_string(&path).unwrap())
    );
    println!(
        "file::read (analyse + validation)  {}",
        time(n, || file::read(&text).unwrap())
    );
    println!(
        "dispatch open (réponse complète)   {}",
        time(n, || {
            let r = e.dispatch(&open);
            assert!(ok(&r));
            r
        })
    );
    let reply = e.dispatch(&open);
    println!("  taille de la réponse open : {} octets", reply.len());
    println!(
        "dispatch thumbnail (après open)    {}",
        time(n, || e.dispatch(r#"{"op":"thumbnail"}"#))
    );

    // What each reply recomputes: the whole view.
    let doc = e.document().clone();
    println!(
        "Engine::view()                     {}",
        time(n, || e.view())
    );
    let view = e.view();
    println!(
        "serde_json::to_string(view)        {}",
        time(n, || serde_json::to_string(&view).unwrap())
    );
    let lab = labels::compute(&doc);
    let pages = layout::printed(&doc, &lab);
    let rows = listing::rows(&doc, &lab);
    let texts = dossier::Texts::new();
    println!(
        "  labels::compute                  {}",
        time(n, || labels::compute(&doc))
    );
    println!(
        "  layout::unifilaire               {}",
        time(n, || layout::unifilaire(&doc, &lab))
    );
    println!(
        "  layout::printed                  {}",
        time(n, || layout::printed(&doc, &lab))
    );
    println!(
        "  listing::rows                    {}",
        time(n, || listing::rows(&doc, &lab))
    );
    println!(
        "  dossier::sheets                  {}",
        time(n, || dossier::sheets(&doc, &pages, &rows, &texts))
    );
    println!(
        "  plan::scenes                     {}",
        time(n, || plan::scenes(&doc, &lab, &Default::default()))
    );
    println!(
        "  rules::check                     {}",
        time(n, || rules::check(&doc))
    );
    println!(
        "  symbols::for_document            {}",
        time(n, || symbols::for_document(&doc))
    );
    println!(
        "  Document::clone (pile annuler)   {}",
        time(n, || doc.clone())
    );

    // One click: a command, then the whole reply. Alternating values so that each one changes the document.
    let lighting = doc
        .circuits
        .iter()
        .find(|c| c.items().any(|p| p.kind == "light"))
        .unwrap()
        .id;
    let mut amps = [10, 16].iter().cycle();
    println!(
        "dispatch apply SetBreaker          {}",
        time(n, || {
            let r = e.dispatch(&format!(r#"{{"op":"apply","command":{{"type":"set_breaker","circuit":{lighting},"amps":{}}}}}"#, amps.next().unwrap()));
            assert!(ok(&r), "{}", &r[..200]);
            r
        })
    );
    let placement = doc.floors[1].placements[5].id;
    let mut x = [1500, 1510].iter().cycle();
    println!(
        "dispatch apply MovePlacement       {}",
        time(n, || {
            let r = e.dispatch(&format!(r#"{{"op":"apply","command":{{"type":"move_placement","placement":{placement},"x":{},"y":1500}}}}"#, x.next().unwrap()));
            assert!(ok(&r), "{}", &r[..200]);
            r
        })
    );
    println!(
        "dispatch undo                      {}",
        time(n, || e.dispatch(r#"{"op":"undo"}"#))
    );
    println!(
        "dispatch get                       {}",
        time(n, || e.dispatch(r#"{"op":"get"}"#))
    );

    // Saving and exporting.
    let mut e = Engine::new();
    assert!(ok(&e.dispatch(&show)));
    assert!(ok(&e.dispatch(&open)));
    println!(
        "dispatch save (fichier + vue)      {}",
        time(n, || e.dispatch(r#"{"op":"save"}"#))
    );
    println!(
        "file::write                        {}",
        time(n, || file::write(&doc))
    );
    println!(
        "dispatch pdf (PDF + vue)           {}",
        time(n, || e.dispatch(r#"{"op":"pdf"}"#))
    );
    println!(
        "pdf::document seul                 {}",
        time(n, || pdf::document(
            &dossier::sheets(&doc, &pages, &rows, &texts),
            &pages,
            &texts,
            doc.meta.a3,
            &doc.meta.address,
            &Default::default()
        ))
    );
    // What src-tauri adds around the core: `export_pdf` and `remember` read the reply back as a `serde_json::Value`.
    println!(
        "export_pdf : dispatch pdf + Value  {}",
        time(n, || serde_json::from_str::<serde_json::Value>(
            &e.dispatch(r#"{"op":"pdf"}"#)
        )
        .unwrap())
    );
    println!(
        "open_path : open + Value + vignette {}",
        time(n, || {
            let v = serde_json::from_str::<serde_json::Value>(&e.dispatch(&open)).unwrap();
            (v, e.dispatch(r#"{"op":"thumbnail"}"#))
        })
    );
    let r: serde_json::Value = serde_json::from_str(&e.dispatch(r#"{"op":"pdf"}"#)).unwrap();
    let pdf = r["file"].as_str().unwrap();
    println!(
        "  PDF : {} octets, {} pages (\"/Type /Page\" hors /Pages)",
        pdf.len(),
        pdf.matches("/Type /Page\n").count()
            + pdf.matches("/Type /Page ").count()
            + pdf.matches("/Type /Page/").count()
    );
    std::fs::write(std::env::temp_dir().join("unifil-reference.pdf"), pdf).ok();
}
