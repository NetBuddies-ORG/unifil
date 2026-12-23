//! Pictures put under a level of the plan to trace over (`docs/adr/0018-fond-de-plan.md`). A picture is
//! untrusted data: only JPEG and PNG are accepted, recognised by their first bytes, within bounds of size and
//! dimensions read from their header. The core never decodes the pixels; the webview draws them.
//!
//! Pictures live beside the document, never in it: a level only names its picture by a key (the hash of its
//! bytes). The document can then be copied at every command and sent at every click without them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::command::CoreError;

/// Largest picture, as base64 text. The interface shrinks a photo to 2 500 px before sending it: a plan then
/// weighs a few hundred kB.
pub const MAX_PICTURE_B64: usize = 6 * 1024 * 1024;
/// All the pictures of a file together, as base64 text.
pub const MAX_PICTURES_B64: usize = 30 * 1024 * 1024;
/// Smallest and largest side, in pixels, and largest picture once decoded (width x height). The interface never
/// makes more than 2 500 px; the margin is for a picture written by a later version, not for a raw photo, which
/// would cost the webview about 4 bytes a pixel once decoded.
pub const SIDE_PX: (u32, u32) = (16, 4_000);
pub const MAX_PIXELS: u64 = 12_000_000;

/// A picture as stored: its type (decided here, from its bytes), its content in base64 and its size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Picture {
    pub mime: String,
    pub data: String,
    pub width: u32,
    pub height: u32,
}

/// Pictures by key.
pub type Pictures = BTreeMap<String, Picture>;

impl Picture {
    /// `data:` address for the screen. The type is the one recognised here, never one given from outside.
    pub fn data_url(&self) -> String {
        format!("data:{};base64,{}", self.mime, self.data)
    }
}

/// Checks a picture given in base64 and answers its key with it.
pub fn check(data: &str) -> Result<(String, Picture), CoreError> {
    if data.len() > MAX_PICTURE_B64 {
        return Err(CoreError::PictureTooLarge);
    }
    let bytes = decode(data).ok_or(CoreError::PictureNotSupported)?;
    let (mime, width, height) = if let Some((w, h)) = png_size(&bytes) {
        ("image/png", w, h)
    } else if let Some((w, h)) = jpeg_size(&bytes) {
        ("image/jpeg", w, h)
    } else {
        return Err(CoreError::PictureNotSupported);
    };
    let side = SIDE_PX.0..=SIDE_PX.1;
    if !side.contains(&width)
        || !side.contains(&height)
        || width as u64 * height as u64 > MAX_PIXELS
    {
        return Err(CoreError::PictureTooLarge);
    }
    Ok((
        key(&bytes),
        Picture {
            mime: mime.to_string(),
            data: data.to_string(),
            width,
            height,
        },
    ))
}

/// The bytes of a PNG given in base64, within the limits of any picture. `None` for anything else.
pub fn png(data: &str) -> Option<Vec<u8>> {
    let (_, picture) = check(data).ok()?;
    (picture.mime == "image/png")
        .then(|| decode(data))
        .flatten()
}

/// What a key looks like: 16 hexadecimal digits.
pub fn is_key(key: &str) -> bool {
    key.len() == 16
        && key
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// The key of a picture: FNV-1a over its bytes, in hexadecimal. The same picture imported twice is kept once.
fn key(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Standard base64, with padding, without line breaks. `None` for anything else.
pub(crate) fn decode(text: &str) -> Option<Vec<u8>> {
    let t = text.as_bytes();
    if t.is_empty() || !t.len().is_multiple_of(4) {
        return None;
    }
    let value = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let mut out = Vec::with_capacity(t.len() / 4 * 3);
    for (i, chunk) in t.chunks(4).enumerate() {
        let last = i == t.len() / 4 - 1;
        let pad = chunk.iter().rev().take_while(|c| **c == b'=').count();
        if pad > 2 || (pad > 0 && !last) {
            return None;
        }
        let mut n = 0u32;
        for (j, c) in chunk.iter().enumerate() {
            n <<= 6;
            if j < 4 - pad {
                n |= value(*c)?;
            }
        }
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..3 - pad]);
    }
    Some(out)
}

/// Width and height from the header of a PNG file.
fn png_size(b: &[u8]) -> Option<(u32, u32)> {
    const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    if b.len() < 24 || b[..8] != SIGNATURE || &b[12..16] != b"IHDR" {
        return None;
    }
    let be = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    Some((be(16), be(20)))
}

/// Width and height from the frame header of a JPEG file, walking its segments.
fn jpeg_size(b: &[u8]) -> Option<(u32, u32)> {
    jpeg_frame(b).map(|(w, h, _)| (w, h))
}

