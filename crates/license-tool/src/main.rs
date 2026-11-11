//! `unifil-license`: the seller's tool, never shipped with the app (docs/adr/0008-licence.md).
//!
//! ```text
//! unifil-license keygen <folder outside the repository> [--id N]
//! unifil-license issue --key <file.key> --holder "Name" --until YYYY-MM-DD [--issued YYYY-MM-DD]
//! ```
//!
//! `keygen` writes the secret signing key (`unifil-signing-N.key`, readable by its owner only) and prints the public
//! key to add to `core_license::PRODUCTION_KEYS`. `issue` prints a licence key on the standard output. The secret
//! key is never printed.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use core_license::{content, encode, is_date, read, signed, valid_holder, SigningKey, MAX_HOLDER};
use ed25519_compact::{KeyPair, Noise, Seed};

const KEY_FILE_TAG: &str = "UNIFIL-SIGNING-KEY";
/// A key file is one short line; anything larger is not one.
const MAX_KEY_FILE: u64 = 256;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("keygen") => keygen(&args[1..]),
        Some("issue") => issue_command(&args[1..]),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

const USAGE: &str = "usage:\n  unifil-license keygen <folder outside the repository> [--id N]\n  unifil-license issue --key <file.key> --holder \"Name\" --until YYYY-MM-DD [--issued YYYY-MM-DD]";

/// The value following `--name`, if given.
fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).map(String::as_str)
}

/// The repository this tool was built from: a signing key must never be written inside it.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn inside(folder: &Path, root: &Path) -> bool {
    match (folder.canonicalize(), root.canonicalize()) {
        (Ok(f), Ok(r)) => f.starts_with(r),
        // Cannot tell: refuse, the safe answer.
        _ => true,
    }
}

/// Folder names of the services that copy a folder to the cloud.
const SYNCED: [&str; 7] = ["mobile documents", "icloud drive", "clouddocs", "onedrive", "dropbox", "google drive", "cloudstorage"];

