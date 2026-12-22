use trame_checker_core::{parse_contract, parse_program};
use trame_wasm_check::{
    BindingMap, BoundInput, Target, check_bound, generate_bound_witnesses, parse_binding_map,
    parse_target,
};
use trame_wasm_check::{
    Cut, Map, Op, Witnesses, check, decode, execute, generate_witnesses, guard_profile, parse_map,
};

#[test]
fn compact_transport_is_closed_and_resources_remain_unresolved() {
    use trame_wasm_check::Status;
    for raw in [
        b"{}".as_slice(),
        b"!2 ()",
        b"!1 (format trame.w1-cuts/1 cuts [] extra 0)",
        br"!1 (format trame.w1-cuts/1 cuts [] '\u{63}uts' [])",
        b"!1 (format trame.w1-cuts/1 cuts []) ()",
        b"!1 (format trame.w1-cuts/1 cuts [(source_pc 0 wasm_pc 18446744073709551616)])",
    ] {
        assert_eq!(parse_map(raw).unwrap_err().status, Status::Reject);
    }
    let depth = format!("!1 {}0{}", "[".repeat(129), "]".repeat(129));
    for err in [
        parse_map(depth.as_bytes()).unwrap_err(),
        parse_binding_map(depth.as_bytes()).err().unwrap(),
        parse_target(depth.as_bytes()).err().unwrap(),
        parse_map(&vec![b' '; 4 * 1024 * 1024 + 1]).unwrap_err(),
    ] {
        assert_eq!(err.status, Status::Unresolved);
        assert!(err.code.starts_with("transport."));
    }
}

#[test]
fn compact_constants_use_unsigned_i32_bits_and_forbid_coercion() {
    let raw = b"!1 (format trame.w1-target/1 profile web-um16/1 parameter i32-u16 locals 16 results 4 ops [(Const 4294967295) (Const 0) (Const 0) (Const 1) Return End])";
    let t = parse_target(raw).unwrap();
    assert_eq!(execute(t.module(), 0).unwrap().result, [u32::MAX, 0, 0, 1]);
    for replacement in ["-1", "4294967296", "'4294967295'", "[4294967295]"] {
        let changed = String::from_utf8(raw.to_vec())
            .unwrap()
            .replace("4294967295", replacement);
        assert!(parse_target(changed.as_bytes()).is_err());
    }
}

#[test]
fn immutable_current_numeric_vectors_independent_five_stage_crosscheck() {
    let c = parse_contract(include_bytes!("../fixtures/current/contract.trc")).unwrap();
    let s = parse_program(include_bytes!("../fixtures/current/source.trame")).unwrap();
    let pre = parse_program(include_bytes!("../fixtures/current/preopt.trame")).unwrap();
    let post = parse_program(include_bytes!("../fixtures/current/postopt.trame")).unwrap();
    let target = parse_target(include_bytes!("../fixtures/current/target.trc")).unwrap();
    let binary = decode(include_bytes!("../fixtures/current/binary.wasm")).unwrap();
    let map = parse_binding_map(include_bytes!("../fixtures/current/lowering-map.trc")).unwrap();
    let report = generate_bound_witnesses(
        BoundInput {
            stages: [&s, &pre, &post],
            contract: &c,
            target: &target,
            binary: &binary,
            map: &map,
        },
        |_, _| Ok(()),
    )
    .unwrap();
    assert!(
        report
            .stages
            .iter()
            .all(|s| s.inputs == 65536 && s.paths == 2)
    );
    assert_eq!(execute(&binary, 2048).unwrap().result, [0, 2048, 0, 6]);
    assert_eq!(execute(&binary, 2049).unwrap().result, [1, 0, 0, 5]);
    let output = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../../.trame-build/decode-02/current-numeric-replay.trc");
    std::fs::write(output, trame_checker_data::to_vec(&report).unwrap()).unwrap();
}

