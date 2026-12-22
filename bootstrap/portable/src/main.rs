//! Fixed public development run. No files, subprocesses or external
//! compiler services are consulted by the portable executable.
#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};
use std::io::{self, Write};
use trame_portable::{
    Buffers, CLOCKS, Frame, LENGTHS, LINKED, Program, SITES, SOURCES, Slot, WORDS, Workspace,
    difference,
};
pub struct Case {
    src: &'static [u8],
    status: u8,
    position: u64,
    ticks: u64,
    image: Option<&'static [u8]>,
}
include!(concat!(env!("OUT_DIR"), "/cases.rs"));

struct Loans {
    frames: Vec<Frame>,
    registers: Vec<Slot>,
    transfer: Vec<Slot>,
}
impl Loans {
    fn new() -> Self {
        Self {
            frames: vec![Frame::default(); 64],
            registers: vec![Slot::default(); 4096],
            transfer: vec![Slot::default(); 256],
        }
    }
    fn lend(&mut self) -> Workspace<'_> {
        Workspace {
            frames: &mut self.frames,
            registers: &mut self.registers,
            transfer: &mut self.transfer,
        }
    }
}

fn examples(guest: &Program<'_>, loans: &mut Loans) {
    for (i, c) in CORPUS.iter().enumerate() {
        let mut bytes = [0xa5; 264];
        let mut flags = [0xff; 33];
        let r = guest
            .encode(c.src, &mut bytes, &mut flags, loans.lend(), 250_000, |_| {})
            .expect("compiler execution");
        assert_eq!(
            (r.status, r.value, r.ticks),
            (c.status, c.position, c.ticks),
            "UM16 case {i}"
        );
        if let Some(expected) = c.image {
            assert_eq!(r.status, 0);
            assert_eq!(r.value as usize, expected.len());
            assert_eq!(
                difference(expected, &bytes[..expected.len()]),
                None,
                "UM16 case {i}"
            );
            for j in 0..264 {
                assert_eq!(flags[j / 8] & (1 << (j % 8)) != 0, j < expected.len())
            }
        } else {
            assert!(matches!(r.status, 1..=7 | 10));
        }
    }
}

fn generation(guest: &Program<'_>, loans: &mut Loans) -> Program<'static> {
    let mut scratch = vec![0xa5; 8 * (130 + 3 * SOURCES.len())];
    let mut scratch_marks = vec![0xff; scratch.len() / 8];
    let mut linked = vec![0xa5; LINKED.len()];
    let mut source_marks = vec![0xff; linked.len().div_ceil(8)];
    let linked_run = guest
        .link(
            SOURCES,
            LENGTHS,
            Buffers {
                scratch: &mut scratch,
                scratch_marks: &mut scratch_marks,
                output: &mut linked,
                output_marks: &mut source_marks,
            },
            loans.lend(),
            CLOCKS.0,
            |_| {},
        )
        .expect("link execution");
    assert_eq!(linked_run.status, 0, "link {linked_run:?}");
    assert_eq!(linked_run.part, Some((LENGTHS.len() / 8) as u64));
    assert_eq!(linked_run.value as usize, LINKED.len());
    assert_eq!(linked_run.ticks, CLOCKS.0);
    assert_eq!(difference(LINKED, &linked), None, "linked compiler");
    let mut image = vec![0xa5; WORDS.len()];
    let mut flags = vec![0xff; image.len() / 8];
    let emitted = guest
        .emit(
            &linked,
            Buffers {
                scratch: &mut scratch,
                scratch_marks: &mut scratch_marks,
                output: &mut image,
                output_marks: &mut flags,
            },
            loans.lend(),
            CLOCKS.1,
            |_| {},
        )
        .expect("emitter execution");
    assert_eq!(emitted.status, 0, "emit {emitted:?}");
    assert_eq!(emitted.value as usize, WORDS.len() / 8);
    assert_eq!(emitted.ticks, CLOCKS.1);
    assert_eq!(difference(WORDS, &image), None, "emitted compiler");
    // Parse the bytes that the preceding generation actually wrote.
    Program::checked(&image).expect("exact seed equality")
}

fn atom(id: &str) -> String {
    if id.as_bytes()[0].is_ascii_digit() {
        format!("'{id}'")
    } else {
        id.to_owned()
    }
}
fn digest(bytes: &[u8]) -> String {
    atom(&format!("{:x}", Sha256::digest(bytes)))
}

fn main() {
    let mut loans = Loans::new();
    let mut guest = Program::installed().expect("checked installed code");
    assert_eq!(guest.entry(), "emit_core");
    examples(&guest, &mut loans);
    for _ in 0..2 {
        guest = generation(&guest, &mut loans);
        examples(&guest, &mut loans);
    }
    let receipt = format!(
        "!1 (batch {} blocks {} cases {} code [{} {}] emitTicks {} format trame.portable-rebuild/1 functions {} generations 2 instructions {} lengths {} linkTicks {} scope closed-compiler-core sites {} source [{} {}] subjects {})",
        atom(BATCH_ID),
        guest.block_count(),
        CORPUS.len(),
        WORDS.len(),
        digest(WORDS),
        CLOCKS.1,
        guest.function_count(),
        guest.instruction_count(),
        digest(LENGTHS),
        CLOCKS.0,
        digest(SITES.as_bytes()),
        LINKED.len(),
        digest(LINKED),
        digest(SOURCES)
    );
    io::stdout()
        .lock()
        .write_all(receipt.as_bytes())
        .expect("write compact receipt");
}
