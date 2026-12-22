//! Development bootstrap and bounded execution harness for authoritative Trame sources.
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts},
    machine::{Data, Effects, Machine},
};

pub const SCALAR: &[u8] = include_bytes!("../../scalar.trame");
pub const BITS: &[u8] = include_bytes!("../../bits.trame");

/// Explicit development signature registry, independent of decoded declarations.
pub fn contracts() -> Contracts {
    let specs = [
        ("checked_add", "u64 u64", "u64 bool"),
        ("checked_signed_add", "i64 i64", "i64 bool"),
        ("checked_signed_sub", "i64 i64", "i64 bool"),
        ("checked_signed_mul", "i64 i64", "i64 bool"),
        ("signed_div_rem", "i64 i64", "i64 i64 bool"),
        ("lerp", "u64 u64 u64 u64", "u64 bool"),
        ("factorial", "u64", "u64 bool"),
        ("floor_log", "u64 u64", "u8 bool"),
        ("next_power_of_two", "u64", "u64 bool"),
        ("floor_power_of_two", "u64", "u64"),
        ("checked_sub", "u64 u64", "u64 bool"),
        ("checked_mul", "u64 u64", "u64 bool"),
        ("div_rem", "u64 u64", "u64 u64 bool"),
        ("ceil_div", "u64 u64", "u64 bool"),
        ("round_div", "u64 u64", "u64 bool"),
        ("align_down", "u64 u64", "u64 bool"),
        ("align_up", "u64 u64", "u64 bool"),
        ("min", "u64 u64", "u64"),
        ("max", "u64 u64", "u64"),
        ("clamp", "u64 u64 u64", "u64 bool"),
        ("abs_diff", "u64 u64", "u64"),
        ("midpoint", "u64 u64", "u64"),
        ("saturating_add", "u64 u64", "u64"),
        ("saturating_sub", "u64 u64", "u64"),
        ("saturating_mul", "u64 u64", "u64"),
        ("gcd", "u64 u64", "u64"),
        ("lcm", "u64 u64", "u64 bool"),
        ("checked_pow", "u64 u64", "u64 bool"),
        ("isqrt", "u64", "u64"),
        ("signed_min", "i64 i64", "i64"),
        ("signed_max", "i64 i64", "i64"),
        ("magnitude", "i64", "u64"),
        ("signum", "i64", "i64"),
        ("popcount", "u64", "u8"),
        ("trailing_zeros", "u64", "u8"),
        ("leading_zeros", "u64", "u8"),
        ("bit_width", "u64", "u8"),
        ("first_set", "u64", "u8 bool"),
        ("last_set", "u64", "u8 bool"),
        ("is_power_of_two", "u64", "bool"),
        ("rotate_left", "u64 u8", "u64"),
        ("rotate_right", "u64 u8", "u64"),
        ("reverse_bits", "u64", "u64"),
        ("swap_bytes", "u64", "u64"),
        ("low_mask", "u8", "u64 bool"),
        ("extract", "u64 u8 u8", "u64 bool"),
        ("insert", "u64 u64 u8 u8", "u64 bool"),
    ];
    let types = |s: &str| {
        s.split_whitespace()
            .map(|t| match t {
                "bool" => Type::Bool,
                _ => Type::integer(t),
            })
            .collect()
    };
    specs
        .into_iter()
        .map(|(name, input, output)| {
            (
                format!("{name}_contract"),
                Contract {
                    inputs: types(input),
                    outputs: types(output),
                    ..Contract::default()
                },
            )
        })
        .collect()
}

/// Select an entry in the private evaluator and retain exact original source bytes.
pub fn execute(
    source: &[u8],
    entry: &str,
    args: Vec<Data>,
) -> trame_systems_ir_provisional::Result<Machine> {
    let mut module = Module::decode(source)?;
    module.entry = entry.into();
    let mut machine = Machine::new(
        module,
        &contracts(),
        args,
        BTreeMap::new(),
        Effects::default(),
    )?;
    machine.run_isolated(30_000)?;
    Ok(machine)
}

#[cfg(test)]
mod tests;