fn shared() -> (
    trame_checker_core::CheckedCode,
    trame_checker_core::Contract,
    Target,
    trame_wasm_check::Module,
    BindingMap,
) {
    let f: trame_checker_data::Value =
        trame_checker_data::from_slice(include_bytes!("../fixtures/split.trc")).unwrap();
    let raw: Vec<u8> = trame_checker_data::from_value(f["binary"].clone()).unwrap();
    (
        parse_program(f["source"].as_str().unwrap().as_bytes()).unwrap(),
        parse_contract(CONTRACT).unwrap(),
        parse_target(f["target"].as_str().unwrap().as_bytes()).unwrap(),
        decode(&raw).unwrap(),
        parse_binding_map(f["map"].as_str().unwrap().as_bytes()).unwrap(),
    )
}
#[test]
fn actual_five_stage_bound_fixture_exhaustive_and_missing_binary_witness() {
    let (s, c, target, binary, map) = shared();
    let input = || BoundInput {
        stages: [&s; 3],
        contract: &c,
        target: &target,
        binary: &binary,
        map: &map,
    };
    let mut streams: [Vec<u8>; 5] = std::array::from_fn(|_| Vec::new());
    let r = generate_bound_witnesses(input(), |i, b| {
        streams[i].extend(b);
        Ok(())
    })
    .unwrap();
    assert_eq!(
        r.stages
            .iter()
            .map(|s| s.stage.as_str())
            .collect::<Vec<_>>(),
        ["source", "preopt", "postopt", "target", "binary"]
    );
    assert!(r.stages.iter().all(|s| s.inputs == 65536 && s.paths == 2));
    assert_ne!(r.stages[3].stream_sha256, r.stages[4].stream_sha256);
    for report in &r.stages[3..] {
        assert_eq!(
            report
                .outcomes
                .iter()
                .map(|(_, o, n, k)| (*o, *n, *k))
                .collect::<Vec<_>>(),
            [(1, 63487, 2049), (2, 2049, 0)]
        );
    }
    check_bound(
        input(),
        Witnesses {
            streams: streams.each_ref().map(|b| Some(b.as_slice())),
        },
    )
    .unwrap();
    let mut witnesses = streams.each_ref().map(|b| Some(b.as_slice()));
    witnesses[4] = None;
    assert_eq!(
        check_bound(input(), Witnesses { streams: witnesses })
            .unwrap_err()
            .code,
        "witness.missing"
    );
    let mut witnesses = streams.each_ref().map(|b| Some(b.as_slice()));
    witnesses[4] = Some(&streams[3]);
    assert_eq!(
        check_bound(input(), Witnesses { streams: witnesses })
            .unwrap_err()
            .code,
        "witness.record"
    );
}
#[test]
fn exact_target_and_all_cut_fields_are_bound_before_replay() {
    let (s, c, target, binary, map) = shared();
    for kind in 0..9 {
        let mut m = map.clone();
        match kind {
            0 => m.cuts[0].binary_end += 1,
            1 => m.cuts[0].target_end += 1,
            2 => m.cuts[2].successors.swap(0, 1),
            3 => m.cuts[0].tick_delta = 2,
            4 => {
                m.administrative_ops.pop();
            }
            5 => m.register_locals[0] = 1,
            6 => m.cuts[1].target_start = m.cuts[0].target_start,
            7 => m.cuts.pop().map(|_| ()).unwrap(),
            _ => m.binary.sha256 = "0".repeat(64),
        }
        assert!(
            generate_bound_witnesses(
                BoundInput {
                    stages: [&s; 3],
                    contract: &c,
                    target: &target,
                    binary: &binary,
                    map: &m
                },
                |_, _| Ok(())
            )
            .is_err(),
            "mutation {kind}"
        );
    }
    let f: trame_checker_data::Value =
        trame_checker_data::from_slice(include_bytes!("../fixtures/split.trc")).unwrap();
    let mut t: trame_checker_data::Value =
        trame_checker_data::from_slice(f["target"].as_str().unwrap().as_bytes()).unwrap();
    // Both operators return the same final triple; independent exact operation binding still rejects.
    t["ops"][9] = trame_checker_data::value!("Or");
    let changed = parse_target(&trame_checker_data::to_vec(&t).unwrap()).unwrap();
    assert_eq!(
        execute(changed.module(), 2048).unwrap().result,
        execute(&binary, 2048).unwrap().result
    );
    assert_eq!(
        generate_bound_witnesses(
            BoundInput {
                stages: [&s; 3],
                contract: &c,
                target: &changed,
                binary: &binary,
                map: &map
            },
            |_, _| Ok(())
        )
        .unwrap_err()
        .code,
        "binding.identity"
    );
    let mut m = map.clone();
    m.target.bytes = changed.module().bytes().len() as u32;
    m.target.sha256 = {
        use sha2::{Digest, Sha256};
        format!("{:x}", Sha256::digest(changed.module().bytes()))
    };
    assert_eq!(
        generate_bound_witnesses(
            BoundInput {
                stages: [&s; 3],
                contract: &c,
                target: &changed,
                binary: &binary,
                map: &m
            },
            |_, _| Ok(())
        )
        .unwrap_err()
        .code,
        "binding.operations"
    );
}
#[test]
fn shared_negative_byte_vectors_and_target_metadata_are_rejected() {
    let f: trame_checker_data::Value =
        trame_checker_data::from_slice(include_bytes!("../fixtures/negatives.trc")).unwrap();
    for v in f["fixtures"].as_array().unwrap() {
        if let Some(raw) = v.get("binary") {
            let bytes: Vec<u8> = trame_checker_data::from_value(raw.clone()).unwrap();
            if !matches!(
                v["name"].as_str().unwrap(),
                "tick-only-2048" | "impossible-arm"
            ) {
                assert!(decode(&bytes).is_err(), "{}", v["name"]);
            }
        }
    }
    for raw in [br"!1 (format trame.w1-target/1 profile web-um16/1 parameter i32-u16 locals 16 results 4 ops [(Get 17) End])".as_slice(),br"!1 [trame.w1-target/1 web-um16/1 i32-u16 16 4 []]",br"!1 (format trame.w1-target/1 format trame.w1-target/1 profile web-um16/1 parameter i32-u16 locals 16 results 4 ops [])"] {assert!(parse_target(raw).is_err());}
}

