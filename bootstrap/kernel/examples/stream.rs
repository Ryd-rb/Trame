//! Emit a standalone local differential and performance runner for the
//! exact generated Rust kernel, with expected vectors from UM-S replay.
#![forbid(unsafe_code)]
use std::collections::BTreeMap;
use std::fmt::Write;
use trame_systems_ir_provisional::{Module, machine::*};

const INITIAL: [i32; 5] = [i32::MIN, 3, -23, i32::MAX, 42];

fn main() {
    let path = std::env::args_os().nth(1).expect("output .rs path");
    let (expansion, native) = trame_kernel::compile(include_bytes!("stream/loops.trame")).unwrap();
    let mut module = Module::decode(expansion.source.as_bytes()).unwrap();
    let word = |x: i32| Data::integer("i32", x).unwrap();
    let ptr = Data::Ptr(Pointer {
        allocation: 1,
        offset: 0,
    });
    let bytes = INITIAL.map(i32::to_le_bytes);
    let extent = Range {
        allocation: 1,
        start: 0,
        end: bytes.as_flattened().len() as u64,
    };
    let grants = Effects {
        reads: vec![extent.clone()],
        writes: vec![extent],
    };
    let mut src = format!(
        "#![forbid(unsafe_code)]\n#[derive(Debug)] pub enum Fault {{ Limit, Integer, Position, Access, Shift }}\n{native}\nconst INITIAL: [i32; 5] = {INITIAL:?};\nconst REPLAY: &str = \""
    );
    for (k, name) in ["paint", "reduce", "prefix"].iter().enumerate() {
        module.entry = (*name).into();
        for (lo, hi) in [
            (0, 5),
            (1, 4),
            (1, 2),
            (4, 2),
            (-2, -2),
            (-1, 1),
            (3, 6),
            (5, 6),
            (6, 7),
            (0, i32::MAX),
            (i32::MIN, 0),
        ] {
            for fuel in (0..=96).chain([u64::MAX]) {
                let allocation =
                    Allocation::owned(bytes.as_flattened().to_vec(), true, 4, 0).unwrap();
                let mut m = Machine::new(
                    module.clone(),
                    &expansion.contracts,
                    vec![ptr.clone(), word(lo), word(hi)],
                    BTreeMap::from([(1, allocation)]),
                    grants.clone(),
                )
                .unwrap();
                let result = match m.run_isolated(fuel) {
                    Ok(()) => {
                        let value = if k == 0 {
                            hi
                        } else {
                            (lo..hi).fold(0i32, |sum, i| sum.wrapping_add(INITIAL[i as usize]))
                        };
                        assert_eq!(m.result(0).unwrap(), [word(value)]);
                        value.to_string()
                    }
                    Err(e) => match e.0.as_str() {
                        "unresolved.step-budget" => "Limit".into(),
                        "memory.position" => "Position".into(),
                        "memory.bounds" => "Access".into(),
                        other => panic!("unexpected UM-S error {other}"),
                    },
                };
                write!(src, "{k} {lo} {hi} {fuel} {result} {}", fuel - m.tick()).unwrap();
                for &chunk in m.allocation(1).unwrap().bytes().as_chunks::<4>().0 {
                    write!(src, " {}", i32::from_le_bytes(chunk)).unwrap();
                }
                src.push('\n');
            }
        }
    }
    src.push_str("\";\n");
    src.push_str(include_str!("stream/runner.in.rs"));
    let mut file = std::fs::File::create_new(path).unwrap();
    std::io::Write::write_all(&mut file, src.as_bytes()).unwrap();
}