/// Why `folder` (canonical) is no place for a signing key: inside a git working copy (it could be committed),
/// in a folder synchronised with a cloud, or in a folder anyone may write to.
fn unsafe_folder(folder: &Path) -> Option<String> {
    if let Some(repo) = folder.ancestors().find(|a| a.join(".git").exists()) {
        return Some(format!("inside the git working copy {}: the key could be committed", repo.display()));
    }
    let synced = folder.components().any(|c| {
        let name = c.as_os_str().to_string_lossy().to_lowercase();
        SYNCED.iter().any(|s| name.starts_with(s))
    });
    if synced {
        return Some(String::from("in a folder synchronised with a cloud: the key would leave this computer"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if folder.ancestors().any(|a| fs::metadata(a).is_ok_and(|m| m.permissions().mode() & 0o002 != 0)) {
            return Some(String::from("in a folder anyone may write to"));
        }
    }
    None
}

fn keygen(args: &[String]) -> Result<(), String> {
    let folder = Path::new(args.first().filter(|a| !a.starts_with("--")).ok_or(USAGE)?);
    let id: u16 = option(args, "--id").unwrap_or("1").parse().map_err(|_| "--id: a number from 0 to 65535")?;
    if !folder.is_dir() {
        return Err(format!("{}: not a folder", folder.display()));
    }
    if inside(folder, &repository()) {
        return Err("refused: the signing key must be kept outside the repository (docs/adr/0008-licence.md); if the repository was moved, rebuild the tool".into());
    }
    let canonical = folder.canonicalize().map_err(|e| format!("{}: {e}", folder.display()))?;
    if let Some(why) = unsafe_folder(&canonical) {
        return Err(format!("refused: {why}. Choose a local folder of your own, outside any repository (docs/adr/0008-licence.md)."));
    }
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        if ["Documents", "Desktop"].iter().any(|d| canonical.starts_with(home.join(d))) {
            eprintln!("Warning: Documents and Desktop may be copied to iCloud or OneDrive. Prefer a folder that is not.");
        }
    }
    if cfg!(windows) {
        eprintln!("Warning: on Windows, restrict the key file to your account: icacls <file> /inheritance:r /grant:r %USERNAME%:F");
    }
    let pair = KeyPair::from_seed(Seed::generate());
    let path = folder.join(format!("unifil-signing-{id}.key"));
    let line = format!("{KEY_FILE_TAG} {id} {}\n", hex(&pair.sk.seed()[..]));
    write_secret(&path, &line).map_err(|e| format!("{}: {e}", path.display()))?;
    let public: Vec<String> = pair.pk.iter().map(|b| b.to_string()).collect();
    println!("Secret signing key written to {} (readable by you only).", path.display());
    println!("Keep a copy offline (a USB key put away). Never put it in the repository, an e-mail or a chat.");
    println!();
    println!("Add this line to PRODUCTION_KEYS in crates/core-license/src/lib.rs:");
    println!("    SigningKey {{ id: {id}, public: [{}] }},", public.join(", "));
    Ok(())
}

/// Creates the file, never over an existing one, readable and writable by its owner only.
fn write_secret(path: &Path, text: &str) -> std::io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// Reads a key file written by `keygen`: its identifier and its key pair.
fn read_key_file(path: &Path) -> Result<(u16, KeyPair), String> {
    let meta = fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.len() > MAX_KEY_FILE {
        return Err(format!("{}: not a signing key file", path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o077 != 0 {
            return Err(format!("{}: readable by other users; run `chmod 600` on it first", path.display()));
        }
    }
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse_key_file(&text).ok_or_else(|| format!("{}: not a signing key file", path.display()))
}

fn parse_key_file(text: &str) -> Option<(u16, KeyPair)> {
    let mut parts = text.split_whitespace();
    if parts.next()? != KEY_FILE_TAG {
        return None;
    }
    let id = parts.next()?.parse().ok()?;
    let seed = unhex(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some((id, KeyPair::try_from_seed(Seed::from_slice(&seed).ok()?).ok()?))
}

fn issue_command(args: &[String]) -> Result<(), String> {
    let key = option(args, "--key").ok_or(USAGE)?;
    let holder = option(args, "--holder").ok_or(USAGE)?;
    let until = option(args, "--until").ok_or(USAGE)?;
    let today = today();
    let issued = option(args, "--issued").unwrap_or(&today);
    let (key_id, pair) = read_key_file(Path::new(key))?;
    let text = issue(key_id, &pair, &licence_id(), holder, issued, until)?;
    eprintln!("Licence for « {} », updates until {until}, signed by key {key_id}:", holder.trim());
    println!("{text}");
    Ok(())
}

/// A licence key, checked before it is given: what the app will read, it reads here first.
fn issue(key_id: u16, pair: &KeyPair, id: &str, holder: &str, issued: &str, until: &str) -> Result<String, String> {
    let holder = holder.trim();
    if !valid_holder(holder) {
        return Err(format!("--holder: 1 to {MAX_HOLDER} characters, on one line, no invisible character"));
    }
    if !is_date(issued) || !is_date(until) || until < issued {
        return Err("--issued and --until: dates YYYY-MM-DD, the end not before the issue".into());
    }
    let content = content(key_id, id, "pro", issued, until, holder);
    let text = encode(&content, &pair.sk.sign(signed(&content), Some(Noise::generate())));
    read(&text, &[SigningKey { id: key_id, public: *pair.pk }]).map_err(|e| format!("the key issued does not read back: {e:?}"))?;
    Ok(text)
}

/// 16 hexadecimal characters from the system's random generator.
fn licence_id() -> String {
    hex(&Noise::generate()[..8])
}

/// Today's date (UTC), `YYYY-MM-DD`: the issue date written in the key, for the seller's records only.
fn today() -> String {
    let days = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() / 86_400).unwrap_or(0) as i64;
    civil(days)
}

/// The calendar date `days` after 1970-01-01 (H. Hinnant's algorithm).
fn civil(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 || !text.is_ascii() {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_issued_key_reads_back_with_its_public_key_only() {
        let pair = KeyPair::from_seed(Seed::new([3; 32]));
        let text = issue(4, &pair, "00ff00ff00ff00ff", "  Électricité Dupont SRL ", "2026-11-11", "2027-11-11").unwrap();
        let licence = read(&text, &[SigningKey { id: 4, public: *pair.pk }]).unwrap();
        assert_eq!((licence.holder.as_str(), licence.updates_until.as_str(), licence.id.as_str()), ("Électricité Dupont SRL", "2027-11-11", "00ff00ff00ff00ff"));
        let other = KeyPair::from_seed(Seed::new([5; 32]));
        assert!(read(&text, &[SigningKey { id: 4, public: *other.pk }]).is_err());
    }

    #[test]
    fn a_bad_request_issues_nothing() {
        let pair = KeyPair::from_seed(Seed::new([3; 32]));
        for (holder, issued, until) in [("", "2026-11-11", "2027-11-11"), ("A\nB", "2026-11-11", "2027-11-11"), ("Dupont", "2026-11-11", "2025-01-01"), ("Dupont", "2026-11-11", "2027-02-30")] {
            assert!(issue(1, &pair, "00ff00ff00ff00ff", holder, issued, until).is_err(), "{holder} {until}");
        }
    }

    #[test]
    fn a_key_file_round_trips_and_nothing_else_is_one() {
        let pair = KeyPair::from_seed(Seed::new([3; 32]));
        let text = format!("{KEY_FILE_TAG} 2 {}\n", hex(&pair.sk.seed()[..]));
        let (id, read_back) = parse_key_file(&text).unwrap();
        assert_eq!((id, *read_back.pk), (2, *pair.pk));
        for bad in ["", "UNIFIL-SIGNING-KEY 2", "OTHER 2 00", &format!("{KEY_FILE_TAG} 2 zz"), &format!("{text} extra"), &format!("{KEY_FILE_TAG} 2 {}", "00".repeat(32))] {
            assert!(parse_key_file(bad).is_none(), "{bad:.30}");
        }
    }

    #[test]
    fn the_signing_key_is_refused_inside_the_repository() {
        let root = repository();
        assert!(inside(&root, &root));
        assert!(inside(&root.join("crates"), &root));
        assert!(!inside(&std::env::temp_dir(), &root));
    }

    #[test]
    fn a_working_copy_or_a_synchronised_folder_is_no_place_for_a_key() {
        let root = repository().canonicalize().unwrap();
        assert!(unsafe_folder(&root.join("crates")).unwrap().contains("git"));
        for synced in ["/Users/a/Library/Mobile Documents/com~apple~CloudDocs/keys", "/Users/a/OneDrive - Firm/keys", "/home/a/Dropbox/keys", "/Users/a/Library/CloudStorage/GoogleDrive-a/keys"] {
            assert!(unsafe_folder(Path::new(synced)).is_some(), "{synced}");
        }
    }

    #[test]
    fn a_holder_with_hidden_characters_is_refused() {
        let pair = KeyPair::from_seed(Seed::new([3; 32]));
        assert!(issue(1, &pair, "00ff00ff00ff00ff", "Dupont \u{202E}LRS", "2026-11-11", "2027-11-11").is_err());
    }

    #[test]
    fn dates_are_counted_from_1970() {
        assert_eq!(civil(0), "1970-01-01");
        assert_eq!(civil(20_403), "2025-11-11");
        assert_eq!(civil(11_016), "2000-02-29");
        assert!(is_date(&today()));
    }
}