#[test]
fn equivalent_source_rewrite_requires_an_explicit_refinement() {
    let (source, c, target, binary, mut map) = shared();
    let f: trame_checker_data::Value =
        trame_checker_data::from_slice(include_bytes!("../fixtures/split.trc")).unwrap();
    let raw = f["source"]
        .as_str()
        .unwrap()
        .replace("mov 4 0", "addw 4 0 6")
        .into_bytes();
    let changed = parse_program(&raw).unwrap();
    map.preopt.bytes = raw.len() as u32;
    map.preopt.sha256 = {
        use sha2::{Digest, Sha256};
        format!("{:x}", Sha256::digest(&raw))
    };
    assert_eq!(
        generate_bound_witnesses(
            BoundInput {
                stages: [&source, &changed, &source],
                contract: &c,
                target: &target,
                binary: &binary,
                map: &map
            },
            |_, _| Ok(())
        )
        .unwrap_err()
        .code,
        "binding.source-refinement"
    );
}

#[test]
fn contract_counterexample_retains_first_input() {
    let (source, _, target, binary, map) = shared();
    let mut c: trame_checker_data::Value = trame_checker_data::from_slice(CONTRACT).unwrap();
    c["outputs"][1] = trame_checker_data::value!(0);
    let c = parse_contract(&trame_checker_data::to_vec(&c).unwrap()).unwrap();
    let e = generate_bound_witnesses(
        BoundInput {
            stages: [&source; 3],
            contract: &c,
            target: &target,
            binary: &binary,
            map: &map,
        },
        |_, _| Ok(()),
    )
    .unwrap_err();
    assert_eq!(e.code, "replay.result");
    assert_eq!(e.input, Some(1));
}
const SOURCE: &[u8] = include_bytes!("../fixtures/source.trame");
const CONTRACT: &[u8] = include_bytes!("../fixtures/contract.trc");
fn unsigned(mut x: usize) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let b = (x & 127) as u8;
        x >>= 7;
        out.push(if x == 0 { b } else { b | 128 });
        if x == 0 {
            return out;
        }
    }
}
fn section(out: &mut Vec<u8>, id: u8, body: &[u8]) {
    out.push(id);
    out.extend(unsigned(body.len()));
    out.extend(body);
}
fn module(body: &[u8]) -> (Vec<u8>, usize) {
    let mut out = b"\0asm\x01\0\0\0".to_vec();
    section(&mut out, 1, &[1, 0x60, 1, 0x7f, 4, 0x7f, 0x7f, 0x7f, 0x7f]);
    section(&mut out, 3, &[1, 0]);
    section(&mut out, 7, &[1, 3, b'r', b'u', b'n', 0, 0]);
    let mut code = vec![1];
    code.extend(unsigned(body.len() + 3));
    let base = out.len() + 1 + unsigned(code.len() + body.len() + 3).len() + code.len() + 3;
    code.extend([1, 16, 0x7f]);
    code.extend(body);
    section(&mut out, 10, &code);
    (out, base)
}
fn tick(out: &mut Vec<u8>) {
    out.extend([0x20, 16, 0x41, 1, 0x6a, 0x21, 16]);
}
// Test-only manually assembled public split. No production lowering is linked.
fn split(extra_dead_branch: bool, forged_ticks: bool) -> (Vec<u8>, Map) {
    let mut b = Vec::new();
    for _ in 0..7 {
        b.extend([2, 0x40]);
    }
    if extra_dead_branch {
        b.extend([0x41, 0, 0x0d, 0]);
    }
    let mut cuts = Vec::new();
    let instructions: [&[u8]; 8] = [
        &[0x41, 0x80, 0x10, 0x21, 1],
        &[0x20, 0, 0x20, 1, 0x4d, 0x21, 2],
        &[0x20, 2, 0x45, 0x0d, 3],
        &[0x20, 1, 0x20, 0, 0x6b, 0x41, 0xff, 0xff, 3, 0x71, 0x21, 3],
        &[0x20, 0, 0x21, 4],
        &[0x20, 6, 0x20, 4, 0x20, 3, 0x20, 16, 0x0f],
        &[0x41, 1, 0x21, 5],
        &[0x20, 5, 0x20, 6, 0x20, 6, 0x20, 16, 0x0f],
    ];
    for (pc, ops) in instructions.iter().enumerate() {
        if pc > 0 {
            b.push(0x0b);
        }
        cuts.push(Cut {
            source_pc: pc,
            wasm_pc: b.len(),
        });
        tick(&mut b);
        if forged_ticks && pc == 5 {
            // only k=2048 changes fourth result; registers remain correct
            b.extend([0x20, 0, 0x41, 0x80, 0x10, 0x46, 0x20, 16, 0x6a, 0x21, 16]);
        }
        b.extend(*ops);
    }
    b.push(0x0b);
    let (out, base) = module(&b);
    for c in &mut cuts {
        c.wasm_pc += base;
    }
    (
        out,
        Map {
            format: "trame.w1-cuts/1".into(),
            cuts,
        },
    )
}
#[test]
fn a55_exhaustive_split_all_stages_and_separate_witnesses() {
    let (raw, map) = split(false, false);
    let m = decode(&raw).unwrap();
    let s = parse_program(SOURCE).unwrap();
    let c = parse_contract(CONTRACT).unwrap();
    assert_eq!(execute(&m, 2048).unwrap().result, [0, 2048, 0, 6]);
    assert_eq!(execute(&m, 2049).unwrap().result, [1, 0, 0, 5]);
    let mut streams: [Vec<u8>; 5] = std::array::from_fn(|_| Vec::new());
    let report = generate_witnesses([&s; 4], &c, &m, &map, |i, r| {
        streams[i].extend(r);
        Ok(())
    })
    .unwrap();
    assert_eq!(report.stages.len(), 5);
    for r in &report.stages {
        assert_eq!(r.inputs, 65536);
        assert_eq!(r.paths, 2);
    }
    let checked = check(
        [&s; 4],
        &c,
        &m,
        &map,
        Witnesses {
            streams: streams.each_ref().map(|s| Some(s.as_slice())),
        },
    )
    .unwrap();
    assert_eq!(
        checked.stages[4].stream_sha256,
        report.stages[4].stream_sha256
    );
    let mut missing = streams.each_ref().map(|s| Some(s.as_slice()));
    missing[4] = None;
    assert_eq!(
        check([&s; 4], &c, &m, &map, Witnesses { streams: missing })
            .unwrap_err()
            .code,
        "witness.missing"
    );
    let mut changed = streams.clone();
    changed[4][0] ^= 1;
    assert!(
        check(
            [&s; 4],
            &c,
            &m,
            &map,
            Witnesses {
                streams: changed.each_ref().map(|s| Some(s.as_slice()))
            }
        )
        .unwrap_err()
        .code
        .starts_with("witness.")
    );
    let mut replaced = streams.each_ref().map(|s| Some(s.as_slice()));
    replaced[4] = Some(&streams[0]);
    assert!(check([&s; 4], &c, &m, &map, Witnesses { streams: replaced }).is_err());
}
#[test]
fn a58_tick_only_mutation_reports_boundary_input() {
    let (raw, map) = split(false, true);
    let m = decode(&raw).unwrap();
    let s = parse_program(SOURCE).unwrap();
    let c = parse_contract(CONTRACT).unwrap();
    let e = generate_witnesses([&s; 4], &c, &m, &map, |_, _| Ok(())).unwrap_err();
    assert_eq!(e.code, "refinement.ticks");
    assert_eq!(e.input, Some(2048));
}
#[test]
fn a58_impossible_binary_arm_rejected() {
    let (raw, map) = split(true, false);
    let m = decode(&raw).unwrap();
    let s = parse_program(SOURCE).unwrap();
    let c = parse_contract(CONTRACT).unwrap();
    assert_eq!(
        generate_witnesses([&s; 4], &c, &m, &map, |_, _| Ok(()))
            .unwrap_err()
            .code,
        "binary.dead-outcome"
    );
}
#[test]
fn a57_forbidden_valid_sections_and_cross_profile() {
    let (raw, _) = split(false, false);
    for (id, payload) in [
        (0, vec![1, b'x']),
        (2, vec![0]),
        (4, vec![0]),
        (5, vec![1, 0, 1]),
        (6, vec![0]),
        (8, vec![0]),
        (9, vec![0]),
        (11, vec![0]),
        (12, vec![0]),
    ] {
        let mut bad = raw.clone();
        section(&mut bad, id, &payload);
        assert!(decode(&bad).is_err(), "section {id}");
    }
    assert!(trame_checker_core::decode(&raw).is_err());
    assert!(guard_profile("um.check-request/1", "UM16").is_err());
    assert!(guard_profile("trame.web-request/1", "web-app/1").is_err());
    assert!(guard_profile("trame.web-request/1", "web-um16/1").is_ok());
    let mut extra = raw;
    let export = extra
        .windows(9)
        .position(|w| w == [7, 7, 1, 3, b'r', b'u', b'n', 0, 0])
        .unwrap();
    extra[export + 2] = 2;
    assert!(decode(&extra).is_err());
}

