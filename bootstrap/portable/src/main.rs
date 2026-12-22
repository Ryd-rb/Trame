//! Fixed public development run. No files, subprocesses or external
//! compiler services are consulted by the portable executable.
#![forbid(unsafe_code)]
mod replay;
use replay::{BATCH_ID, CORPUS, Loans, Target, atom, digest, examples, rebuild};
use std::io::{self, Write};
use trame_portable::{CLOCKS, LENGTHS, LINKED, Program, SITES, SOURCES, WORDS};

fn main() {
    let mut loans = Loans::new();
    let mut guest = Program::installed().expect("checked installed code");
    assert_eq!(guest.entry(), "emit_core");
    examples(&guest, &mut loans);
    for _ in 0..2 {
        let (_, image) = rebuild(
            &guest,
            &mut loans,
            &Target {
                sources: SOURCES,
                lengths: LENGTHS,
                linked: LINKED,
                words: WORDS,
                clocks: CLOCKS,
            },
        );
        guest = Program::checked(&image).expect("exact seed equality");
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
