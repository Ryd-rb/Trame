//! The sole live text decoder is compact transport 1.
use crate::{Diagnostic, compact};
pub(crate) fn read(bytes: &[u8]) -> Result<compact::Value, Diagnostic> {
    compact::parse(bytes).map_err(|e| Diagnostic::new(e.code, "", e.detail))
}