fn parts(raw: &[u8]) -> Vec<(u8, Vec<u8>)> {
    let mut at = 8;
    let mut result = Vec::new();
    while at < raw.len() {
        let id = raw[at];
        at += 1;
        let mut n = 0;
        let mut shift = 0;
        loop {
            let b = raw[at];
            at += 1;
            n |= ((b & 127) as usize) << shift;
            shift += 7;
            if b & 128 == 0 {
                break;
            }
        }
        result.push((id, raw[at..at + n].to_vec()));
        at += n;
    }
    result
}
fn join(parts: &[(u8, Vec<u8>)]) -> Vec<u8> {
    let mut raw = b"\0asm\x01\0\0\0".to_vec();
    for (id, data) in parts {
        section(&mut raw, *id, data);
    }
    raw
}
#[test]
fn a57_structurally_valid_import_memory_export_and_start_modules() {
    let (raw, _) = split(false, false);
    let clean = parts(&raw);
    let mut import = clean.clone();
    import.insert(1, (2, vec![1, 1, b'x', 1, b'f', 0, 0]));
    import[3].1[6] = 1;
    // Imported function has run's type, defined run shifts to function index 1.
    let import = join(&import);
    assert_eq!(decode(&import).unwrap_err().code, "wasm.section");
    let mut memory = clean.clone();
    memory.insert(2, (5, vec![1, 1, 1, 1]));
    let memory = join(&memory);
    assert!(decode(&memory).is_err());
    let mut export = clean.clone();
    export[2].1 = vec![
        2, 3, b'r', b'u', b'n', 0, 0, 5, b'e', b'x', b't', b'r', b'a', 0, 0,
    ];
    let export = join(&export);
    assert!(decode(&export).is_err());
    let mut start = clean;
    start[0].1[0] = 2;
    start[0].1.extend([0x60, 0, 0]);
    start[1].1 = vec![2, 0, 1];
    start[3].1[0] = 2;
    start[3].1.extend([2, 0, 0x0b]);
    start.insert(3, (8, vec![1]));
    let start = join(&start);
    assert!(decode(&start).is_err());
    // Retain these bounded, generated nonvisual controls for lead engine validation.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../../.trame-build/decode-02/feature-controls");
    std::fs::create_dir_all(&root).unwrap();
    for (name, bytes) in [
        ("clean", raw),
        ("import", import),
        ("memory", memory),
        ("export", export),
        ("start", start),
    ] {
        std::fs::write(root.join(format!("{name}.wasm")), bytes).unwrap();
    }
}

