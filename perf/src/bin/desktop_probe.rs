//! Launches the desktop application (release build) and observes it from outside, without changing it (macOS).
//!
//! `cargo run --release -p unifil-perf --bin desktop_probe -- <app binary> <work dir> [runs] [idle seconds] [--open]`
//!
//! Without `--open` the binary is started directly by this program: macOS does not bring its window to the front,
//! and a window hidden behind others is not drawn by WebKit. With `--open` it is started by LaunchServices
//! (`open -n -F --env HOME=… -a Unifil.app`), like a double-click in the Finder: the window comes to the front.
//!
//! The application keeps its state in the configuration folder (`src-tauri/src/main.rs`). Each run gets its own
//! `HOME` under `<work dir>`, so the person's own recent projects are never touched, and the fixture is copied
//! there (an automatic save would write the copy).
//!
//! Signals used, both written by the shell itself:
//! - "interface ready": the interface calls `startup` once it has its first view (`App.svelte`, `onMount`), and
//!   `startup` removes `session.lock`. A `session.lock` naming a missing file is put there before the launch:
//!   its disappearance is the moment the interface called the shell.
//! - "project open": with a `.unifil` argument, `startup` opens it (`open_path`: read, `open`, recent list,
//!   thumbnail) then writes its path into `session.lock`.
//!
//! Neither signal sees the paint that follows in the web view: that part is not measured here.
//!
//! Memory: the main process plus the WebKit processes that appeared with it (WebContent, Networking, GPU), read
//! with `footprint` (physical footprint, what Activity Monitor shows as "Memory") and `ps` (RSS).
//! Processor at rest: CPU time of the same processes (`ps -o time`) over the idle period.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use unifil_perf::stats;

const CONFIG: &str = "Library/Application Support/be.unifil.app";
const WEBKIT: [&str; 3] = [
    "com.apple.WebKit.WebContent",
    "com.apple.WebKit.Networking",
    "com.apple.WebKit.GPU",
];

fn processes() -> Vec<(u32, String)> {
    let out = Command::new("ps")
        .args(["-axo", "pid=,comm="])
        .output()
        .expect("ps");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            let (pid, comm) = l.split_once(' ')?;
            Some((pid.parse().ok()?, comm.trim().to_string()))
        })
        .collect()
}

fn webkit_pids() -> BTreeSet<u32> {
    processes()
        .into_iter()
        .filter(|(_, c)| WEBKIT.iter().any(|w| c.ends_with(w)))
        .map(|(p, _)| p)
        .collect()
}

fn name_of(pid: u32) -> String {
    processes()
        .into_iter()
        .find(|(p, _)| *p == pid)
        .map(|(_, c)| c.rsplit('/').next().unwrap_or("").to_string())
        .unwrap_or_default()
}

/// Physical footprint in bytes, as `footprint` prints it ("phys_footprint: 12 MB" or the summary line).
fn footprint(pid: u32) -> Option<f64> {
    let out = Command::new("footprint")
        .args(["-p", &pid.to_string()])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    // Summary line: "unifil-desktop [123]: 64-bit    Footprint: 45 MB (16384 bytes per page)"
    let line = text.lines().find(|l| l.contains("Footprint:"))?;
    let rest = line.split("Footprint:").nth(1)?.trim();
    let mut parts = rest.split_whitespace();
    let value: f64 = parts.next()?.parse().ok()?;
    let unit = parts.next()?;
    Some(
        value
            * match unit {
                "KB" => 1024.0,
                "MB" => 1024.0 * 1024.0,
                "GB" => 1024.0 * 1024.0 * 1024.0,
                _ => 1.0,
            },
    )
}

fn rss(pid: u32) -> Option<f64> {
    let out = Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<f64>()
        .ok()
        .map(|kb| kb * 1024.0)
}

