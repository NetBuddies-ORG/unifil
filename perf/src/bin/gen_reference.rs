//! Writes the reference project to `perf/fixtures/reference.unifil` (or the path given), then reads it back
//! through `file::read` and the engine, as the application does.
//!
//! `cargo run --release -p unifil-perf --bin gen_reference`

use core_model::{file, Engine};

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| format!("{}/fixtures/reference.unifil", env!("CARGO_MANIFEST_DIR")));
    let doc = unifil_perf::reference();
    let text = file::write(&doc);
    let back = file::read(&text)
        .unwrap_or_else(|e| panic!("the core refuses the reference project: {e:?}"));
    assert_eq!(back, doc);
    let mut engine = Engine::new();
    // The sheets are only composed on the dossier screen (docs/adr/0015-vue-par-ecran.md).
    engine.dispatch(r#"{"op":"show","screen":"dossier"}"#);
    let reply = engine.dispatch(&serde_json::json!({ "op": "open", "file": text }).to_string());
    let v: serde_json::Value = serde_json::from_str(&reply).expect("JSON reply");
    assert_eq!(v["ok"], true, "{}", &reply[..reply.len().min(300)]);
    let findings = v["view"]["findings"].as_array().map(|f| {
        f.iter()
            .map(|x| {
                format!(
                    "{}:{}",
                    x["severity"].as_str().unwrap_or("?"),
                    x["code"].as_str().unwrap_or("?")
                )
            })
            .collect::<Vec<_>>()
    });
    std::fs::write(&path, &text).expect("write the fixture");
    println!("{path}: {} octets", text.len());
    println!("{}", unifil_perf::census(&doc));
    println!("constats du cœur : {findings:?}");
    println!(
        "feuilles du dossier : {}",
        v["view"]["sheets"].as_array().map_or(0, |s| s.len())
    );
}