#[test]
fn all_admitted_scalar_operators_have_unsigned_and_wrapping_semantics() {
    for (a, b, op, expected) in [
        (-1i32, 1i32, 0x49, 0u32),
        (-1, 1, 0x4d, 0),
        (-1, -1, 0x46, 1),
        (-1, 2, 0x6a, 1),
        (0, 1, 0x6b, u32::MAX),
        (-1, 2, 0x6c, u32::MAX - 1),
        (0x1234, 0xff, 0x71, 0x34),
        (0x1200, 0x34, 0x72, 0x1234),
        (0x1234, 0xff, 0x73, 0x12cb),
        (65535, 15, 0x74, 2147450880),
        (-1, 15, 0x76, 131071),
    ] {
        fn signed(mut x: i32) -> Vec<u8> {
            let mut out = vec![0x41];
            loop {
                let b = (x & 127) as u8;
                x >>= 7;
                let done = (x == 0 && b & 64 == 0) || (x == -1 && b & 64 != 0);
                out.push(if done { b } else { b | 128 });
                if done {
                    return out;
                }
            }
        }
        let mut body = signed(a);
        body.extend(signed(b));
        body.extend([op, 0x41, 0, 0x41, 0, 0x41, 1, 0x0f, 0x0b]);
        assert_eq!(
            execute(&decode(&module(&body).0).unwrap(), 0)
                .unwrap()
                .result,
            [expected, 0, 0, 1]
        );
    }
}

