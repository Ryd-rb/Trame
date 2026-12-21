//! Producer-side lexical primitives for chapter 07. They expect whole tokens.
#![forbid(unsafe_code)]

#[derive(Debug, PartialEq, Eq)]
pub enum IntegerError {
    Syntax,
    OutOfRange,
}

/// Parse an unquoted JSON number token without rounding or implicit wrapping.
pub fn unsigned(token: &[u8], upper: u64) -> Result<u64, IntegerError> {
    if token.is_empty()
        || (token[0] == b'0' && token.len() != 1)
        || !token.iter().all(u8::is_ascii_digit)
    {
        return Err(IntegerError::Syntax);
    }
    token.iter().try_fold(0u64, |v, &digit| {
        v.checked_mul(10)
            .and_then(|n| n.checked_add(u64::from(digit - b'0')))
            .filter(|&n| n <= upper)
            .ok_or(IntegerError::OutOfRange)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_boundaries() {
        assert_eq!(unsigned(b"0", 0), Ok(0));
        assert_eq!(unsigned(b"65535", 65535), Ok(65535));
        assert_eq!(unsigned(b"65536", 65535), Err(IntegerError::OutOfRange));
        assert_eq!(unsigned(b"16", 15), Err(IntegerError::OutOfRange));
    }

    #[test]
    fn integer_overflow_cannot_turn_into_a_valid_number() {
        assert_eq!(unsigned(b"18446744073709551615", u64::MAX), Ok(u64::MAX));
        assert_eq!(
            unsigned(b"18446744073709551616", u64::MAX),
            Err(IntegerError::OutOfRange)
        );
    }

    #[test]
    fn reject_other_spellings() {
        for s in ["", "01", " 1", "1 ", "1.0", "1e2", "+2", "-0", "0x0"] {
            assert_eq!(unsigned(s.as_bytes(), u64::MAX), Err(IntegerError::Syntax));
        }
    }
}
