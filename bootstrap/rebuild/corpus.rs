//! Public development corpus. Every valid and malformed input has the
//! original UM16 header, so rejection is distinct from an unsupported version.
use trame_bootstrap::IMAGE_CAPACITY;
use trame_wire::compact::{to_vec, value};

pub const BUDGET: u64 = 250_000;
pub const ORIGINAL: &[u8] = b"!u1\nconst 0 1\nret 0 0 0";
pub const SUBSTITUTE: &[u8] = b"!u1\nconst 0 2\nret 0 0 0";

pub fn inputs() -> Vec<Vec<u8>> {
    let mut cases=[
        &include_bytes!("../../examples/split.trame")[..],
        ORIGINAL,
        SUBSTITUTE,
        b"!u1\nconst 0 65535\nmov 15 0\naddw 0 1 2\nsubw 3 4 5\nule 6 7 8\neq 9 10 11\nand 12 13 14\nxor 15 15 15\nor 7 8 9\nshr 11 11 15\nshl 10 2 0\nmulw 1 2 3\nult 3 4 5\nbr0 0 14\njmp 15\nret 0 0 0",
        b"!u1\r\nconst 15 65535\r\nret 15 0 15\r\n",
        b"!u1\nret 0 1 2\nret 0 0 0",
        b"!u1\nret 0 0 0\njmp 0",
        b"!u1\nconst 0 65536\nret 0 0 0",
        b"!u1\nmov 1 2",
        b"!u1\nret 16 0 0",
        b"!u1\nshl 1 1 16\nret 0 0 0",
        b"!u1\nbr0 0 3\nret 0 0 0",
        b"!u1\nret 00 0 0",
        b"!u1\nret 0 0",
        b"!u1\nRET 0 0 0",
        b"!u1\n",
    ].map(<[u8]>::to_vec).to_vec();
    cases.push(format!("!u1\njmp 63\n{}ret 0 0 0\n", "mov 0 0\n".repeat(62)).into_bytes());
    cases.push(format!("!u1\n{}ret 0 0 0\n", "mov 0 0\n".repeat(64)).into_bytes());
    cases
}

pub struct Row {
    pub source: Vec<u8>,
    pub status: u8,
    pub position: u64,
    pub ticks: u64,
    pub bytes: Option<Vec<u8>>,
}

pub fn observe<E: std::fmt::Debug>(
    encoder: impl Fn(&[u8], &mut [u8], &mut [u8], u64) -> Result<(u8, u64, u64), E>,
) -> Vec<Row> {
    inputs()
        .into_iter()
        .map(|source| {
            let mut out = vec![0xa5; IMAGE_CAPACITY];
            let mut marks = vec![0x5a; IMAGE_CAPACITY.div_ceil(8)];
            let (status, position, ticks) =
                encoder(&source, &mut out, &mut marks, BUDGET).expect("encoder fault");
            let bytes = if status == 0 {
                assert!(position <= IMAGE_CAPACITY as u64);
                for i in 0..IMAGE_CAPACITY {
                    assert_eq!(
                        marks[i / 8] & (1 << (i % 8)) != 0,
                        i < position as usize,
                        "unexpected byte at {i}"
                    );
                }
                out.truncate(position as usize);
                Some(out)
            } else {
                assert!(
                    matches!(status, 1..=7 | 10),
                    "resource or unsupported disposition"
                );
                None
            };
            Row {
                source,
                status,
                position,
                ticks,
                bytes,
            }
        })
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(out, "{byte:02x}").unwrap()
    }
    out
}

pub fn tape(rows: &[Row]) -> Vec<u8> {
    let cases: Vec<_> = rows
        .iter()
        .map(|r| {
            let source = std::str::from_utf8(&r.source).expect("fixed text corpus");
            let output = r.bytes.as_deref().map(hex);
            value!([source, r.status, r.position, r.ticks, output])
        })
        .collect();
    to_vec(&value!({"format":"trame.compiler-observations/1","cases":cases})).unwrap()
}
