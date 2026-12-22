use crate::measure::{self, Case, measure, validate};
use sha2::{Digest, Sha256};
use std::io::Write;
use trame_wire::compact::{to_vec, value};

fn digest(path: impl AsRef<std::path::Path>) -> String {
    let mut file = std::fs::File::open(path).unwrap();
    let mut hash = Sha256::new();
    std::io::copy(&mut file, &mut hash).unwrap();
    format!("{:x}", hash.finalize())
}

// Replay always binds this executable. A separately named comparison reads
// the earlier executable as data only, then recomputes every earlier round
// count with the current runner. No timing is inferred from this check.
fn replay(cases: &[Case], path: &str, original: Option<(&str, &str)>) {
    let bytes = std::fs::read(path).unwrap();
    let data = trame_wire::compact::from_slice::<trame_wire::compact::Value>(&bytes).unwrap();
    let mut canonical = to_vec(&data).unwrap();
    canonical.push(b'\n');
    assert!(bytes == canonical, "noncanonical timing record");
    let current = digest(std::env::current_exe().unwrap());
    if let Some((original, compiler)) = original {
        assert!(
            compiler.starts_with("rustc ")
                && compiler.len() <= 128
                && compiler.bytes().all(|b| b == b' ' || b.is_ascii_graphic()),
            "compiler identity"
        );
        let source = digest(original);
        measure::verify_schedule(cases, &data, &source, compiler);
        let receipt = value!({"format":"trame.collection-schedule/1","originalSha256":source,"currentSha256":current,
            "originalRustc":compiler,"currentRustc":env!("BENCH_RUSTC"),
            "samplesSha256":format!("{:x}",Sha256::digest(&bytes)),"rows":data["rows"].as_array().unwrap().len(),"status":"pass"});
        println!("{}", trame_wire::compact::to_string(&receipt).unwrap());
    } else {
        measure::verify_record(cases, &data, &current);
        println!("!1 (format trame.collection-replay/1 status pass)");
    }
}

pub fn run(cases: fn() -> Vec<Case>) {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--probe"] {
        crate::probe::report(&cases());
        return;
    }
    if !cfg!(debug_assertions) {
        match args.as_slice() {
            [flag, path] if flag == "--replay" => return replay(&cases(), path, None),
            [flag, original, path] if flag == "--schedule-check" => {
                return replay(&cases(), path, Some((original, env!("BENCH_RUSTC"))));
            }
            [flag, original, path, version, compiler]
                if flag == "--schedule-check" && version == "--from-rustc" =>
            {
                return replay(&cases(), path, Some((original, compiler)));
            }
            _ => {}
        }
    }
    if args == ["--check"] {
        for c in cases() {
            for n in c.sizes {
                validate(&c, n)
            }
        }
        println!("!1 (format trame.collection-check/1 status pass)");
        return;
    }
    let output = match args.as_slice() {
        [] if !cfg!(debug_assertions) => None,
        [option, path]
            if !cfg!(debug_assertions) && option == "--sample" && path.ends_with(".trc") =>
        {
            Some(path)
        }
        _ => panic!(
            "use --check, --probe, or in release mode --replay FILE, --schedule-check ORIGINAL_EXE FILE [--from-rustc VERSION], --sample NEW.trc or no arguments"
        ),
    };
    let bytes = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    let digest = format!("{:x}", Sha256::digest(&bytes));
    drop(bytes);
    let mut rows = vec![];
    for case in cases() {
        for n in case.sizes {
            rows.push(measure(&case, n));
        }
    }
    let report = value!({"format":"trame.collection-timing/1","backend":"checked-native-bootstrap",
        "executableSha256":digest,"target":env!("BENCH_TARGET"),"rustc":env!("BENCH_RUSTC"),
        "optimization":env!("BENCH_OPT"),"pairs":measure::PAIRS,"clock":"std.time.Instant",
        "order":"alternate-starting-trame","columns":["trameNs","rustNs"],"rows":rows});
    let raw = to_vec(&report).unwrap();
    if let Some(path) = output {
        let mut file = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(path)
            .unwrap();
        file.write_all(&raw).unwrap();
        file.write_all(
            b"
",
        )
        .unwrap();
        file.sync_all().unwrap();
        return;
    }
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(&raw).unwrap();
    stdout.write_all(b"\n").unwrap();
}
