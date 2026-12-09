//! Recursive Length Prefix encoding primitives.
//!
//! Callers encode nested payloads bottom-up: byte strings first, then lists
//! that contain the already-encoded children.

/// Encode one byte string using the RLP string rules.
pub fn encode_bytes(data: &[u8]) -> Vec<u8> {
    if data.len() == 1 && data[0] < 0x80 {
        return vec![data[0]];
    }
    let mut out = encode_length(data.len(), 0x80);
    out.extend_from_slice(data);
    out
}

/// Encode a list whose members are already encoded.
pub fn encode_list(items: &[Vec<u8>]) -> Vec<u8> {
    let payload: usize = items.iter().map(Vec::len).sum();
    let mut out = encode_length(payload, 0xc0);
    for item in items {
        out.extend_from_slice(item);
    }
    out
}

/// Shared length prefix: 0x80 for strings, 0xc0 for lists.
fn encode_length(len: usize, offset: u8) -> Vec<u8> {
    if len <= 55 {
        return vec![offset + len as u8];
    }
    let be = len.to_be_bytes();
    let first = be.iter().position(|b| *b != 0).unwrap_or(be.len() - 1);
    let width = be.len() - first;
    let mut out = Vec::with_capacity(width + 1);
    out.push(offset + 55 + width as u8);
    out.extend_from_slice(&be[first..]);
    out
}

/// Lowercase hex without a 0x prefix.
pub fn to_hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(char::from_digit((byte >> 4) as u32, 16).expect("nibble"));
        text.push(char::from_digit((byte & 0x0f) as u32, 16).expect("nibble"));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::{encode_bytes, encode_list, to_hex};

    #[test]
    fn single_low_byte_is_itself() {
        assert_eq!(encode_bytes(&[0x01]), vec![0x01]);
    }

    #[test]
    fn single_high_byte_gets_prefix() {
        assert_eq!(encode_bytes(&[0x80]), vec![0x81, 0x80]);
    }

    #[test]
    fn empty_string_is_0x80() {
        assert_eq!(encode_bytes(&[]), vec![0x80]);
    }

    #[test]
    fn short_string_gets_single_byte_prefix() {
        assert_eq!(to_hex(&encode_bytes(b"dog")), "83646f67");
    }

    #[test]
    fn fifty_five_byte_string_stays_short() {
        let encoded = encode_bytes(&[0x61; 55]);
        assert_eq!(encoded[0], 0xb7);
        assert_eq!(encoded.len(), 56);
    }

    #[test]
    fn long_string_uses_length_of_length() {
        let encoded = encode_bytes(&[0x61; 56]);
        assert_eq!(encoded[0], 0xb8);
        assert_eq!(encoded[1], 56);
        assert_eq!(encoded.len(), 58);
    }

    #[test]
    fn flat_list_of_three_bytes() {
        let items: Vec<Vec<u8>> = [0x01, 0x02, 0x03]
            .iter()
            .map(|b| encode_bytes(&[*b]))
            .collect();
        assert_eq!(to_hex(&encode_list(&items)), "c3010203");
    }

    #[test]
    fn empty_list_is_0xc0() {
        assert_eq!(to_hex(&encode_list(&[])), "c0");
    }

    #[test]
    fn nested_list_keeps_inner_prefix() {
        let inner = encode_list(&[encode_bytes(&[0x01]), encode_bytes(&[0x02])]);
        let outer = encode_list(&[inner, encode_bytes(&[0x03])]);
        assert_eq!(to_hex(&outer), "c4c2010203");
    }

    #[test]
    fn long_list_payload_uses_length_of_length() {
        let items: Vec<Vec<u8>> = (0..60).map(|i| encode_bytes(&[i as u8])).collect();
        let encoded = encode_list(&items);
        assert_eq!(encoded[0], 0xf8);
        assert_eq!(encoded[1], 60);
        assert_eq!(encoded.len(), 62);
    }
}
