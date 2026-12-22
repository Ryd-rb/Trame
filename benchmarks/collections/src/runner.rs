use crate::measure::{self, Case, measure, validate};
use sha2::{Digest, Sha256};
use std::io::Write;
use trame_wire::compact::{to_vec, value};

pub fn run(cases: fn() -> Vec<Case>) {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--probe"] {
        crate::probe::report(&cases());
        return;
    }
    if let [option, path] = args.as_slice()
        && option == "--replay"
        && !cfg!(debug_assertions)
    {
        let bytes = std::fs::read(path).unwrap();
        let data = trame_wire::compact::from_slice::<trame_wire::compact::Value>(&bytes).unwrap();
        let mut canonical = to_vec(&data).unwrap();
        canonical.push(b'\n');
        assert_eq!(bytes, canonical);
        let executable = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let digest = format!("{:x}", Sha256::digest(executable));
        measure::verify_record(&cases(), &data, &digest);
        println!("!1 (format trame.collection-replay/1 status pass)");
        return;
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
            "use --check, --probe, or in release mode --replay FILE, --sample NEW.trc or no arguments"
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
