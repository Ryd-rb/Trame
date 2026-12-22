// Shared build entry. Host lowering receives only the closed, fixed,
// byte-checked compiler graph. No command line selects build inputs.
mod audit;
#[path = "../native/lower.rs"]
mod lower;
#[path = "../native/lower/output.rs"]
mod output;
use previous::{LinkStorage, link_modules};
use std::{env, fs, path::PathBuf};

fn make(prior: Option<(&[u8], &[u8], u64)>) {
    println!("cargo:rustc-check-cfg=cfg(trame_installed_frontend)");
    println!("cargo:rustc-cfg=trame_installed_frontend");
    let path = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let base = if prior.is_some() {
        path.as_path()
    } else {
        path.parent().unwrap()
    };
    for dependency in [
        "audit.rs",
        "build.rs",
        "seed.rs",
        "make.rs",
        "inputs.tsv",
        "export.rs",
        "corpus.rs",
        "../../examples/split.trame",
        "../native/lower.rs",
        "../native/lower",
    ] {
        println!("cargo:rerun-if-changed={}", base.join(dependency).display());
    }
    let frozen = audit::frozen();
    let mut scratch = vec![0; 8 * (129 + 2 * frozen.source.len())];
    let mut marks = vec![0; scratch.len() / 8];
    let mut bytes = vec![0; frozen.source.len()];
    let mut ready = vec![0; bytes.len().div_ceil(8)];
    let result = link_modules::<false>(
        &frozen.source,
        &frozen.lengths,
        LinkStorage {
            scratch: &mut scratch,
            scratch_marks: &mut marks,
            output: &mut bytes,
            output_marks: &mut ready,
        },
        2_000_000_000,
    )
    .expect("compiler linker fault");
    assert_eq!(
        result.status, 0,
        "linker status, part {} at {}",
        result.part, result.value
    );
    assert_eq!(result.part as usize, frozen.lengths.len() / 8);
    assert!(result.trace.is_empty());
    assert!(result.value <= bytes.len() as u64);
    bytes.truncate(result.value as usize);
    let (module, contracts) = frozen
        .check(&bytes)
        .expect("verify complete compiler bytes");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut generated = output::Output::create(&out).expect("stage generated compiler");
    // Keep whole input modules, including unused private hash procedures.
    generated.push_str("#[expect(dead_code,reason=\"private library procedures in complete linked modules\")]\nmod sealed { use super::*;\n");
    if cfg!(feature = "borrowed-words") {
        lower::module(&mut generated, "grammar", &module, contracts);
    } else {
        // The original packet includes a digest of the emitted Rust.
        lower::checked_module::<false>(&mut generated, "grammar", &module, contracts);
    }
    generated.push_str("}\n");
    generated.push_str(include_str!("export.rs"));
    generated.finish().expect("finish generated compiler");
    if let Some((source, generated, ticks)) = prior {
        assert!(bytes == source, "unequal linked sources");
        assert!(
            fs::read(out.join("installed.rs")).unwrap() == generated,
            "unequal Rust output"
        );
        assert_eq!(result.ticks, ticks, "unequal linker clocks");
    }
    fs::write(out.join("core.trame"), bytes).expect("retain linked source");
    fs::write(out.join("ticks.rs"), result.ticks.to_string()).expect("retain ticks");
}
