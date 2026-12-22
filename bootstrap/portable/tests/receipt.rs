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

#[test]
fn source_maps_bind_each_compiler_and_optimizer_generation() {
    use trame_portable::{mapping as m, power as p};
    let raw = include_bytes!("../evidence/sites.trc");
    let batch = include_bytes!("../../rebuild/evidence/batch.trc");
    let parsed = parse(batch).unwrap();
    let cases = parsed["products"].as_array().unwrap().len();
    let compiler = m::Compiler::checked(m::WORDS, m::SITES).unwrap();
    let image = compiler.program();
    assert_eq!(image.entry(), "emit_sites");
    assert_eq!(cases, 18);
    let subject = |sources: &[u8],
                   lengths: &[u8],
                   linked: &[u8],
                   code: &[u8],
                   sites: &[u8],
                   clocks: (u64, u64),
                   ticks: u64| {
        let (sizes, tail) = lengths.as_chunks::<8>();
        assert!(tail.is_empty());
        assert_eq!(
            sizes.iter().map(|n| u64::from_le_bytes(*n)).sum::<u64>(),
            sources.len() as u64
        );
        value!([
            digest(sources),
            digest(lengths),
            digest(linked),
            digest(code),
            digest(sites),
            clocks.0,
            clocks.1,
            ticks
        ])
    };
    assert_eq!(m::LENGTHS.len(), 16 * 8);
    assert!(m::PARTS.starts_with(SOURCES));
    assert!(m::LENGTHS.starts_with(LENGTHS));
    let expected = value!({
        "batch":digest(batch),
        "blocks":image.block_count(),
        "cases":cases,
        "compiler":subject(m::PARTS,m::LENGTHS,m::LINKED,m::WORDS,m::SITES,m::CLOCKS,271_094_462),
        "controls":[
            subject(SOURCES,LENGTHS,LINKED,WORDS,SITES.as_bytes(),CLOCKS,261_630_307),
            subject(p::PARTS,p::LENGTHS,p::LINKED,p::WORDS,p::SITES.as_bytes(),p::CLOCKS,22_294_818)
        ],
        "format":"trame.mapped-rebuild/1",
        "functions":image.function_count(),
        "generations":2,
        "instructions":image.instruction_count(),
        "scope":"closed-compiler-core"
    });
    assert_eq!(parse(raw).unwrap(), expected);
    assert_eq!(to_vec(&expected).unwrap(), raw);
}

#[test]
fn controls_reject_otherwise_well_formed_locations() {
    use trame_portable::{Fault, mapping as m, power as p};
    assert!(matches!(
        Program::checked_with_sites(WORDS, m::SITES),
        Err(Fault::Image)
    ));
    assert!(matches!(
        p::Pass::checked_with_sites(p::WORDS, SITES.as_bytes()),
        Err(Fault::Image)
    ));
    for (words, sites, pass) in [(WORDS, SITES, false), (p::WORDS, p::SITES, true)] {
        let mut names = sites.as_bytes().to_vec();
        let byte = names.len() - 2;
        names[byte] = if names[byte] == b'x' { b'y' } else { b'x' };
        if pass {
            assert!(matches!(
                p::Pass::checked_with_sites(words, &names),
                Err(Fault::Image)
            ));
        } else {
            assert!(matches!(
                Program::checked_with_sites(words, &names),
                Err(Fault::Image)
            ));
        }
    }
}
