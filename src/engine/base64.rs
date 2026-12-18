fn value_of(letter: u8) -> Option<u8> {
    match letter {
        b'A'..=b'Z' => Some(letter - b'A'),
        b'a'..=b'z' => Some(letter - b'a' + 26),
        b'0'..=b'9' => Some(letter - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

pub fn bytes_in(text: &str) -> Option<Vec<u8>> {
    let letters = text.trim_end_matches('=').as_bytes();
    let mut bytes = Vec::with_capacity(letters.len() / 4 * 3 + 3);
    for group in letters.chunks(4) {
        let mut held = 0_u32;
        for letter in group {
            held = held << 6 | u32::from(value_of(*letter)?);
        }
        let missing = u32::try_from(4 - group.len()).ok()?;
        let [_, first, second, third] = (held << (6 * missing)).to_be_bytes();
        match missing {
            0 => bytes.extend([first, second, third]),
            1 => bytes.extend([first, second]),
            2 => bytes.push(first),
            _ => return None,
        }
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::bytes_in;

    #[test]
    fn texts_of_each_length_are_read() {
        for (text, bytes) in [
            ("", ""),
            ("Zg==", "f"),
            ("Zm8=", "fo"),
            ("Zm9v", "foo"),
            ("Zm9vYmE=", "fooba"),
            ("Zm9vYmFy", "foobar"),
        ] {
            assert_eq!(bytes_in(text).unwrap(), bytes.as_bytes(), "{text}");
        }
    }

    #[test]
    fn each_letter_has_its_value() {
        let letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let bytes = bytes_in(letters).unwrap();
        assert_eq!(bytes.len(), 48);
        assert_eq!(bytes[..6], [0, 16, 131, 16, 81, 135]);
        assert_eq!(bytes[42..], [227, 158, 187, 243, 223, 191][..]);
        assert_eq!(bytes_in("+/+/").unwrap(), [251, 255, 191]);
    }

    #[test]
    fn a_text_that_is_no_base64_is_refused() {
        for text in ["Z", "Zm9*", "Zm9vY"] {
            assert_eq!(bytes_in(text), None, "{text}");
        }
    }
}