/// Width, height and number of colour components of a JPEG, from its frame header: what the dossier needs to
/// write it into the PDF as is (`pdf.rs`), without decoding it.
pub(crate) fn jpeg_frame(b: &[u8]) -> Option<(u32, u32, u8)> {
    if b.len() < 4 || b[0] != 0xff || b[1] != 0xd8 {
        return None;
    }
    let mut i = 2;
    while i + 4 <= b.len() {
        if b[i] != 0xff {
            return None;
        }
        let marker = b[i + 1];
        // Fill bytes, and markers without a length.
        if marker == 0xff {
            i += 1;
            continue;
        }
        if (0xd0..=0xd9).contains(&marker) || marker == 0x01 {
            i += 2;
            continue;
        }
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        if len < 2 {
            return None;
        }
        // Start of frame (baseline, progressive…), but not DHT, JPG or DAC.
        if (0xc0..=0xcf).contains(&marker) && ![0xc4, 0xc8, 0xcc].contains(&marker) {
            if i + 10 > b.len() {
                return None;
            }
            let h = u16::from_be_bytes([b[i + 5], b[i + 6]]) as u32;
            let w = u16::from_be_bytes([b[i + 7], b[i + 8]]) as u32;
            return Some((w, h, b[i + 9]));
        }
        i += 2 + len;
    }
    None
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn encode(bytes: &[u8]) -> String {
        const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut s = String::new();
        for c in bytes.chunks(3) {
            let n = (c[0] as u32) << 16
                | (*c.get(1).unwrap_or(&0) as u32) << 8
                | *c.get(2).unwrap_or(&0) as u32;
            for j in 0..4 {
                s.push(if j <= c.len() {
                    A[(n >> (18 - 6 * j)) as usize & 63] as char
                } else {
                    '='
                });
            }
        }
        s
    }

    /// The header of a PNG file of `w` x `h` pixels, in base64: enough for the core, which reads no pixel.
    pub(crate) fn png(w: u32, h: u32) -> String {
        let mut b = vec![
            0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, b'I', b'H', b'D', b'R',
        ];
        b.extend_from_slice(&w.to_be_bytes());
        b.extend_from_slice(&h.to_be_bytes());
        b.extend_from_slice(&[8, 2, 0, 0, 0]);
        encode(&b)
    }

    pub(crate) fn jpeg(w: u16, h: u16) -> String {
        let mut b = vec![0xff, 0xd8, 0xff, 0xe0, 0, 4, 0, 0, 0xff, 0xc0, 0, 11, 8];
        b.extend_from_slice(&h.to_be_bytes());
        b.extend_from_slice(&w.to_be_bytes());
        b.extend_from_slice(&[1, 1, 0x11, 0, 0xff, 0xd9]);
        encode(&b)
    }

    #[test]
    fn only_a_png_leaves_as_an_image_of_the_3d_view() {
        assert!(
            super::png(&png(2400, 1600)).is_some_and(|b| b.starts_with(&[0x89, b'P', b'N', b'G']))
        );
        assert!(super::png(&jpeg(2400, 1600)).is_none());
        assert!(super::png(&png(9000, 9000)).is_none());
        assert!(super::png("not base64!").is_none());
    }

    #[test]
    fn a_png_or_a_jpeg_is_recognised_by_its_bytes_and_sized_by_its_header() {
        let (key, p) = check(&png(1200, 800)).unwrap();
        assert_eq!(
            (p.mime.as_str(), p.width, p.height, key.len()),
            ("image/png", 1200, 800, 16)
        );
        assert!(p.data_url().starts_with("data:image/png;base64,iVBOR"));
        let (_, j) = check(&jpeg(2500, 1700)).unwrap();
        assert_eq!(
            (j.mime.as_str(), j.width, j.height),
            ("image/jpeg", 2500, 1700)
        );
        // The same picture twice has the same key; another one, another key.
        assert_eq!(check(&png(1200, 800)).unwrap().0, key);
        assert_ne!(check(&png(1200, 801)).unwrap().0, key);
    }

    #[test]
    fn anything_else_is_refused() {
        let svg =
            encode(b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>");
        let gif = encode(b"GIF89a\x10\x00\x10\x00\x00\x00\x00");
        for bad in [
            svg.as_str(),
            gif.as_str(),
            "",
            "not base64!",
            "QUJD\nREVG",
            "QQ==QUJD",
        ] {
            assert_eq!(
                check(bad).unwrap_err(),
                CoreError::PictureNotSupported,
                "{bad:?}"
            );
        }
        for (w, h) in [(8, 800), (9_000, 100), (4_001, 100), (3_500, 3_500)] {
            assert_eq!(
                check(&png(w, h)).unwrap_err(),
                CoreError::PictureTooLarge,
                "{w} x {h}"
            );
        }
        assert_eq!(
            check(&"A".repeat(MAX_PICTURE_B64 + 4)).unwrap_err(),
            CoreError::PictureTooLarge
        );
    }
}
