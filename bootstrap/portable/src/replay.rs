//! Fixed public examples and exact generation checks shared by both
//! development executables.
use sha2::{Digest, Sha256};
use trame_portable::{Buffers, Frame, Program, Slot, Workspace, difference};
pub struct Case {
    src: &'static [u8],
    status: u8,
    position: u64,
    ticks: u64,
    image: Option<&'static [u8]>,
}
include!(concat!(env!("OUT_DIR"), "/cases.rs"));

pub struct Loans {
    frames: Vec<Frame>,
    registers: Vec<Slot>,
    transfer: Vec<Slot>,
}
impl Loans {
    pub fn new() -> Self {
        Self {
            frames: vec![Frame::default(); 64],
            registers: vec![Slot::default(); 4096],
            transfer: vec![Slot::default(); 256],
        }
    }
    pub fn lend(&mut self) -> Workspace<'_> {
        Workspace {
            frames: &mut self.frames,
            registers: &mut self.registers,
            transfer: &mut self.transfer,
        }
    }
}

pub fn examples(guest: &Program<'_>, loans: &mut Loans) {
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

pub struct Target {
    pub sources: &'static [u8],
    pub lengths: &'static [u8],
    pub linked: &'static [u8],
    pub words: &'static [u8],
    pub clocks: (u64, u64),
}

pub fn rebuild(guest: &Program<'_>, loans: &mut Loans, target: &Target) -> (Vec<u8>, Vec<u8>) {
    let mut scratch = vec![0xa5; 8 * (130 + 3 * target.sources.len())];
    let mut scratch_marks = vec![0xff; scratch.len() / 8];
    let mut linked = vec![0xa5; target.linked.len()];
    let mut source_marks = vec![0xff; linked.len().div_ceil(8)];
    let linked_run = guest
        .link(
            target.sources,
            target.lengths,
            Buffers {
                scratch: &mut scratch,
                scratch_marks: &mut scratch_marks,
                output: &mut linked,
                output_marks: &mut source_marks,
            },
            loans.lend(),
            target.clocks.0,
            |_| {},
        )
        .expect("link execution");
    assert_eq!(linked_run.status, 0, "link {linked_run:?}");
    assert_eq!(linked_run.part, Some((target.lengths.len() / 8) as u64));
    assert_eq!(linked_run.value as usize, target.linked.len());
    assert_eq!(linked_run.ticks, target.clocks.0);
    assert_eq!(difference(target.linked, &linked), None, "linked compiler");
    let mut image = vec![0xa5; target.words.len()];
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
            target.clocks.1,
            |_| {},
        )
        .expect("emitter execution");
    assert_eq!(emitted.status, 0, "emit {emitted:?}");
    assert_eq!(emitted.value as usize, target.words.len() / 8);
    assert_eq!(emitted.ticks, target.clocks.1);
    assert_eq!(difference(target.words, &image), None, "emitted compiler");
    (linked, image)
}

pub fn atom(id: &str) -> String {
    if id.as_bytes()[0].is_ascii_digit() {
        format!("'{id}'")
    } else {
        id.to_owned()
    }
}
pub fn digest(bytes: &[u8]) -> String {
    atom(&format!("{:x}", Sha256::digest(bytes)))
}
