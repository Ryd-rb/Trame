//! Build the first portable image using the native seed. No runtime
//! dependency on the seed, lowerer, parser or producer compiler is needed.
#![forbid(unsafe_code)]
#[path = "../rebuild/audit.rs"]
mod closed;
mod corpus;
#[cfg(feature = "self-host")]
mod driver_input;
mod input;
mod map_input;
mod power_input;
mod verify;
use std::{env, fs, path::PathBuf};
use trame_code_seed::{StorageLoan, emit};
use trame_native_bootstrap::{LinkStorage, link_modules};
use trame_systems_ir_provisional::Module;
use trame_wire::compact;

const LIMIT: u64 = 3_000_000_000;

fn link(src: &[u8], lengths: &[u8]) -> (Vec<u8>, u64) {
    link_with_limit(src, lengths, LIMIT)
}

fn link_with_limit(src: &[u8], lengths: &[u8], limit: u64) -> (Vec<u8>, u64) {
    let mut scratch = vec![0; 8 * (129 + 2 * src.len())];
    let mut marks = vec![0; scratch.len() / 8];
    let mut raw = vec![0; src.len()];
    let mut ready = vec![0; raw.len().div_ceil(8)];
    let r = link_modules::<false>(
        src,
        lengths,
        LinkStorage {
            scratch: &mut scratch,
            scratch_marks: &mut marks,
            output: &mut raw,
            output_marks: &mut ready,
        },
        limit,
    )
    .expect("link fault");
    assert_eq!(r.status, 0, "link part {}, value {}", r.part, r.value);
    assert_eq!(r.part, lengths.len() as u64 / 8);
    assert!(r.trace.is_empty() && r.value <= raw.len() as u64);
    raw.truncate(r.value as usize);
    (raw, r.ticks)
}

// Compare the previous byte-verified input and one pinned extension.
// Only the installed source has this exact whitespace convention.
// Also check all decoded declarations including order and contract names.
fn full_source(first: &[u8], extra: &[u8], candidate: &[u8], old: &[u8], new: &[u8]) {
    let functions = first
        .strip_prefix(old)
        .and_then(|b| b.strip_suffix(b"\n])\n"))
        .expect("linked core envelope");
    let emitter = std::str::from_utf8(extra).unwrap();
    let defs = emitter
        .strip_suffix("\n])\n")
        .unwrap()
        .split("\n  [fn ")
        .skip(1);
    let mut bytes = new.to_vec();
    bytes.extend_from_slice(functions);
    for f in defs {
        bytes.extend_from_slice(b" [fn ");
        bytes.extend_from_slice(f.as_bytes());
    }
    bytes.extend_from_slice(b"\n])\n");
    if bytes != candidate {
        let at = bytes
            .iter()
            .zip(candidate)
            .position(|(a, b)| a != b)
            .unwrap_or(bytes.len().min(candidate.len()));
        panic!(
            "joined source byte {at}, expected {:?}, received {:?}",
            bytes.get(at),
            candidate.get(at)
        )
    }
    let mut root = compact::parse(extra).unwrap();
    let mut decls = compact::parse(first).unwrap()["decls"]
        .as_array()
        .unwrap()
        .clone();
    for d in root["decls"].as_array().unwrap() {
        if d[0].as_str() == Some("fn") {
            decls.push(d.clone())
        }
    }
    root["decls"] = compact::Value::Array(decls);
    assert!(
        root == compact::parse(candidate).unwrap(),
        "unexpected declarations"
    );
}

fn checked_emit(
    linked: &[u8],
    complete: &Module,
    contracts: &trame_systems_ir_provisional::ir::Contracts,
) -> (Vec<u8>, String, u64) {
    emit_with_limit(linked, complete, contracts, LIMIT)
}

