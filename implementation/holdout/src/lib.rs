//! Scorer-side ordered comparison. The caller privately supplies its own expectations.
#![forbid(unsafe_code)]

#[derive(Debug, PartialEq, Eq)]
pub enum Difference {
    Missing(u16),
    Mismatch(u16),
    Trailing,
}

/// Consume ordered (k, result) records, comparing every row to an independent oracle.
/// A match covers values only. It cannot establish autonomy, provenance or effect safety.
pub fn compare(
    actual: impl IntoIterator<Item = (u16, [u16; 3])>,
    expected: impl Fn(u16) -> [u16; 3],
) -> Result<(), Difference> {
    let mut rows = actual.into_iter();
    for k in 0..=u16::MAX {
        let (id, values) = rows.next().ok_or(Difference::Missing(k))?;
        if id != k || values != expected(k) {
            return Err(Difference::Mismatch(k));
        }
    }
    if rows.next().is_some() {
        return Err(Difference::Trailing);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic(k: u16) -> [u16; 3] {
        [k, !k, 0]
    }

    fn rows() -> impl Iterator<Item = (u16, [u16; 3])> {
        (0..=u16::MAX).map(|k| (k, synthetic(k)))
    }

    #[test]
    fn full_exact_domain() {
        assert_eq!(compare(rows(), synthetic), Ok(()));
        assert_eq!(
            compare(rows().take(65535), synthetic),
            Err(Difference::Missing(65535))
        );
        let extra = rows().chain([(0, synthetic(0))]);
        assert_eq!(compare(extra, synthetic), Err(Difference::Trailing));
    }

    #[test]
    fn detect_duplicate_substituted_for_missing_input() {
        let corrupt = rows().map(|(k, t)| {
            if k == 2048 {
                (2047, synthetic(2047))
            } else {
                (k, t)
            }
        });
        assert_eq!(compare(corrupt, synthetic), Err(Difference::Mismatch(2048)));
    }

    #[test]
    fn detect_swapped_elements() {
        let swapped = rows().map(|(k, [x, y, z])| (k, [y, x, z]));
        assert_eq!(compare(swapped, synthetic), Err(Difference::Mismatch(0)));
    }
}
