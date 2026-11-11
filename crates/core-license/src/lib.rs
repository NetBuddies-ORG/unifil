//! A licence key, read and checked on the machine: no file, no network, no clock (docs/adr/0008-licence.md).
//!
//! A key is `UNIFIL1-` followed by the base64url (no padding) of `content || signature`:
//! - `content`: UTF-8 text `key_id|licence_id|offer|issued|updates_until|holder`, holder last (it may hold a `|`);
//! - `signature`: the 64 bytes of the Ed25519 signature, by the key `key_id`, of `CONTEXT` followed by the exact bytes
//!   of `content` (`signed`): a signature made for another format or another use of the key never reads as a licence.
//!
//! The offer is pro for every version released on or before `updates_until`; the computer's clock plays no part.
//! The shell gives the release date of its version and the public keys it trusts (`PRODUCTION_KEYS`).

use core_model::Entitlements;
use ed25519_compact::{PublicKey, Signature};

pub const PREFIX: &str = "UNIFIL1-";
/// Signed before the content: the format and the use. The signing keys sign licences only.
pub const CONTEXT: &[u8] = b"unifil-licence-v1\0";
/// Longest text accepted, spaces and line breaks included (a key is about 200 characters).
pub const MAX_TEXT: usize = 2048;
/// Longest holder name, in characters.
pub const MAX_HOLDER: usize = 80;
const SIGNATURE_BYTES: usize = 64;

/// A public key that may sign licences, with the identifier written in each key it signs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SigningKey {
    pub id: u16,
    pub public: [u8; 32],
}

/// The keys of Unifil's own signing keys. Empty until the first production key pair is made with `unifil-licence keygen`:
/// until then no licence is recognised. A key that leaks is removed here (docs/adr/0008-licence.md).
pub const PRODUCTION_KEYS: &[SigningKey] = &[];

/// A licence whose signature is valid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Licence {
    pub key_id: u16,
    pub id: String,
    pub holder: String,
    /// `YYYY-MM-DD`.
    pub issued: String,
    /// `YYYY-MM-DD`: the last release date this licence covers.
    pub updates_until: String,
}

impl Licence {
    /// Whether this version, released on `release` (`YYYY-MM-DD`), is covered.
    pub fn covers(&self, release: &str) -> bool {
        release <= self.updates_until.as_str()
    }
}

/// Why a text is not a licence. The interface says it calmly (« Cette clé n'est pas reconnue »).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LicenceError {
    /// Not a key of this format: wrong prefix, characters, length or fields.
    Format,
    /// Signed by a key this version does not know.
    UnknownSigner,
    /// The content was changed after signing, or the signature is false.
    BadSignature,
    /// An offer this version does not know.
    UnknownOffer,
}

/// Reads `text` (a key pasted by the user, spaces and line breaks allowed) and checks its signature against `keys`.
pub fn read(text: &str, keys: &[SigningKey]) -> Result<Licence, LicenceError> {
    if text.len() > MAX_TEXT {
        return Err(LicenceError::Format);
    }
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let body = compact.strip_prefix(PREFIX).ok_or(LicenceError::Format)?;
    let bytes = base64url::decode(body).ok_or(LicenceError::Format)?;
    if bytes.len() <= SIGNATURE_BYTES {
        return Err(LicenceError::Format);
    }
    let (content, signature) = bytes.split_at(bytes.len() - SIGNATURE_BYTES);
    let content = std::str::from_utf8(content).map_err(|_| LicenceError::Format)?;
    let fields: Vec<&str> = content.splitn(6, '|').collect();
    let [key_id, id, offer, issued, until, holder] = fields[..] else { return Err(LicenceError::Format) };
    let key_id: u16 = key_id.parse().map_err(|_| LicenceError::Format)?;
    let key = keys.iter().find(|k| k.id == key_id).ok_or(LicenceError::UnknownSigner)?;
    let signature = Signature::from_slice(signature).map_err(|_| LicenceError::Format)?;
    PublicKey::new(key.public).verify(signed(content), &signature).map_err(|_| LicenceError::BadSignature)?;
    // Signed by us: the fields are still checked, so that a mistake of the tool cannot reach the printed dossier.
    let id_ok = !id.is_empty() && id.len() <= 32 && id.chars().all(|c| c.is_ascii_alphanumeric());
    if !valid_holder(holder) || !id_ok || !is_date(issued) || !is_date(until) {
        return Err(LicenceError::Format);
    }
    if offer != "pro" {
        return Err(LicenceError::UnknownOffer);
    }
    Ok(Licence { key_id, id: id.to_string(), holder: holder.trim().to_string(), issued: issued.to_string(), updates_until: until.to_string() })
}

/// What the offer gives with this licence (or none) for a version released on `release`.
pub fn entitlements(licence: Option<&Licence>, release: &str) -> Entitlements {
    match licence {
        Some(l) if l.covers(release) => Entitlements { watermark: false, holder: Some(l.holder.clone()) },
        _ => Entitlements { watermark: true, holder: None },
    }
}

