//! Host console input bytes made safe for one log line.
use alloc::string::String;
use core::fmt::Write;

/// `byte` as printable ASCII text: itself when printable, the usual control
/// notation (`^C`, `^@`, `^?`) or an escape. The result holds no newline or
/// non-ASCII byte, so one input byte cannot forge or split a log line.
pub fn byte_text(byte: u8) -> String {
    match byte {
        b'\n' => "\\n".into(),
        b'\r' => "\\r".into(),
        b'\t' => "\\t".into(),
        b'\\' => "\\\\".into(),
        b'\'' => "\\'".into(),
        0..=0x1f => {
            let mut text = String::from("^");
            text.push(char::from(byte + 0x40));
            text
        }
        0x20..=0x7e => char::from(byte).into(),
        0x7f => "^?".into(),
        _ => {
            let mut text = String::new();
            let _ = write!(text, "\\x{byte:02x}");
            text
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_bytes_have_one_line_ascii_descriptions() {
        assert_eq!(byte_text(0x03), "^C");
        assert_eq!(byte_text(0), "^@");
        assert_eq!(byte_text(0x7f), "^?");
        assert_eq!(byte_text(b'a'), "a");
        assert_eq!(byte_text(b' '), " ");
        assert_eq!(byte_text(b'\n'), "\\n");
        assert_eq!(byte_text(b'\r'), "\\r");
        assert_eq!(byte_text(b'\\'), "\\\\");
        assert_eq!(byte_text(b'\''), "\\'");
        assert_eq!(byte_text(0xff), "\\xff");
        for byte in 0..=u8::MAX {
            let text = byte_text(byte);
            assert!(text.is_ascii(), "{byte}: {text:?}");
            assert!(!text.contains(['\n', '\r']), "{byte}: {text:?}");
        }
    }
}
