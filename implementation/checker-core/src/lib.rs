//! Checker-owned framing for UM16 images. A successful frame check does not validate instructions.
#![forbid(unsafe_code)]

#[derive(Debug, PartialEq, Eq)]
pub enum FrameError {
    Header,
    Version,
    Reserved,
    Count,
    Length,
}

/// Return one exact four-byte chunk per declared instruction for the future decoder.
pub fn frame(image: &[u8]) -> Result<std::slice::ChunksExact<'_, u8>, FrameError> {
    let header = image.get(..8).ok_or(FrameError::Header)?;
    if &header[..4] != b"UM16" {
        return Err(FrameError::Header);
    }
    if header[4] != 1 {
        return Err(FrameError::Version);
    }
    if header[5] != 0 {
        return Err(FrameError::Reserved);
    }
    let count = u16::from_le_bytes([header[6], header[7]]);
    if !(1..=64).contains(&count) {
        return Err(FrameError::Count);
    }
    let payload = &image[8..];
    if payload.len() != 4 * usize::from(count) {
        return Err(FrameError::Length);
    }
    Ok(payload.chunks_exact(4))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: &[u8] = b"UM16\x01\x00\x01\x00\x12\x00\x0f\x01";

    #[test]
    fn accepts_correct_framing() {
        let mut words = frame(ONE).unwrap();
        assert_eq!(words.len(), 1);
        assert_eq!(words.next(), Some([18, 0, 15, 1].as_slice()));
        let mut largest = b"UM16\x01\x00\x40\x00".to_vec();
        largest.resize(8 + 4 * 64, 0);
        // Framing accepts full words even when the opcode is invalid.
        assert_eq!(frame(&largest).unwrap().len(), 64);
    }

    #[test]
    fn rejects_bad_header_fields() {
        use FrameError::*;
        for (index, bad, error) in [
            (0, 0, Header),
            (4, 2, Version),
            (5, 1, Reserved),
            (6, 0, Count),
            (6, 65, Count),
            (7, 1, Count),
        ] {
            let mut changed = ONE.to_vec();
            changed[index] = bad;
            assert_eq!(frame(&changed).unwrap_err(), error);
        }
    }

    #[test]
    fn rejects_truncation_and_trailing_data() {
        for i in 0..ONE.len() {
            assert!(frame(&ONE[..i]).is_err());
        }
        let mut changed = ONE.to_vec();
        changed.push(0);
        assert_eq!(frame(&changed).unwrap_err(), FrameError::Length);
    }
}
