//! Parser for the expression syntax accepted by the CLI.

use crate::rlp::{encode_bytes, encode_list};

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    UnexpectedChar(char),
    EmptyLiteral,
    OddDigits,
    UnclosedList,
    StrayClose,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::UnexpectedChar(c) => write!(f, "unexpected character {c:?}"),
            ParseError::EmptyLiteral => write!(f, "hex literal has no digits"),
            ParseError::OddDigits => write!(f, "hex literal needs an even digit count"),
            ParseError::UnclosedList => write!(f, "unclosed '['"),
            ParseError::StrayClose => write!(f, "']' without a matching '['"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Encode a whole expression. A single top-level item is returned as is;
/// zero or several top-level items become an RLP list.
pub fn parse_expression(input: &str) -> Result<Vec<u8>, ParseError> {
    let mut stack: Vec<Vec<Vec<u8>>> = vec![Vec::new()];
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' | '\r' | ',' => {}
            '[' => stack.push(Vec::new()),
            ']' => {
                if stack.len() == 1 {
                    return Err(ParseError::StrayClose);
                }
                let items = stack.pop().expect("guarded above");
                let encoded = encode_list(&items);
                stack.last_mut().expect("root frame").push(encoded);
            }
            _ => {
                let mut digits = String::new();
                if c == '0' && matches!(chars.peek(), Some('x') | Some('X')) {
                    chars.next();
                } else if c.is_ascii_hexdigit() {
                    digits.push(c);
                } else {
                    return Err(ParseError::UnexpectedChar(c));
                }
                while let Some(&next) = chars.peek() {
                    if next.is_ascii_hexdigit() {
                        digits.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }
                if digits.is_empty() {
                    return Err(ParseError::EmptyLiteral);
                }
                if digits.len() % 2 != 0 {
                    return Err(ParseError::OddDigits);
                }
                let bytes = decode_hex(&digits)?;
                stack.last_mut().expect("root frame").push(encode_bytes(&bytes));
            }
        }
    }
    if stack.len() != 1 {
        return Err(ParseError::UnclosedList);
    }
    let mut items = stack.pop().expect("root frame");
    if items.len() == 1 {
        Ok(items.pop().expect("checked length"))
    } else {
        Ok(encode_list(&items))
    }
}

fn decode_hex(digits: &str) -> Result<Vec<u8>, ParseError> {
    let raw = digits.as_bytes();
    let mut out = Vec::with_capacity(raw.len() / 2);
    for pair in raw.chunks(2) {
        let hi = hex_value(pair[0])?;
        let lo = hex_value(pair[1])?;
        out.push(hi << 4 | lo);
    }
    Ok(out)
}

fn hex_value(byte: u8) -> Result<u8, ParseError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        other => Err(ParseError::UnexpectedChar(other as char)),
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_expression, ParseError};
    use crate::rlp::to_hex;

    #[test]
    fn flat_byte_list() {
        let encoded = parse_expression("0x01,0x02,0x03").expect("valid input");
        assert_eq!(to_hex(&encoded), "c3010203");
    }

    #[test]
    fn nested_list_then_byte() {
        let encoded = parse_expression("[0x01,0x02],0x03").expect("valid input");
        assert_eq!(to_hex(&encoded), "c4c2010203");
    }

    #[test]
    fn single_item_stays_unwrapped() {
        let encoded = parse_expression("0x80").expect("valid input");
        assert_eq!(to_hex(&encoded), "8180");
    }

    #[test]
    fn empty_input_is_empty_list() {
        let encoded = parse_expression("").expect("valid input");
        assert_eq!(to_hex(&encoded), "c0");
    }

    #[test]
    fn bare_hex_digits_are_accepted() {
        let encoded = parse_expression("01 02").expect("valid input");
        assert_eq!(to_hex(&encoded), "c20102");
    }

    #[test]
    fn odd_digit_count_is_rejected() {
        assert_eq!(parse_expression("0x1"), Err(ParseError::OddDigits));
    }

    #[test]
    fn stray_close_is_rejected() {
        assert_eq!(parse_expression("]"), Err(ParseError::StrayClose));
    }

    #[test]
    fn unclosed_list_is_rejected() {
        assert_eq!(parse_expression("[0x01"), Err(ParseError::UnclosedList));
    }
}
