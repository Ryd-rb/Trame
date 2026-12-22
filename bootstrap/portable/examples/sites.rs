//! Two builds with guest-supplied locations. The same compiler also
//! rebuilds the previous compiler and the separate optimizer as controls.
#![forbid(unsafe_code)]
#[path = "../src/replay.rs"]
mod replay;
use replay::{BATCH_ID, CORPUS, Loans, Target, atom, digest, examples, rebuild};
use std::io::{self, Write};
use trame_portable::{
    self as old, Buffers, Program, difference,
    mapping::{self, Compiler},
    power,
};

const SELF: Target = Target {
    sources: mapping::PARTS,
    lengths: mapping::LENGTHS,
    linked: mapping::LINKED,
    words: mapping::WORDS,
    clocks: mapping::CLOCKS,
};
const PREVIOUS: Target = Target {
    sources: old::SOURCES,
    lengths: old::LENGTHS,
    linked: old::LINKED,
    words: old::WORDS,
    clocks: old::CLOCKS,
};
const PASS: Target = Target {
    sources: power::PARTS,
    lengths: power::LENGTHS,
    linked: power::LINKED,
    words: power::WORDS,
    clocks: power::CLOCKS,
};

struct ResultBytes {
    image: Vec<u8>,
    names: Vec<u8>,
    ticks: u64,
}

fn generation(
    guest: &Compiler<'_>,
    loans: &mut Loans,
    target: &Target,
    expected: &[u8],
    budget: u64,
) -> ResultBytes {
    let (fresh, image) = rebuild(guest.program(), loans, target);
    let size = 130 + 3 * fresh.len();
    let mut names = vec![0xa5; expected.len()];
    let mut marks = vec![0xff; expected.len().div_ceil(8)];
    let run = guest
        .sites(
            &fresh,
            Buffers {
                scratch: &mut vec![0xa5; 8 * size],
                scratch_marks: &mut vec![0xff; size],
                output: &mut names,
                output_marks: &mut marks,
            },
            loans.lend(),
            budget,
            |_| {},
        )
        .expect("emit locations");
    assert_eq!(
        (run.status, run.part, run.value),
        (0, None, expected.len() as u64)
    );
    assert_eq!(difference(expected, &names), None, "observation table");
    ResultBytes {
        image,
        names,
        ticks: run.ticks,
    }
}

fn subject(target: &Target, result: &ResultBytes) -> String {
    format!(
        "[{} {} {} {} {} {} {} {}]",
        digest(target.sources),
        digest(target.lengths),
        digest(target.linked),
        digest(&result.image),
        digest(&result.names),
        target.clocks.0,
        target.clocks.1,
        result.ticks
    )
}

fn main() {
    let mut loans = Loans::new();
    let seed = Compiler::checked(mapping::WORDS, mapping::SITES).unwrap();
    examples(seed.program(), &mut loans);
    let a = generation(&seed, &mut loans, &SELF, mapping::SITES, 500_000_000);
    let first = Compiler::checked(&a.image, &a.names).unwrap();
    examples(first.program(), &mut loans);
    let b = generation(&first, &mut loans, &SELF, mapping::SITES, a.ticks);
    assert_eq!(a.ticks, b.ticks);
    let second = Compiler::checked(&b.image, &b.names).unwrap();
    let p = second.program();
    examples(p, &mut loans);

    let prior = generation(
        &second,
        &mut loans,
        &PREVIOUS,
        old::SITES.as_bytes(),
        500_000_000,
    );
    let old = Program::checked_with_sites(&prior.image, &prior.names).unwrap();
    examples(&old, &mut loans);
    let opt = generation(
        &second,
        &mut loans,
        &PASS,
        power::SITES.as_bytes(),
        100_000_000,
    );
    let pass = power::Pass::checked_with_sites(&opt.image, &opt.names).unwrap();
    let mut result = [0xa5; 264];
    let mut control = [0xa5; 264];
    let mut marks = [0; 33];
    let r = pass
        .propose(
            b"!u1\nconst 15 8\nmulw 0 0 15\nret 0 0 15",
            &mut result,
            &mut marks,
            loans.lend(),
            250_000,
            |_| {},
        )
        .unwrap();
    let s = old
        .encode(
            b"!u1\nconst 15 8\nshl 0 0 3\nret 0 0 15",
            &mut control,
            &mut marks,
            loans.lend(),
            250_000,
            |_| {},
        )
        .unwrap();
    assert_eq!((r.status, s.status, r.value, s.value), (0, 0, 20, 20));
    assert_eq!(difference(&control, &result), None);
    let receipt = format!(
        "!1 (batch {} blocks {} cases {} compiler {} controls [{} {}] format trame.mapped-rebuild/1 functions {} generations 2 instructions {} scope closed-compiler-core)",
        atom(BATCH_ID),
        p.block_count(),
        CORPUS.len(),
        subject(&SELF, &b),
        subject(&PREVIOUS, &prior),
        subject(&PASS, &opt),
        p.function_count(),
        p.instruction_count()
    );
    io::stdout()
        .lock()
        .write_all(receipt.as_bytes())
        .expect("write compact receipt");
}
