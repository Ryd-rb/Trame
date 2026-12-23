#![forbid(unsafe_code)]
//! Compile the flat wrapper and compare its output with the UM-S machine.
//! No target-specific dependency or graphics SDK is needed.
use std::{collections::BTreeMap, env, fmt::Write, fs, path::Path, process::Command};
use trame_systems_ir_provisional::machine::*;

const SOURCE: &str = "!k2 (name lanes entry scan const () decls :
  fn twist i x ::
    return xor << x 5 >>> x 27
  fn scan i a:m lo hi ::
    let s 0
    for i lo hi ::
      set s ++ s a.i
      put a i twist xor s i
      set s ++ s a.i
      put a i s
    return s
)";

#[test]
fn versioning_requires_a_proven_range_and_total_body() {
    // Includes a potentially aliased second parameter, modified bound,
    // a shifted address, multiple control paths and a checked overflow.
    let rejected = [
        SOURCE.replace("++ s a.i", "add s a.i"),
        SOURCE.replace("++ s a.i", "<< s a.i"),
        SOURCE.replace("a.i", "get a ++ i 1"),
        SOURCE.replace("a:m", "a:m b:m").replace("put a", "put b"),
        SOURCE.replace("put a i s", "if eq i lo ::\n        put a i s"),
        SOURCE
            .replace("for i lo hi ::", "let i lo\n    while lt i hi ::")
            .replace(
                "put a i s",
                "put a i s\n      set hi -- hi 1\n      set i add i 1",
            ),
    ];
    for src in rejected {
        let (_, native) = trame_kernel::compile(src.as_bytes()).unwrap();
        assert!(!native.contains("for cell in"), "{src}");
    }
}

#[test]
fn emitted_loops_match_the_machine() {
    let mut driver = String::new();
    let nested = SOURCE.replace(
        "    for i lo hi ::\n      set s ++ s a.i\n      put a i twist xor s i\n      set s ++ s a.i\n      put a i s",
        "    for pass 0 2 ::\n      for i lo hi ::\n        set s ++ s a.i\n        put a i twist xor s pass\n      set s ++ s pass",
    );
    assert_ne!(nested, SOURCE);
    // Two independently total fragments, each below 64 ticks. Their combined
    // cost exceeds 64 even before including the accesses and backedge.
    let heavy = SOURCE.replace(
        "set s ++ s a.i",
        &format!("set s ++ s {}a.i", "twist ".repeat(9)),
    );
    for (name, source, cuts) in [
        ("scan", SOURCE, 120),
        ("nested", &nested, 180),
        ("heavy", &heavy, 480),
    ] {
        writeln!(driver, "mod {name} {{").unwrap();
        append_replay(&mut driver, source, cuts);
        driver.push_str("}\n");
    }
    let (_, affine) =
        trame_kernel::compile(include_bytes!("../examples/stream/recurrence.trame")).unwrap();
    assert_eq!(affine.matches("let span=i64::from").count(), 3);
    assert_eq!(affine.matches("fn affine_power(").count(), 2);
    driver.push_str(&affine);
    driver.push_str(include_str!("fixtures/recurrence.in.rs"));
    run_wrapper(&driver);
}

fn append_replay(driver: &mut String, source: &str, cuts: u64) {
    let (expanded, native) = trame_kernel::compile(source.as_bytes()).unwrap();
    driver.push_str(&native);
    assert!(
        native.contains("for cell in") && native.contains("r.slot("),
        "{source}"
    );
    let input = [i32::MIN, 7, -1, i32::MAX].map(i32::to_le_bytes);
    let word = |x: i32| Data::integer("i32", x).unwrap();
    let ptr = Data::Ptr(Pointer {
        allocation: 1,
        offset: 0,
    });
    let grant = Range {
        allocation: 1,
        start: 0,
        end: 16,
    };
    let effects = Effects {
        reads: vec![grant.clone()],
        writes: vec![grant],
    };
    driver.push_str("use super::Fault;\nuse Fault::*;\npub fn check() {\n");
    writeln!(driver, "let input: [[u8;4];4] = {input:?};").unwrap();
    driver.push_str("let cases: &[(i32,i32,u64,Result<(i32,),Fault>,u64,[u8;16])] = &[\n");
    // Include empty, reversed and interior ranges, a short loan after several
    // writes, negative indices and the two distinct out-of-bounds faults.
    for (lo, hi) in [
        (0, 4),
        (1, 3),
        (3, 4),
        (0, 0),
        (3, 1),
        (-1, 2),
        (0, 5),
        (4, 5),
        (5, 6),
        (i32::MIN, i32::MAX),
        (1, i32::MAX),
    ] {
        let last = if (lo, hi) == (0, 4) { cuts } else { 120 };
        for fuel in (0..=last).chain([u64::MAX]) {
            let allocation = Allocation::owned(input.as_flattened().to_vec(), true, 4, 0).unwrap();
            let mut m = Machine::new(
                expanded.module.clone(),
                &expanded.contracts,
                vec![ptr.clone(), word(lo), word(hi)],
                BTreeMap::from([(1, allocation)]),
                effects.clone(),
            )
            .unwrap();
            let result = match m.run_isolated(fuel) {
                Ok(()) => {
                    let Data::Int(_, x) = &m.result(0).unwrap()[0] else {
                        panic!()
                    };
                    format!("Ok(({x},))")
                }
                Err(e) => match e.0.as_str() {
                    "unresolved.step-budget" => "Err(Limit)".into(),
                    "memory.position" => "Err(Position)".into(),
                    "memory.bounds" => "Err(Access)".into(),
                    other => panic!("unexpected UM-S error {other}"),
                },
            };
            let bytes = m.allocation(1).unwrap().bytes();
            writeln!(
                driver,
                "({lo},{hi},{fuel},{result},{},{bytes:?}),",
                fuel - m.tick()
            )
            .unwrap();
        }
    }
    driver.push_str(r#"];
    for (lo,hi,fuel,expected,left,bytes) in cases {
        let mut a = input;
        let mut remaining = *fuel;
        let got = flat::v_scan(&mut remaining, &mut a, *lo, *hi);
        assert_eq!((&got,remaining,a.as_flattened()), (expected,*left,&bytes[..]), "{lo} {hi} {fuel}");
    }
}"#);
}

fn run_wrapper(driver: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("range-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let src = dir.join("replay.rs");
    let exe = dir.join(format!("replay{}", env::consts::EXE_SUFFIX));
    fs::write(&src, driver).unwrap();
    let mut compiler = Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()));
    compiler.args(["--edition=2024", "-C", "overflow-checks=yes"]);
    if !cfg!(debug_assertions) {
        compiler.arg("-O");
    }
    assert!(
        compiler
            .arg(&src)
            .arg("-o")
            .arg(&exe)
            .status()
            .unwrap()
            .success()
    );
    assert!(Command::new(&exe).status().unwrap().success());
    fs::remove_file(exe).unwrap();
    fs::remove_file(src).unwrap();
    // MSVC may emit linker symbols even without requesting debug info.
    let symbols = dir.join("replay.pdb");
    if cfg!(target_env = "msvc") && symbols.try_exists().unwrap() {
        fs::remove_file(symbols).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}
