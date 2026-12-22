//! The native seed never lowers this additional module.
use super::input::append;
use sha2::{Digest, Sha256};
use trame_systems_ir_provisional::{Module, ir::Contracts};
pub const MAP: &[u8] =
    include_bytes!("../../progress/provisional/self-host/encoder-01/work/sites.trame");

pub fn with_sites(core: Module, signatures: Contracts) -> (Module, Contracts) {
    assert_eq!(
        format!("{:x}", Sha256::digest(MAP)),
        "ac85621a4267dc7a88bb9fc86ca91084a88461b2dccc23cdb49cef7b0264bb75"
    );
    let m = Module::decode(MAP).expect("fixed site generator");
    assert_eq!(m.name, "SiteMap");
    assert_eq!(m.entry, "emit_sites");
    append(
        core,
        signatures,
        m,
        &[
            ("site_byte", "ptr u64 u64 u8", "u64"),
            ("site_pc", "ptr u64 u64 u64", "u64"),
            ("site_label", "ptr u64 u64 ptr u64 u64 u8 u64", "u64"),
            (
                "site_function",
                "ptr u64 ptr u64 u64 u64 ptr u64 u64 u64",
                "u8 u64 u64 u64",
            ),
            ("emit_sites", "ptr u64 ptr u64 ptr u64", "u8 u64"),
        ],
    )
}
