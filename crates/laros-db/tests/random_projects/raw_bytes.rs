//! Files read from bytes that aren't UTF-8. An input's texts are strings, so a broken byte is
//! written as a private-use character, U+F700 plus the byte, in a file whose label ends with
//! [`FROM_BYTES`]; the check turns each back into its byte and sets the file from the bytes,
//! as a file read from disk is (`LarosDb::set_file_bytes`).
//!
//! Such a file is read with each broken sequence as one U+FFFD, the WHATWG decoder's rule,
//! which `String::from_utf8_lossy` follows too; the lossless check then holds its tree to that
//! text. It reports one `S001`, at the whole file, naming its first bad byte and that byte's
//! line (Language specification → Lexical structure → Source text).

use laros_diagnostics::{Anchor, Arg, Code};
use laros_test_support::fuzz::{Failure, Rng};

use crate::pipeline::{Observation, ProjectFile};

/// The end of the label of a file set from bytes.
pub(crate) const FROM_BYTES: &str = " (from bytes)";

const ESCAPE_BASE: u32 = 0xF700;

/// Byte sequences that aren't UTF-8: a lone continuation byte, a lead byte with no
/// continuation, a cut-off three-byte sequence, bytes UTF-8 never uses, an overlong `/`, and a
/// surrogate.
const BROKEN: &[&[u8]] = &[
    &[0x80],
    &[0xBF],
    &[0xC3],
    &[0xE2, 0x82],
    &[0xFF],
    &[0xFE],
    &[0xC0, 0xAF],
    &[0xED, 0xA0, 0x80],
    &[0xF4, 0x90, 0x80, 0x80],
];

/// `text` with one to three broken sequences written into it, escaped.
pub(crate) fn break_utf8(rng: &mut Rng, text: &str) -> String {
    let mut text = text.to_owned();
    for _ in 0..rng.between(1, 3) {
        let at = rng.char_boundary(&text);
        let escaped: String = rng.pick(BROKEN).iter().map(|&b| escape(b)).collect();
        text.insert_str(at, &escaped);
    }
    text
}

/// Checks that each Laros file set from bytes that aren't UTF-8 reports exactly one `S001`,
/// at the whole file, naming its first bad byte and that byte's line, and that no other file
/// reports one. Returns whether any file reported one.
pub(crate) fn check_bad_bytes_reported(
    files: &[ProjectFile],
    observation: &Observation,
) -> Result<bool, Failure> {
    let mut reported = false;
    for (path, diagnostics) in &observation.diagnostics {
        let s001: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.code() == Code::S001)
            .collect();
        let bytes = files
            .iter()
            .find(|file| file.path == *path)
            .and_then(|file| file.bytes.as_deref());
        let expected = bytes.and_then(|bytes| {
            let bad_at = std::str::from_utf8(bytes).err()?.valid_up_to();
            let line = bytes[..bad_at].iter().filter(|&&b| b == b'\n').count() + 1;
            let line = u32::try_from(line).expect("a line number");
            Some([
                Arg::Text(format!("0x{:02X}", bytes[bad_at]).into()),
                Arg::Count(line),
            ])
        });
        let matches = match (&expected, s001.as_slice()) {
            (None, []) => true,
            (Some(args), [only]) => {
                only.anchor == Anchor::File(path.clone()) && only.message.args() == args
            }
            _ => false,
        };
        if !matches {
            return Err(Failure::new(
                "bad UTF-8 is one S001 at the whole file",
                "a file's S001 list is not the one its bytes call for",
                format!("{path:?}: expected the S001 args {expected:?}, got {s001:?}"),
            ));
        }
        reported |= expected.is_some();
    }
    Ok(reported)
}

fn escape(byte: u8) -> char {
    char::from_u32(ESCAPE_BASE + u32::from(byte)).expect("a private-use character")
}

/// The bytes `text` stands for: each escape its byte, every other character its UTF-8.
pub(crate) fn unescape(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len());
    for ch in text.chars() {
        match u32::from(ch).checked_sub(ESCAPE_BASE) {
            Some(byte @ 0x80..=0xFF) => bytes.push(u8::try_from(byte).expect("a byte")),
            _ => bytes.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes()),
        }
    }
    bytes
}

#[test]
fn escaped_bytes_read_back_as_the_bytes_they_stand_for() {
    let text: String = ['a', escape(0xC3), 'é', escape(0xFF)].into_iter().collect();
    assert_eq!(unescape(&text), [b'a', 0xC3, 0xC3, 0xA9, 0xFF]);
    assert_eq!(unescape("\u{F741}"), "\u{F741}".as_bytes());
}
