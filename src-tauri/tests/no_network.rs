//! The desktop app must not be able to talk to the network (docs/adr/0006-sans-reseau.md).
//! These checks fail the build of anyone who adds a network library, a network permission or a
//! content security policy that lets the window reach a server.

use std::fs;
use std::path::Path;
use std::process::Command;

/// The systems the desktop app ships for.
const TARGETS: [&str; 4] = [
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "x86_64-unknown-linux-gnu",
];

/// HTTP clients, TLS stacks, sockets, and the Tauri plugins that reach the network or run programs.
const BANNED: [&str; 26] = [
    "reqwest",
    "hyper",
    "hyper-util",
    "ureq",
    "curl",
    "curl-sys",
    "isahc",
    "surf",
    "attohttpc",
    "tungstenite",
    "tokio-tungstenite",
    "h2",
    "h3",
    "quinn",
    "rustls",
    "native-tls",
    "openssl",
    "openssl-sys",
    "mio",
    "socket2",
    "tauri-plugin-http",
    "tauri-plugin-updater",
    "tauri-plugin-websocket",
    "tauri-plugin-shell",
    "tauri-plugin-upload",
    "tauri-plugin-localhost",
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn no_network_library_is_compiled_into_the_desktop_app() {
    for target in TARGETS {
        let out = Command::new(env!("CARGO"))
            .args([
                "tree",
                "-p",
                "unifil-desktop",
                "--target",
                target,
                "--prefix",
                "none",
                "--edges",
                "normal,build",
                "--locked",
            ])
            .current_dir(root())
            .output()
            .expect("cargo tree runs");
        assert!(
            out.status.success(),
            "cargo tree failed for {target}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let tree = String::from_utf8_lossy(&out.stdout);
        let found: Vec<&str> = tree
            .lines()
            .filter_map(|l| l.split_whitespace().next())
            .filter(|name| BANNED.contains(name))
            .collect();
        assert!(
            found.is_empty(),
            "network libraries in the {target} build: {found:?}"
        );
    }
}

/// Sources of a policy that point outside the app. `ipc:` and `http://ipc.localhost` are Tauri's own channel
/// to the Rust core; `localhost:5173` is the development server and is only accepted where `dev` is true.
fn outside_sources(policy: &str, dev: bool) -> Vec<String> {
    policy
        .split([' ', ';'])
        .filter(|s| !s.is_empty())
        .filter(|s| s.contains(':') || s.contains('*'))
        .filter(|s| !matches!(*s, "data:" | "ipc:" | "http://ipc.localhost"))
        .filter(|s| !(dev && matches!(*s, "http://localhost:5173" | "ws://localhost:5173")))
        .map(str::to_string)
        .collect()
}

#[test]
fn the_window_may_only_load_its_own_files() {
    let conf: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root().join("tauri.conf.json")).unwrap()).unwrap();
    let security = &conf["app"]["security"];
    for (key, dev) in [("csp", false), ("devCsp", true)] {
        let policy = security[key]
            .as_str()
            .unwrap_or_else(|| panic!("{key} must be set"));
        assert!(policy.contains("default-src 'self'"), "{key}");
        assert_eq!(
            outside_sources(policy, dev),
            Vec::<String>::new(),
            "{key} lets the window reach outside the app"
        );
        // Images may be inline (diagram thumbnails); scripts and connections may not.
        for directive in policy
            .split(';')
            .filter(|d| !d.trim_start().starts_with("img-src"))
        {
            assert!(
                !directive.contains("data:") && !directive.contains("blob:"),
                "{key}: {directive}"
            );
        }
    }
    assert!(!security["csp"].as_str().unwrap().contains("unsafe-eval"));

    // The web build carries its own policy (ui/vite.config.ts): same rule.
    let vite = fs::read_to_string(root().join("../ui/vite.config.ts")).unwrap();
    let start = vite
        .find("const CSP = \"")
        .expect("the web policy is declared")
        + "const CSP = \"".len();
    let web = &vite[start..start + vite[start..].find('"').unwrap()];
    assert!(web.contains("default-src 'self'"));
    assert_eq!(
        outside_sources(web, false),
        Vec::<String>::new(),
        "the web policy lets the page reach outside the site"
    );
}

#[test]
fn no_capability_grants_network_or_program_access() {
    for entry in fs::read_dir(root().join("capabilities")).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        for plugin in [
            "http:",
            "shell:",
            "updater:",
            "websocket:",
            "upload:",
            "localhost:",
        ] {
            assert!(
                !text.contains(&format!("\"{plugin}")),
                "{}: permission {plugin}*",
                path.display()
            );
        }
        assert!(
            !text.contains("\"remote\""),
            "{}: no remote origin may call the core",
            path.display()
        );
    }
}

#[test]
fn the_policy_check_catches_an_outside_host() {
    assert_eq!(
        outside_sources(
            "default-src 'self'; connect-src ipc: http://ipc.localhost; img-src 'self' data:",
            false
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        outside_sources("default-src 'self' https://example.com", false),
        vec!["https://example.com"]
    );
    assert_eq!(outside_sources("connect-src *", false), vec!["*"]);
    assert_eq!(
        outside_sources("connect-src ws://localhost:5173", false),
        vec!["ws://localhost:5173"]
    );
    assert!(outside_sources("connect-src ws://localhost:5173", true).is_empty());
}