fn emit_with_limit(
    linked: &[u8],
    complete: &Module,
    contracts: &trame_systems_ir_provisional::ir::Contracts,
    limit: u64,
) -> (Vec<u8>, String, u64) {
    let n = linked.len();
    let decoded = Module::decode(linked).expect("combined source");
    decoded.validate(contracts).expect("closed emission input");
    let mut scratch = vec![0; 8 * (130 + 3 * n)];
    let mut scratch_marks = vec![0; scratch.len() / 8];
    let mut words = vec![0xa5; 8 * n];
    let mut output_marks = vec![0; words.len() / 8];
    let (s, value, emit_ticks, trace) = emit::<false>(
        linked,
        StorageLoan {
            scratch: &mut scratch,
            scratch_marks: &mut scratch_marks,
            output: &mut words,
            output_marks: &mut output_marks,
        },
        limit,
    )
    .expect("emitter fault");
    assert_eq!(s, 0, "emitter diagnostic {s} at {value}");
    assert!(trace.is_empty() && value <= n as u64);
    for (i, &byte) in output_marks.iter().enumerate() {
        assert_eq!(
            byte,
            if i < value as usize { 255 } else { 0 },
            "output word {i}"
        )
    }
    words.truncate(8 * value as usize);
    let names = verify::verify(complete, contracts, &words).expect("source-to-code check");
    assert_eq!(
        names,
        verify::verify(&decoded, contracts, &words).expect("linked-source check")
    );
    (words, names, emit_ticks)
}

fn main() {
    for name in [
        "build.rs",
        "corpus.rs",
        "power_input.rs",
        "../../progress/provisional/self-host/encoder-01/work/powers.trame",
        "../rebuild/evidence/batch.trc",
        "../rebuild/evidence/check.trc",
        "input.rs",
        "map_input.rs",
        "verify.rs",
        "../rebuild/audit.rs",
        "../rebuild/inputs.tsv",
        "../../progress/provisional/self-host/encoder-01/work/emitter.trame",
        "../../progress/provisional/self-host/encoder-01/work/sites.trame",
    ] {
        println!("cargo:rerun-if-changed={name}");
    }
    let batch = closed::frozen();
    let (core, _) = link(&batch.source, &batch.lengths);
    let (module, contracts) = batch.check(&core).expect("14 input check");
    let (complete, contracts) = input::extend(module, contracts.clone());
    let mut source = batch.source;
    let mut lengths = batch.lengths;
    source.extend_from_slice(input::EMITTER);
    lengths.extend_from_slice(&(input::EMITTER.len() as u64).to_le_bytes());
    let (linked, link_ticks) = link(&source, &lengths);
    const CORE: &[u8] = b"!s1 (name CoreLinker entry link_core decls [\n  ";
    const CODE: &[u8] = b"!s1 (name CodeEmitter entry emit_core decls [\n  ";
    const SITES: &[u8] = b"!s1 (name SiteMap entry emit_sites decls [\n  ";
    full_source(&core, input::EMITTER, &linked, CORE, CODE);
    let (words, names, emit_ticks) = checked_emit(&linked, &complete, &contracts);
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // The existing compiler remains independently reproducible. Its
    // word stream and names do not depend on the 16th module.
    let (mapped, contracts) = map_input::with_sites(complete, contracts);
    let batch = [source.as_slice(), map_input::MAP].concat();
    let parts = [
        lengths.as_slice(),
        &(map_input::MAP.len() as u64).to_le_bytes(),
    ]
    .concat();
    let (joined, link_clock) = link(&batch, &parts);
    full_source(&linked, map_input::MAP, &joined, CODE, SITES);
    let (code, labels, emit_clock) = checked_emit(&joined, &mapped, &contracts);
    #[cfg(feature = "self-host")]
    driver_input::install(&out, &batch, &parts, mapped, contracts);
    fs::write(out.join("map.rs"), format!("({link_clock},{emit_clock})")).unwrap();
    power_input::install(&out);
    fs::write(out.join("cases.rs"), corpus::fixtures()).expect("fixed public cases");
    for (name, data) in [
        ("map.sources", batch),
        ("map.lengths", parts),
        ("map.trame", joined),
        ("map.words", code),
        ("map.tsv", labels.into_bytes()),
        ("sources", source),
        ("lengths", lengths),
        ("compiler.trame", linked),
        ("compiler.words", words),
        ("sites.tsv", names.into_bytes()),
    ] {
        fs::write(out.join(name), data).expect("write checked compiler")
    }
    fs::write(
        out.join("clocks.rs"),
        format!("({link_ticks},{emit_ticks})"),
    )
    .unwrap();
}