#[test]
fn forward_branch_discards_values_to_label_height() {
    let body = [
        2, 0x40, 0x41, 7, 0x0c, 0, 0x0b, 0x41, 1, 0x41, 2, 0x41, 3, 0x41, 4, 0x0f, 0x0b,
    ];
    let m = decode(&module(&body).0).unwrap();
    let e = execute(&m, 0).unwrap();
    assert_eq!(e.result, [1, 2, 3, 4]);
    assert!(e.control.iter().any(|c| c.outcome == 1));
}

#[test]
fn actual_cli_rejects_bad_u16_and_generates_then_replays_witnesses() {
    let id = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../../../../.trame-build/decode-02/process-{id}"
    ));
    std::fs::create_dir(&root).unwrap();
    let (raw, map) = split(false, false);
    for (name, data) in [
        ("source", SOURCE.to_vec()),
        ("contract", CONTRACT.to_vec()),
        ("module", raw),
        ("cuts", trame_checker_data::to_vec(&map).unwrap()),
    ] {
        std::fs::write(root.join(name), data).unwrap();
    }
    let exe = env!("CARGO_BIN_EXE_trame-wasm-check");
    let launch = |args: &[&str]| {
        std::process::Command::new(exe)
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap()
    };
    for bad in ["-1", "65536", "01", " 1", "1.0", "1e0", "1x", ""] {
        let r = launch(&["run", "module", bad]);
        assert_eq!(r.status.code(), Some(4));
        let v: trame_checker_data::Value = trame_checker_data::from_slice(&r.stdout).unwrap();
        assert_eq!(v["value"], trame_checker_data::Value::Null);
    }
    let r = launch(&["run", "module", "2048"]);
    assert!(r.status.success());
    let v: trame_checker_data::Value = trame_checker_data::from_slice(&r.stdout).unwrap();
    assert_eq!(
        v["value"]["result"],
        trame_checker_data::value!([0, 2048, 0, 6])
    );
    let f: trame_checker_data::Value =
        trame_checker_data::from_slice(include_bytes!("../fixtures/split.trc")).unwrap();
    for (name, data) in [
        (
            "bound-source",
            f["source"].as_str().unwrap().as_bytes().to_vec(),
        ),
        (
            "bound-target",
            f["target"].as_str().unwrap().as_bytes().to_vec(),
        ),
        ("bound-map", f["map"].as_str().unwrap().as_bytes().to_vec()),
        (
            "bound-module",
            trame_checker_data::from_value::<Vec<u8>>(f["binary"].clone()).unwrap(),
        ),
    ] {
        std::fs::write(root.join(name), data).unwrap();
    }
    let args = [
        "bound-witnesses",
        "contract",
        "bound-source",
        "bound-source",
        "bound-source",
        "bound-target",
        "bound-module",
        "bound-map",
        "bound-out",
    ];
    let r = launch(&args);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stdout));
    assert_eq!(launch(&args).status.code(), Some(6));
    let args = [
        "bound-replay",
        "contract",
        "bound-source",
        "bound-source",
        "bound-source",
        "bound-target",
        "bound-module",
        "bound-map",
        "bound-out/source-stream",
        "bound-out/preopt-stream",
        "bound-out/postopt-stream",
        "bound-out/target-stream",
        "bound-out/binary-stream",
    ];
    let r = launch(&args);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stdout));
    std::fs::write(root.join("bound-out/binary-stream"), b"forged").unwrap();
    assert_eq!(launch(&args).status.code(), Some(4));
}
#[test]
fn invalid_opcodes_even_after_return_and_malformed_leb() {
    for op in [
        0x00, 0x03, 0x04, 0x10, 0x11, 0x22, 0x23, 0x28, 0x40, 0x43, 0xfc, 0xfd, 0xfe,
    ] {
        let (raw, _) = module(&[0x41, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x0f, op, 0x0b]);
        assert!(decode(&raw).is_err(), "op {op}");
    }
    let (raw, _) = module(&[0x41, 0x80, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x0f, 0x0b]);
    assert!(decode(&raw).is_err());
    let (raw, _) = module(&[
        0x41, 0x80, 0x80, 0x80, 0x80, 0x08, 0x41, 0, 0x41, 0, 0x41, 0, 0x0f, 0x0b,
    ]);
    assert!(decode(&raw).is_err());
    let (raw, _) = module(&[0x20, 17, 0x0b]);
    assert!(decode(&raw).is_err());
    let (raw, _) = module(&[0x41, 0, 0x41, 16, 0x74, 0x0b]);
    assert!(decode(&raw).is_err());
}
#[test]
fn malformed_cuts_are_closed_and_bound_to_instruction_offsets() {
    assert!(parse_map(br"!1 [trame.w1-cuts/1 []]").is_err());
    assert!(parse_map(br"!1 (format trame.w1-cuts/1 cuts [] cuts [])").is_err());
    assert!(parse_map(br"!1 (format trame.w1-cuts/1 cuts [[0 12]])").is_err());
    let (raw, mut map) = split(false, false);
    let m = decode(&raw).unwrap();
    let s = parse_program(SOURCE).unwrap();
    let c = parse_contract(CONTRACT).unwrap();
    map.cuts[0].wasm_pc += 1;
    assert_eq!(
        generate_witnesses([&s; 4], &c, &m, &map, |_, _| Ok(()))
            .unwrap_err()
            .code,
        "map.offset"
    );
}
#[test]
fn arithmetic_signed_constants_and_stack_validation() {
    // (-1 + 2, 0, 0, 1) exercises wrapping i32 arithmetic independent of UM16.
    let (raw, _) = module(&[
        0x41, 0x7f, 0x41, 2, 0x6a, 0x41, 0, 0x41, 0, 0x41, 1, 0x0f, 0x0b,
    ]);
    let m = decode(&raw).unwrap();
    assert_eq!(execute(&m, 0).unwrap().result, [1, 0, 0, 1]);
    assert!(m.instructions().iter().any(|i| i.op == Op::Add));
    for body in [
        &[0x6a, 0x0b][..],
        &[0x41, 0, 0x0b],
        &[0x0c, 0, 0x0b],
        &[2, 0x40, 0x41, 0, 0x0b, 0x0b],
    ] {
        assert!(decode(&module(body).0).is_err());
    }
}