/// `YYYY-MM-DD` with a month and a day that exist (the 29th of February is accepted every year).
pub fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let num = |r: std::ops::Range<usize>| s.get(r).filter(|p| p.bytes().all(|c| c.is_ascii_digit())).and_then(|p| p.parse::<u32>().ok());
    match (num(0..4), num(5..7), num(8..10)) {
        (Some(y), Some(m), Some(d)) => {
            let days = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
            y >= 2000 && (1..=12).contains(&m) && d >= 1 && d <= days[m as usize - 1]
        }
        _ => false,
    }
}

/// A holder name shown on screen and printed on every sheet: 1 to `MAX_HOLDER` characters once trimmed, on one line,
/// without invisible characters nor characters that turn the direction of the text (U+202E…), which could disguise
/// the name.
pub fn valid_holder(holder: &str) -> bool {
    let hidden = |c: char| matches!(c, '\u{00AD}' | '\u{061C}' | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}');
    let name = holder.trim();
    !name.is_empty() && name.chars().count() <= MAX_HOLDER && !name.chars().any(|c| c.is_control() || hidden(c))
}

/// The bytes signed for `content`: `CONTEXT` then the content.
pub fn signed(content: &str) -> Vec<u8> {
    [CONTEXT, content.as_bytes()].concat()
}

/// The text signed for a licence (used by the tool that issues keys, and by the tests).
pub fn content(key_id: u16, id: &str, offer: &str, issued: &str, updates_until: &str, holder: &str) -> String {
    format!("{key_id}|{id}|{offer}|{issued}|{updates_until}|{holder}")
}

/// The key text for `content` and its signature.
pub fn encode(content: &str, signature: &[u8; SIGNATURE_BYTES]) -> String {
    let mut bytes = content.as_bytes().to_vec();
    bytes.extend_from_slice(signature);
    format!("{PREFIX}{}", base64url::encode(&bytes))
}

/// Base64 with the URL alphabet and no padding: a key survives an e-mail and a copy-paste. Written here rather than
/// taken from a library (AGENTS.md, rule 7).
pub mod base64url {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

