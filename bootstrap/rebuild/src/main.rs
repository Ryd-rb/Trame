//! Repeat the closed rebuild observations and write exact public products
//! for the separately compiled independent checker.
#![forbid(unsafe_code)]
#[path = "../corpus.rs"]
mod corpus;

use sha2::{Digest, Sha256};
use std::io::{self, Write};
use trame_bootstrap::{Bootstrap, IMAGE_CAPACITY};
use trame_rebuild::{GENERATED_RUST, LINK_TICKS, LINKED_SOURCE, encode};
use trame_wire::{
    Kind, Record,
    compact::{to_vec, value},
    parse_record,
};

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn verify() -> Vec<u8> {
    let rows = corpus::observe(encode);
    let observations = corpus::tape(&rows);
    assert!(
        observations == include_bytes!(concat!(env!("OUT_DIR"), "/first.trc")),
        "unequal encoder observations"
    );
    let model = Bootstrap::installed().expect("fixed encoder");
    let mut accepted = 0usize;
    for (number, r) in rows.iter().enumerate() {
        let src = &r.source;
        let old = model.interpret(src, IMAGE_CAPACITY).expect("encoder model");
        assert_eq!(
            (r.status, r.position, r.ticks),
            (old.status, old.position, old.ticks),
            "case {number}"
        );
        assert_eq!(r.bytes, old.image, "case {number}");
        match parse_record(Kind::Program, src) {
            Ok(record) => {
                let Record::Program(program) = record.record() else {
                    panic!("program")
                };
                assert_eq!(
                    r.bytes,
                    Some(trame_encode::emit(program).expect("host encoder"))
                );
                accepted += 1;
            }
            Err(e) => {
                assert!(r.bytes.is_none(), "unexpected image {number}");
                if matches!(r.status, 6 | 7 | 10) {
                    assert_eq!(old.diagnostic(), e.code)
                }
                if matches!(r.status, 6 | 7) {
                    assert_eq!(format!("/code/{}", r.position), e.path)
                }
            }
        }
    }
    assert!(accepted > 0 && accepted < rows.len());
    let pins = include_bytes!("../inputs.tsv");
    to_vec(&value!({
        "format":"trame.compiler-rebuild/1",
        "scope":"closed-development-modules",
        "pins":digest(pins),
        "sources":[LINKED_SOURCE.len(),digest(LINKED_SOURCE)],
        "rust":[GENERATED_RUST.len(),digest(GENERATED_RUST)],
        "linkTicks":LINK_TICKS,
        "accepted":accepted,
        "products":trame_wire::compact::parse(&observations).unwrap()["cases"]
    }))
    .unwrap()
}
fn main() {
    let result = verify();
    io::stdout()
        .lock()
        .write_all(&result)
        .expect("write compact receipt");
}
