//! Saves as the player copies them: gzip, then base64.

use std::io::{Read, Write};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};

use crate::LoadError;

/// Far above any real save, so that a tiny text can't fill the memory.
const MAX_BYTES: u64 = 50_000_000;

pub fn pack(json: &str) -> String {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    let packed = encoder
        .write_all(json.as_bytes())
        .and_then(|()| encoder.finish());
    STANDARD.encode(packed.expect("writing to memory can't fail"))
}

pub fn unpack(text: &str) -> Result<String, LoadError> {
    let damaged = || LoadError("this isn't a complete save text".to_owned());
    // Pasting through a chat or mail can add line breaks.
    let text: String = text.split_whitespace().collect();
    let packed = STANDARD.decode(text).map_err(|_| damaged())?;
    let mut json = String::new();
    GzDecoder::new(&packed[..])
        .take(MAX_BYTES)
        .read_to_string(&mut json)
        .map_err(|_| damaged())?;
    Ok(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpacks_what_it_packed() {
        let json = r#"{"name":"Härnösand"}"#;
        let text = pack(json);
        assert_eq!(unpack(&text).unwrap(), json);

        let (start, end) = text.split_at(20);
        assert_eq!(unpack(&format!(" {start}\r\n{end}\n")).unwrap(), json);
    }

    #[test]
    fn makes_saves_smaller() {
        let json = "\"forest\",".repeat(500);
        assert!(pack(&json).len() < json.len() / 10);
    }

    #[test]
    fn refuses_damaged_text() {
        let text = pack(r#"{"some":"save"}"#);
        for bad in [
            "",
            "hello!",
            "aGVsbG8=",
            &text[4..],
            &text[..text.len() - 8],
        ] {
            assert!(unpack(bad).is_err(), "accepted `{bad}`");
        }
    }
}