    pub fn encode(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let n = chunk.iter().enumerate().fold(0u32, |acc, (i, b)| acc | (*b as u32) << (16 - 8 * i));
            for i in 0..=chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            }
        }
        out
    }

    /// `None` for a character outside the alphabet, a length no encoding gives, or unused bits that are not zero
    /// (so that each byte string has a single key text).
    pub fn decode(text: &str) -> Option<Vec<u8>> {
        if text.len() % 4 == 1 {
            return None;
        }
        let mut out = Vec::with_capacity(text.len() * 3 / 4);
        for chunk in text.as_bytes().chunks(4) {
            let mut n = 0u32;
            for (i, c) in chunk.iter().enumerate() {
                let v = ALPHABET.iter().position(|a| a == c)? as u32;
                n |= v << (18 - 6 * i);
            }
            if n & ((1 << (24 - 8 * (chunk.len() - 1))) - 1) != 0 {
                return None;
            }
            for i in 0..chunk.len() - 1 {
                out.push((n >> (16 - 8 * i)) as u8);
            }
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_compact::{KeyPair, Seed};

    /// A key pair for the tests only, made from a fixed seed: it signs nothing outside them, and a test checks that
    /// no version trusts it.
    fn test_pair(seed: u8) -> (KeyPair, SigningKey) {
        let pair = KeyPair::from_seed(Seed::new([seed; 32]));
        let public = SigningKey { id: seed as u16, public: *pair.pk };
        (pair, public)
    }

    fn issue(pair: &KeyPair, key_id: u16, offer: &str, until: &str, holder: &str) -> String {
        let content = content(key_id, "a1b2c3d4e5f60718", offer, "2026-11-11", until, holder);
        encode(&content, &pair.sk.sign(signed(&content), None))
    }

    #[test]
    fn a_valid_key_gives_the_pro_offer_with_its_holder_for_the_versions_it_covers() {
        let (pair, key) = test_pair(7);
        let text = issue(&pair, 7, "pro", "2027-11-11", "Électricité Dupont SRL");
        let licence = read(&text, &[key]).unwrap();
        assert_eq!((licence.holder.as_str(), licence.issued.as_str(), licence.updates_until.as_str()), ("Électricité Dupont SRL", "2026-11-11", "2027-11-11"));
        let pro = entitlements(Some(&licence), "2027-11-11");
        assert_eq!(pro, Entitlements { watermark: false, holder: Some("Électricité Dupont SRL".into()) });
        // A version released after the end of updates is free, whatever the clock says; an older one stays pro.
        assert_eq!(entitlements(Some(&licence), "2027-11-12"), Entitlements { watermark: true, holder: None });
        assert!(licence.covers("2026-01-01"));
        assert_eq!(entitlements(None, "2026-11-11"), Entitlements { watermark: true, holder: None });
    }

    #[test]
    fn a_key_survives_spaces_and_line_breaks_from_an_e_mail() {
        let (pair, key) = test_pair(7);
        let text = issue(&pair, 7, "pro", "2027-11-11", "Dupont");
        let (a, b) = text.split_at(40);
        assert!(read(&format!("  {a}\n {b}\r\n"), &[key]).is_ok());
    }

    #[test]
    fn a_changed_key_is_refused() {
        let (pair, key) = test_pair(7);
        let text = issue(&pair, 7, "pro", "2027-11-11", "Dupont");
        // Every character of the body, changed once: never accepted, never a panic.
        for i in PREFIX.len()..text.len() {
            let mut bytes = text.clone().into_bytes();
            bytes[i] = if bytes[i] == b'A' { b'B' } else { b'A' };
            let changed = String::from_utf8(bytes).unwrap();
            assert!(read(&changed, &[key]).is_err(), "character {i}");
        }
        // A later end date written by hand: the signature no longer matches.
        let forged = encode(&content(7, "a1b2c3d4e5f60718", "pro", "2026-11-11", "2099-12-31", "Dupont"), &[0; 64]);
        assert_eq!(read(&forged, &[key]), Err(LicenceError::BadSignature));
        // The same content signed without the context (another format, another use of the key): refused.
        let bare = content(7, "a1b2c3d4e5f60718", "pro", "2026-11-11", "2027-11-11", "Dupont");
        assert_eq!(read(&encode(&bare, &pair.sk.sign(&bare, None)), &[key]), Err(LicenceError::BadSignature));
    }

    #[test]
    fn a_key_signed_by_another_key_is_refused() {
        let (other, _) = test_pair(9);
        let (_, key) = test_pair(7);
        // Signed by the key 9 but claiming the key 7.
        assert_eq!(read(&issue(&other, 7, "pro", "2027-11-11", "Dupont"), &[key]), Err(LicenceError::BadSignature));
        assert_eq!(read(&issue(&other, 9, "pro", "2027-11-11", "Dupont"), &[key]), Err(LicenceError::UnknownSigner));
    }

    #[test]
    fn anything_else_is_not_a_key() {
        let (pair, key) = test_pair(7);
        for text in ["", "UNIFIL1-", "UNIFIL2-AAAA", "bonjour", "UNIFIL1-@@@@", "UNIFIL1-A", &"A".repeat(MAX_TEXT + 1)] {
            assert_eq!(read(text, &[key]), Err(LicenceError::Format), "{text:.20}");
        }
        assert_eq!(read(&issue(&pair, 7, "enterprise", "2027-11-11", "Dupont"), &[key]), Err(LicenceError::UnknownOffer));
        for (until, holder) in [
            ("2027-13-01", "Dupont"),
            ("2027-11-11", ""),
            ("2027-11-11", "Dupont\nSRL"),
            ("2027-11-11", &"x".repeat(MAX_HOLDER + 1)),
            ("2027-11-11", "Dupont \u{202E}LRS"),
            ("2027-11-11", "Du\u{200B}pont"),
        ] {
            assert_eq!(read(&issue(&pair, 7, "pro", until, holder), &[key]), Err(LicenceError::Format), "{until} {holder:.20}");
        }
        assert!(read(&issue(&pair, 7, "pro", "2027-11-11", &"é".repeat(MAX_HOLDER)), &[key]).is_ok());
        assert!(read(&issue(&pair, 7, "pro", "2027-11-11", "A | B"), &[key]).is_ok(), "a holder may hold a separator");
    }

    #[test]
    fn no_version_trusts_a_test_key() {
        // Every key made from a uniform seed, the kind tests use (here and in `license-tool`); an all-zero seed
        // makes no key.
        for seed in 1..=255 {
            let (_, key) = test_pair(seed);
            assert!(!PRODUCTION_KEYS.iter().any(|k| k.public == key.public), "seed {seed}");
        }
        let mut ids: Vec<u16> = PRODUCTION_KEYS.iter().map(|k| k.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), PRODUCTION_KEYS.len(), "one identifier per key");
    }

    #[test]
    fn base64url_round_trips() {
        for len in 0..70 {
            let bytes: Vec<u8> = (0..len).map(|i| (i * 37 + 11) as u8).collect();
            assert_eq!(base64url::decode(&base64url::encode(&bytes)).unwrap(), bytes);
        }
        assert_eq!(base64url::encode(b"Ma"), "TWE");
        assert_eq!(base64url::decode("TWE"), Some(b"Ma".to_vec()));
        assert_eq!(base64url::decode("T"), None);
        assert_eq!(base64url::decode("TW+="), None);
        assert_eq!(base64url::decode("TWF"), None, "unused bits set: another text for the same bytes");
    }

    #[test]
    fn dates_are_checked() {
        assert!(is_date("2027-02-29") && is_date("2026-12-31"));
        for bad in ["2027-2-01", "2027-00-10", "2027-04-31", "27-11-11", "2027/11/11", "２０２７-11-11", "1999-01-01"] {
            assert!(!is_date(bad), "{bad}");
        }
    }
}
