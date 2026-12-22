//! Derive the exact record through the normal compact encoder, separately
//! from the standalone executable's small fixed-format writer.
#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};
use trame_portable::{CLOCKS, LENGTHS, LINKED, Program, SITES, SOURCES, WORDS};
use trame_wire::compact::{parse, to_vec, value};

fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

#[test]
fn receipt_binds_the_installed_code_and_all_public_inputs() {
    let raw = include_bytes!("../evidence/rebuild.trc");
    let batch = include_bytes!("../../rebuild/evidence/batch.trc");
    let observed = parse(batch).expect("bound public cases");
    let cases = observed["products"].as_array().expect("products");
    let image = Program::installed().expect("checked program");
    assert_eq!(image.entry(), "emit_core");
    assert_eq!(cases.len(), 18);
    assert_eq!(LENGTHS.len(), 15 * 8);
    assert_eq!(
        SOURCES.len() as u64,
        LENGTHS
            .as_chunks::<8>()
            .0
            .iter()
            .map(|n| u64::from_le_bytes(*n))
            .sum::<u64>()
    );
    let expected = value!({
        "batch":digest(batch),
        "blocks":image.block_count(),
        "cases":cases.len(),
        "code":[WORDS.len(),digest(WORDS)],
        "emitTicks":CLOCKS.1,
        "format":"trame.portable-rebuild/1",
        "functions":image.function_count(),
        "generations":2,
        "instructions":image.instruction_count(),
        "lengths":digest(LENGTHS),
        "linkTicks":CLOCKS.0,
        "scope":"closed-compiler-core",
        "sites":digest(SITES.as_bytes()),
        "source":[LINKED.len(),digest(LINKED)],
        "subjects":digest(SOURCES)
    });
    assert_eq!(parse(raw).unwrap(), expected);
    assert_eq!(to_vec(&expected).unwrap(), raw);
}
