//! Drives genuine Trame source; the bootstrap contributes no collection algorithm.
use trame_collections_checks::{execute, pointer, uint};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pushed = execute(
        "vector",
        "push",
        vec![pointer(1), uint(4), uint(0), uint(9)],
        &[vec![0; 4]],
        false,
        true,
    )?;
    let bytes = pushed.allocation(1).unwrap().bytes();
    let words: Vec<u64> = bytes[8..bytes.len() - 8]
        .as_chunks::<8>()
        .0
        .iter()
        .map(|w| u64::from_le_bytes(*w))
        .collect();
    let popped = execute(
        "vector",
        "pop",
        vec![pointer(1), uint(4), uint(1)],
        &[words],
        true,
        false,
    )?;
    let result = popped.result(0).unwrap();
    let values: Vec<String> = result
        .iter()
        .map(|d| match d {
            trame_systems_ir_provisional::machine::Data::Int(_, v) => v.to_string(),
            _ => panic!("integer"),
        })
        .collect();
    println!(
        "!1 (example stack_roundtrip length {} status {} value {})",
        values[1], values[0], values[2]
    );
    Ok(())
}