/// Cumulative CPU time in seconds ("M:SS.cc" or "H:MM:SS.cc").
fn cpu_time(pid: u32) -> Option<f64> {
    let out = Command::new("ps")
        .args(["-o", "time=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    let t = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if t.is_empty() {
        return None;
    }
    Some(t.split(':').fold(0.0, |acc, part| {
        acc * 60.0 + part.parse::<f64>().unwrap_or(0.0)
    }))
}

struct Run {
    ready: Option<Duration>,
    opened: Option<Duration>,
    child: Option<Child>,
    main: u32,
    pids: Vec<u32>,
    front: String,
}

/// The name of the application in front, as LaunchServices reports it.
fn front_app() -> String {
    let asn = Command::new("lsappinfo")
        .arg("front")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let info = Command::new("lsappinfo")
        .args(["info", "-only", "name", &asn])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    info.split('"').nth(1).unwrap_or("?").to_string()
}

fn app_pids(binary: &Path) -> BTreeSet<u32> {
    let b = binary.display().to_string();
    processes()
        .into_iter()
        .filter(|(_, c)| *c == b)
        .map(|(p, _)| p)
        .collect()
}

fn launch(
    app: &Path,
    home: &Path,
    project: Option<&Path>,
    timeout: Duration,
    via_open: bool,
) -> Run {
    let config = home.join(CONFIG);
    fs::create_dir_all(&config).expect("config dir");
    let lock = config.join("session.lock");
    fs::write(&lock, home.join("absent.unifil").display().to_string()).expect("session.lock");
    let before = webkit_pids();
    let before_app = app_pids(app);
    let bundle = app
        .ancestors()
        .nth(3)
        .expect("<bundle>.app/Contents/MacOS/<binary>")
        .to_path_buf();
    let mut cmd = if via_open {
        let mut c = Command::new("open");
        c.args(["-n", "-F", "--env"])
            .arg(format!("HOME={}", home.display()))
            .arg("-a")
            .arg(&bundle);
        if let Some(p) = project {
            c.arg("--args").arg(p);
        }
        c
    } else {
        let mut c = Command::new(app);
        c.env("HOME", home);
        if let Some(p) = project {
            c.arg(p);
        }
        c
    };
    let t0 = Instant::now();
    let mut child = Some(cmd.spawn().expect("launch the application"));
    if via_open {
        // `open` returns once LaunchServices has started the application.
        let _ = child.take().map(|mut c| c.wait());
    }
    let (mut ready, mut opened) = (None, None);
    let want = project.map(|p| p.display().to_string());
    while t0.elapsed() < timeout {
        let content = fs::read_to_string(&lock).ok();
        if ready.is_none() && content.is_none() {
            ready = Some(t0.elapsed());
        }
        if ready.is_some() && want.is_some() && content.is_some() && content == want {
            opened = Some(t0.elapsed());
        }
        if ready.is_some() && (want.is_none() || opened.is_some()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let main = match &child {
        Some(c) => c.id(),
        None => *app_pids(app)
            .difference(&before_app)
            .next()
            .expect("the application process"),
    };
    let mut pids = vec![main];
    // WebKit processes can start a little after the interface; give them a moment, then take the new ones.
    std::thread::sleep(Duration::from_millis(500));
    pids.extend(webkit_pids().difference(&before));
    Run {
        ready,
        opened,
        child,
        main,
        pids,
        front: front_app(),
    }
}

fn stop(mut run: Run) {
    let _ = Command::new("kill").arg(run.main.to_string()).status();
    if let Some(c) = run.child.as_mut() {
        let _ = c.wait();
    }
    std::thread::sleep(Duration::from_millis(800));
}

fn mb(b: f64) -> String {
    format!("{:.1} Mo", b / 1024.0 / 1024.0)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let app = PathBuf::from(args.next().expect("chemin du binaire de l'application"));
    let work = PathBuf::from(args.next().expect("dossier de travail"));
    let runs: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(10);
    let idle: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(60);
    let via_open = std::env::args().any(|a| a == "--open");
    println!(
        "lancement : {}",
        if via_open {
            "par LaunchServices (open), fenêtre au premier plan"
        } else {
            "direct (fenêtre pas forcément au premier plan)"
        }
    );
    let fixture = PathBuf::from(format!(
        "{}/fixtures/reference.unifil",
        env!("CARGO_MANIFEST_DIR")
    ));
    let timeout = Duration::from_secs(30);
    fs::create_dir_all(&work).expect("work dir");

    // A: launch without a project, until the interface calls the shell (home screen).
    let mut ready = Vec::new();
    for i in 0..runs {
        let home = work.join(format!("a{i}"));
        let _ = fs::remove_dir_all(&home);
        let run = launch(&app, &home, None, timeout, via_open);
        match run.ready {
            Some(t) => {
                println!(
                    "A{i}: prête {:.0} ms, au premier plan : {}",
                    t.as_secs_f64() * 1e3,
                    run.front
                );
                ready.push(t)
            }
            None => println!("A{i}: pas de signal en {timeout:?}"),
        }
        stop(run);
    }
    println!(
        "A. lancement → interface prête (accueil) : {}",
        stats(&ready)
    );

    // B: launch with the reference project, then memory and processor at rest.
    let (mut ready_b, mut opened, mut foot, mut res) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for i in 0..runs {
        let home = work.join(format!("b{i}"));
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(&home).unwrap();
        let project = home.join("reference.unifil");
        fs::copy(&fixture, &project).expect("copy the fixture");
        let run = launch(&app, &home, Some(&project), timeout, via_open);
        let (Some(r), Some(o)) = (run.ready, run.opened) else {
            println!(
                "B{i}: signal manquant (prête {:?}, ouvert {:?})",
                run.ready, run.opened
            );
            stop(run);
            continue;
        };
        ready_b.push(r);
        opened.push(o);
        std::thread::sleep(Duration::from_secs(10));
        let mut total_f = 0.0;
        let mut total_r = 0.0;
        let mut detail = Vec::new();
        for &pid in &run.pids {
            let (f, r) = (footprint(pid).unwrap_or(0.0), rss(pid).unwrap_or(0.0));
            total_f += f;
            total_r += r;
            detail.push(format!(
                "{} [{pid}] empreinte {} RSS {}",
                name_of(pid),
                mb(f),
                mb(r)
            ));
        }
        println!("B{i} (premier plan : {}): prête {:.0} ms, projet ouvert {:.0} ms ; 10 s après : empreinte {} RSS {} — {}", run.front, r.as_secs_f64() * 1e3, o.as_secs_f64() * 1e3, mb(total_f), mb(total_r), detail.join(" ; "));
        foot.push(total_f);
        res.push(total_r);
        if i + 1 == runs {
            let before: Vec<Option<f64>> = run.pids.iter().map(|&p| cpu_time(p)).collect();
            let t = Instant::now();
            // Successive 10 s windows, to tell a settling application from one that never rests.
            let mut last: f64 = before.iter().flatten().sum();
            for w in 0..idle.div_ceil(10) {
                std::thread::sleep(Duration::from_secs(10.min(idle - w * 10)));
                let now: f64 = run.pids.iter().filter_map(|&p| cpu_time(p)).sum();
                println!(
                    "  fenêtre {} : {:.2} s de processeur en 10 s",
                    w + 1,
                    now - last
                );
                last = now;
            }
            let wall = t.elapsed().as_secs_f64();
            let after: Vec<Option<f64>> = run.pids.iter().map(|&p| cpu_time(p)).collect();
            let mut used = 0.0;
            for ((pid, b), a) in run.pids.iter().zip(&before).zip(&after) {
                if let (Some(b), Some(a)) = (b, a) {
                    println!(
                        "  repos {idle} s : {} [{pid}] {:.2} s de processeur",
                        name_of(*pid),
                        a - b
                    );
                    used += a - b;
                }
            }
            println!(
                "C. processeur au repos : {:.2} s sur {:.0} s = {:.2} % d'un cœur",
                used,
                wall,
                used / wall * 100.0
            );
            let f2: f64 = run.pids.iter().map(|&p| footprint(p).unwrap_or(0.0)).sum();
            println!("   empreinte après le repos : {}", mb(f2));
        }
        stop(run);
    }
    println!(
        "B. lancement → interface prête (avec projet) : {}",
        stats(&ready_b)
    );
    println!(
        "B. lancement → projet de référence ouvert par l'enveloppe : {}",
        stats(&opened)
    );
    let to_d = |v: &[f64]| {
        v.iter()
            .map(|b| Duration::from_secs_f64(b / 1024.0 / 1024.0 / 1000.0))
            .collect::<Vec<_>>()
    };
    // Same statistics helper; values printed in "ms" are megabytes / 1000 x 1000, i.e. megabytes.
    println!(
        "B. empreinte totale (Mo) : {}",
        stats(&to_d(&foot)).to_string().replace(" ms", " Mo")
    );
    println!(
        "B. RSS totale (Mo) : {}",
        stats(&to_d(&res)).to_string().replace(" ms", " Mo")
    );
}
