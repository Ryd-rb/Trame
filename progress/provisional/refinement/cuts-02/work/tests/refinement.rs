use trame_checker_data::{Value, value};
use trame_isa_models::{self as model, Edge, NativeStep, Row, Subject};
use trame_refinement::{self as checker, Artifact, Closure};

fn generated() -> Closure {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../rv64i/select-02/work/candidates/split");
    [
        "binary-cuts.trc",
        "bundle.trc",
        "code.bin",
        "cuts.trc",
        "loader.trc",
        "package.trc",
        "producer-replay.trc",
        "selection.trc",
        "source.trame",
        "target-cuts.trc",
    ]
    .into_iter()
    .map(|n| (n.into(), std::fs::read(root.join(n)).unwrap()))
    .collect()
}
fn fixture_subject(index: usize) -> Subject {
    let fixtures: Value = trame_checker_data::from_slice(include_bytes!(
        "../../../../isa-models/rvmodel-02/work/tests/lowering.trc"
    ))
    .unwrap();
    let r = &fixtures["regions"][index];
    let hex = r["image"].as_str().unwrap();
    let image = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect::<Vec<_>>();
    let code = checker_core_source();
    let symbolic = model::rv::decode(&image).unwrap();
    let rows = fixtures["logical"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let k = l["first"].as_u64().unwrap() as u16;
            let native = model::rv::evaluate(&symbolic, &[5, 6, 7], k).unwrap();
            Row {
                lo: k,
                hi: l["last"].as_u64().unwrap() as u16,
                source: trame_checker_data::from_value(l["steps"].clone()).unwrap(),
                symbolic: native.steps.clone(),
                binary: native.steps,
                outputs: [10, 11, 12],
            }
        })
        .collect();
    Subject {
        source: code,
        symbolic,
        package: model::Package {
            profile: "rv64i/1".into(),
            model: model::MODEL.into(),
            asset: "code".into(),
            asset_count: 1,
            base: 0x10000,
            alignment: 4,
            entry: 0,
            end: image.len(),
            loaded: image.clone(),
            image,
            clobbers: vec![5, 6, 7],
            pins: vec![],
        },
        rows,
        max_ticks: 16,
    }
}
fn checker_core_source() -> Vec<u8> {
    let c = trame_checker_core::parse_program(include_bytes!(
        "../../../../../../implementation/wire/vectors/split.trame"
    ))
    .unwrap();
    let mut image = b"UM16\x01\0".to_vec();
    image.extend_from_slice(&(c.instructions().len() as u16).to_le_bytes());
    for i in c.instructions() {
        image.extend_from_slice(&i.fields());
    }
    image
}
#[test]
fn actual_export_exhaustive_and_closure_revalidation() {
    let mut c = generated();
    let checked = checker::selection::check_bundle(&c).unwrap();
    assert_eq!(checked.report.inputs, 65536);
    assert_eq!(
        checked.report.image_sha256,
        "7f7d3d2c60b2f7cfe9c101afdb0c1db4ffa6585935a1a4fddf8337cec656b7d8"
    );
    checked.revalidate(&c).unwrap();
    c.get_mut("code.bin").unwrap()[0] ^= 1;
    assert!(checked.revalidate(&c).unwrap_err().contains("stale"));
    assert!(
        checker::selection::check_bundle(&c)
            .unwrap_err()
            .contains("identity")
    );
}
#[test]
fn legal_public_branch_and_mask_and_a32_wrong_ticks() {
    for i in [0, 1] {
        let s = fixture_subject(i);
        assert_eq!(model::check(&s).unwrap().inputs, 65536);
    }
    let mut s = fixture_subject(1);
    s.rows[1].source.push((7, 4));
    let err = model::check(&s).unwrap_err();
    assert_eq!(err.code, "logical-history");
    assert_eq!(err.input, Some(2049));
}
#[test]
fn a33_equivalent_encoding_violates_pin() {
    let mut s = fixture_subject(0);
    s.package.pins.push(model::Pin {
        offset: 16,
        bytes: s.package.image[16..20].to_vec(),
    });
    model::check(&s).unwrap();
    // OR x11,x10,x0 implements the same copy as ADDI x11,x10,0.
    let alternate = 0x000565b3u32.to_le_bytes();
    s.package.image[16..20].copy_from_slice(&alternate);
    s.package.loaded = s.package.image.clone();
    let err = model::check(&s).unwrap_err();
    assert_eq!(err.code, "pin");
    assert_eq!(err.offset, Some(16));
    assert!(err.detail.contains("required") && err.detail.contains("loaded"));
    s.package.pins.clear();
    model::check(&s).unwrap();
}
#[test]
fn a78_loader_and_clobber_changes_invalidate() {
    let s = fixture_subject(0);
    let r = model::check(&s).unwrap();
    let mut m = s.clone();
    m.package.clobbers.push(13);
    assert_eq!(r.revalidate(&m).unwrap_err().code, "stale-subject");
    m.package.clobbers.push(8);
    assert_eq!(model::check(&m).unwrap_err().code, "clobber");
    let mut m = s;
    m.package.loaded[0] ^= 1;
    assert_eq!(model::check(&m).unwrap_err().code, "loader-image");
}
#[test]
fn a05_physical_overrun_and_a06_ordered_event() {
    let a = model::LogicalObservation {
        outputs: [1, 2, 3],
        ticks: 6,
        events: vec!["A".into(), "B".into()],
        termination: "return".into(),
    };
    let physical = model::PhysicalReport {
        provenance: "synthetic".into(),
        cycles: Some(100),
        energy_nj: Some(20),
        exceeded_estimate: true,
    };
    assert!(
        model::compare_observations(&a, &a, physical.clone())
            .unwrap()
            .exceeded_estimate
    );
    let mut b = a.clone();
    b.events.reverse();
    let e = model::compare_observations(&a, &b, physical).unwrap_err();
    assert_eq!(e.code, "logical-event");
    assert_eq!(e.offset, Some(0));
}
#[test]
fn cut_crosschecks_and_boundaries() {
    let c = generated();
    for name in ["target-cuts.trc", "binary-cuts.trc", "cuts.trc"] {
        let mut m = c.clone();
        let mut v: Value = checker::value(&m[name]).unwrap();
        v[0][1] = value!(2047);
        let raw = trame_checker_data::to_vec(&v).unwrap();
        m.insert(name.into(), raw);
        // Renew byte binding to test semantic checking, not only hashes.
        rebind_bundle(&mut m, name);
        assert!(checker::selection::check_bundle(&m).is_err());
    }
    let mut s = fixture_subject(0);
    s.rows[0].binary[0] = NativeStep {
        offset: 0,
        edge: Edge::End,
    };
    assert_eq!(model::check(&s).unwrap_err().code, "target-path");
}
fn rebind_bundle(c: &mut Closure, name: &str) {
    let mut b: Value = checker::value(&c["bundle.trc"]).unwrap();
    b["subjects"][name] = trame_checker_data::to_value(Artifact::bind(name, &c[name])).unwrap();
    c.insert("bundle.trc".into(), trame_checker_data::to_vec(&b).unwrap());
}
#[test]
fn strict_wire_rejects_duplicate_escaped_missing_unknown_and_positional() {
    assert!(checker::value(br"!1 (a 1 '\u{61}' 2)").is_err());
    assert!(checker::value(b"!1 (n 1.0)").is_err());
    assert!(checker::value(br#"{"stage":"source","artifact":null,"exclusion":null}"#).is_err());
    for raw in [
        b"!1 (stage source artifact ~)".as_slice(),
        b"!1 [source ~ ~]",
        b"!1 (stage source artifact ~ exclusion ~ extra 1)",
    ] {
        assert!(checker::parse::<checker::records::Stage>(raw).is_err());
    }
}

fn put(c: &mut Closure, n: &str, v: Value) -> Artifact {
    let raw = trame_checker_data::to_vec(&v).unwrap();
    let a = Artifact::bind(n, &raw);
    c.insert(n.into(), raw);
    a
}
fn text(c: &mut Closure, n: &str, s: &str) -> Artifact {
    c.insert(n.into(), s.as_bytes().to_vec());
    Artifact::bind(n, s.as_bytes())
}
fn request() -> (Vec<u8>, Closure) {
    let mut c = generated();
    let source = Artifact::bind("source.trame", &c["source.trame"]);
    let target = Artifact::bind("selection.trc", &c["selection.trc"]);
    let package = Artifact::bind("package.trc", &c["package.trc"]);
    let source_rows = checker::selection::source_rows(&c["source.trame"]).unwrap();
    let cuts = value!([
        [
            0,
            2048,
            [[0, 0], [1, 0], [2, 2], [3, 0], [4, 0], [5, 4]],
            [[0, 0], [1, 0], [2, 2], [3, 0], [4, 0], [5, 4]],
            ["r6", "r4", "r3"]
        ],
        [
            2049,
            65535,
            [[0, 0], [1, 0], [2, 1], [6, 0], [7, 4]],
            [[0, 0], [1, 0], [2, 1], [6, 0], [7, 4]],
            ["r5", "r6", "r6"]
        ]
    ]);
    assert_eq!(source_rows.len(), 8);
    let identity = put(&mut c, "identity-cuts", cuts);
    let contract_raw = include_bytes!("../../../../../../implementation/wire/vectors/contract.trc");
    c.insert("contract".into(), contract_raw.to_vec());
    let contract = Artifact::bind("contract", contract_raw);
    let abi = put(
        &mut c,
        "abi",
        value!({"format":"trame.rv64i-abi/1","input":10,"outputs":[10,11,12],"clobbers":[5,6,7,13,14,15,16,17,28,29,30,31]}),
    );
    let environment = text(
        &mut c,
        "environment",
        "trame.rv64i-pure-region-environment/1",
    );
    let observations = text(
        &mut c,
        "observations",
        "trame.um16-full-logical-observations/1",
    );
    let features = text(&mut c, "features", "trame.rv64i-base-register-features/1");
    let limits = put(
        &mut c,
        "limits",
        value!({"format":"trame.rv64i-limits/1","max_ticks":16}),
    );
    let plan = put(
        &mut c,
        "plan",
        value!({"format":"trame.target-plan/1","profile":"rv64i/1","source":source,"abi":abi,"environment":environment,"observations":observations,"features":features,"limits":limits,"pins":[],"faults":null}),
    );
    let model = text(&mut c, "model", model::MODEL);
    let refs = [
        source.clone(),
        source.clone(),
        source.clone(),
        target.clone(),
        package.clone(),
    ];
    let mut rels = vec![];
    for i in 0..4 {
        let cut = if i < 2 {
            identity.clone()
        } else {
            let n = if i == 2 {
                "target-cuts.trc"
            } else {
                "binary-cuts.trc"
            };
            Artifact::bind(n, &c[n])
        };
        let proof = put(
            &mut c,
            &format!("proof-{i}"),
            value!({"format":"trame.rv64i-finite-proof/1","from":refs[i],"to":refs[i+1],"cuts":cut,"method":if i<2{"identity-source/1"}else{"exhaustive-u16/1"}}),
        );
        rels.push(value!({"from":refs[i],"to":refs[i+1],"cuts":cut,"proof":proof}));
    }
    let maps = put(
        &mut c,
        "maps",
        value!({"format":"trame.target-maps/1","relations":rels}),
    );
    let mut stages = vec![];
    for (i, n) in ["source", "preopt", "postopt", "target", "binary"]
        .iter()
        .enumerate()
    {
        stages.push(value!({"stage":n,"artifact":refs[i],"exclusion":null}));
    }
    stages.push(value!({"stage":"circuit","artifact":null,"exclusion":"Pure register CPU region without circuit implementation"}));
    stages.push(value!({"stage":"faults","artifact":null,"exclusion":"Healthy RV64I model without fault inputs"}));
    let opaque = text(&mut c, "opaque", "external protected approval required");
    (trame_checker_data::to_vec(&value!({"format":"trame.target-request/1","run":"test","objective":opaque,"history":opaque,"contract":contract,"review":opaque,"model":model,"tools":opaque,"plan":plan,"package":package,"maps":maps,"stages":stages,"evidence":[]})).unwrap(),c)
}
#[test]
fn complete_request_exhaustive_then_tamper() {
    let (raw, c) = request();
    let checked = checker::check_request(&raw, &c).unwrap();
    assert_eq!(checked.report.inputs, 65536);
    assert_eq!(checked.stages.len(), 7);
    assert!(
        checked.stages[..5]
            .iter()
            .all(|s| s.inputs == 65536 && s.missing.is_empty() && !s.inventory.is_empty())
    );
    checked.revalidate_request(&raw, &c).unwrap();
    let mut v: Value = checker::value(&raw).unwrap();
    v["run"] = value!("other");
    assert!(
        checked
            .revalidate_request(&trame_checker_data::to_vec(&v).unwrap(), &c)
            .is_err()
    );
    v["stages"][4]["artifact"] = v["stages"][3]["artifact"].clone();
    assert!(
        checker::check_request(&trame_checker_data::to_vec(&v).unwrap(), &c)
            .unwrap_err()
            .contains("stage binding")
    );
}

#[test]
fn a10_later_alignment_outcome_remains_unresolved() {
    use trame_inventory::{
        Status,
        component::{Ledger, Model},
    };
    let mut final_code = Ledger::new(Model::AlignmentGuard);
    final_code.execute(0).unwrap();
    let a = final_code.assess();
    assert_eq!(a.stage, "binary");
    assert_eq!(a.status, Some(Status::Unresolved));
    assert_eq!(a.missing_outcomes, vec![(0, false)]);
    final_code.prove_class(&[false]).unwrap();
    assert_eq!(final_code.assess().status, Some(Status::Unresolved));
    final_code.execute(1).unwrap();
    final_code.require_closed().unwrap();
}

#[test]
fn request_pin_contract_range_overlap_and_wrong_byte() {
    let (mut raw, mut c) = request();
    let mut r: Value = checker::value(&raw).unwrap();
    let mut plan: Value = checker::value(&c["plan"]).unwrap();
    let pc = put(
        &mut c,
        "pin-contract",
        value!({"format":"trame.rv64i-byte-pin-contract/1","package":r["package"],"source":plan["source"],"abi":plan["abi"],"asset":"code","offset":0,"length":4}),
    );
    let bytes = c["code.bin"][..4].to_vec();
    c.insert("pin-bytes".into(), bytes.clone());
    let pin = Artifact::bind("pin-bytes", &bytes);
    plan["pins"] = value!([{"asset":"code","offset":0,"bytes":pin,"contract":pc}]);
    r["plan"] = trame_checker_data::to_value(put(&mut c, "plan", plan.clone())).unwrap();
    raw = trame_checker_data::to_vec(&r).unwrap();
    checker::check_request(&raw, &c).unwrap();
    let duplicate = plan["pins"][0].clone();
    plan["pins"].as_array_mut().unwrap().push(duplicate);
    r["plan"] = trame_checker_data::to_value(put(&mut c, "plan", plan)).unwrap();
    let e = checker::check_request(&trame_checker_data::to_vec(&r).unwrap(), &c).unwrap_err();
    assert!(e.contains("pin-overlap"));
    let mut plan: Value = checker::value(&c["plan"]).unwrap();
    plan["pins"].as_array_mut().unwrap().pop();
    c.get_mut("pin-bytes").unwrap()[0] ^= 1;
    plan["pins"][0]["bytes"] =
        trame_checker_data::to_value(Artifact::bind("pin-bytes", &c["pin-bytes"])).unwrap();
    r["plan"] = trame_checker_data::to_value(put(&mut c, "plan", plan)).unwrap();
    let e = checker::check_request(&trame_checker_data::to_vec(&r).unwrap(), &c).unwrap_err();
    assert!(e.contains("pin input") && e.contains("offset Some(0)"));
}

#[test]
fn signed_word_patterns_and_instruction_bounds() {
    let c = generated();
    let selected = checker::value(&c["selection.trc"]).unwrap();
    // The retained selection contains the required -2048 and -1 patterns.
    assert_eq!(
        selected["instructions"][5]["Addi"][2],
        value!(4294965248u64)
    );
    assert_eq!(
        selected["instructions"][9]["Addi"][2],
        value!(4294967295u64)
    );
    for bad in [value!("4294967295"), value!(4294967296u64), value!(2048)] {
        let mut m = c.clone();
        let mut v = selected.clone();
        v["instructions"][5]["Addi"][2] = bad;
        m.insert(
            "selection.trc".into(),
            trame_checker_data::to_vec(&v).unwrap(),
        );
        rebind_bundle(&mut m, "selection.trc");
        assert!(checker::selection::check_bundle(&m).is_err());
    }
    let mut m = c.clone();
    let mut v = selected.clone();
    v["instructions"][35]["Bne"][2] = value!(6);
    m.insert(
        "selection.trc".into(),
        trame_checker_data::to_vec(&v).unwrap(),
    );
    rebind_bundle(&mut m, "selection.trc");
    assert!(checker::selection::check_bundle(&m).is_err());
    let text = std::str::from_utf8(&c["selection.trc"]).unwrap();
    m.insert(
        "selection.trc".into(),
        text.replacen("4294965248", "-2048", 1).into_bytes(),
    );
    rebind_bundle(&mut m, "selection.trc");
    assert!(checker::selection::check_bundle(&m).is_err());
}

#[test]
fn compact_transport_boundaries_and_resource_status() {
    for raw in [
        b"!1 (x 18446744073709551616)".as_slice(),
        b"!1 (x -1)",
        b"!1 01",
        b"!1 () ()",
        b"!1 (x 1e0)",
        b"!1 (x '\\u{d800}')",
        b"!1 (x '\\u{110000}')",
        b"\xef\xbb\xbf!1 ()",
        b"!1 '\xff'",
        b"!u1\nret 0 0 0\n",
    ] {
        assert!(checker::value(raw).is_err(), "accepted {raw:?}");
    }
    assert!(checker::value(b"!1 18446744073709551615").is_ok());
    let deep = format!("!1 {}0{}", "[".repeat(129), "]".repeat(129));
    assert!(
        checker::value(deep.as_bytes())
            .unwrap_err()
            .starts_with("unresolved:")
    );
    assert!(
        checker::value(&vec![b' '; 4 * 1024 * 1024 + 1])
            .unwrap_err()
            .starts_with("unresolved:")
    );
}

#[test]
fn exact_bundle_subjects_loader_and_source_guards() {
    let c = generated();
    let mut m = c.clone();
    m.insert("extra.trc".into(), b"!1 ()".to_vec());
    assert!(
        checker::selection::check_bundle(&m)
            .unwrap_err()
            .contains("ten-file")
    );
    let mut m = c.clone();
    let mut b = checker::value(&m["bundle.trc"]).unwrap();
    b["subjects"]
        .as_object_mut()
        .unwrap()
        .remove("producer-replay.trc");
    b["subjects"]["bundle.trc"] =
        trame_checker_data::to_value(Artifact::bind("bundle.trc", &m["bundle.trc"])).unwrap();
    m.insert("bundle.trc".into(), trame_checker_data::to_vec(&b).unwrap());
    assert!(checker::selection::check_bundle(&m).is_err());
    let mut m = c.clone();
    let mut loader = checker::value(&m["loader.trc"]).unwrap();
    loader["effects"] = value!(["wrapper"]);
    m.insert(
        "loader.trc".into(),
        trame_checker_data::to_vec(&loader).unwrap(),
    );
    rebind_bundle(&mut m, "loader.trc");
    let mut package = checker::value(&m["package.trc"]).unwrap();
    package["loader"] =
        trame_checker_data::to_value(Artifact::bind("loader.trc", &m["loader.trc"])).unwrap();
    m.insert(
        "package.trc".into(),
        trame_checker_data::to_vec(&package).unwrap(),
    );
    rebind_bundle(&mut m, "package.trc");
    assert!(
        checker::selection::check_bundle(&m)
            .unwrap_err()
            .contains("loader")
    );
    let mut m = c;
    m.insert(
        "source.trame".into(),
        b"!1 (format um.program/1 profile UM16 code [[ret 0 0 0]])".to_vec(),
    );
    rebind_bundle(&mut m, "source.trame");
    assert!(checker::selection::check_bundle(&m).is_err());
}

#[test]
fn public_isa_vectors_both_independent_decoders() {
    let vectors: Value = trame_checker_data::from_slice(include_bytes!(
        "../../../../../../implementation/wire/vectors/isa.trc"
    ))
    .unwrap();
    let (mut valid, mut invalid) = (0, 0);
    for v in vectors["vectors"].as_array().unwrap() {
        let hex = v["hex"].as_str().unwrap();
        let bytes = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>();
        if v.get("invalid").is_some() {
            assert!(model::source::Program::decode(&bytes).is_err());
            assert!(trame_checker_core::decode(&bytes).is_err());
            invalid += 1;
        } else {
            let k = v["k"].as_u64().unwrap() as u16;
            let expected: [u16; 3] = trame_checker_data::from_value(v["expected"].clone()).unwrap();
            let a = model::source::Program::decode(&bytes).unwrap().run(k);
            let b = trame_checker_core::trace(&trame_checker_core::decode(&bytes).unwrap(), k);
            assert_eq!(a.outputs, expected);
            assert_eq!(b.result, expected);
            assert_eq!(a.steps.len() as u64, v["ticks"].as_u64().unwrap());
            assert_eq!(u64::from(b.ticks()), v["ticks"].as_u64().unwrap());
            valid += 1;
        }
    }
    assert_eq!((valid, invalid), (16, 33));
}

#[test]
fn cli_compact_success_and_rejection_records() {
    let exe = env!("CARGO_BIN_EXE_trame-refinement");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../rv64i/select-02/work/candidates/split");
    let output = std::process::Command::new(exe)
        .arg("--bundle")
        .arg(dir)
        .output()
        .unwrap();
    assert!(output.status.success());
    let result = checker::value(&output.stdout).unwrap();
    assert_eq!(result["status"], value!("checked"));
    assert_eq!(result["inputs"], value!(65536));
    let output = std::process::Command::new(exe)
        .arg("--invalid")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(4));
    assert_eq!(
        checker::value(&output.stderr).unwrap()["status"],
        value!("reject")
    );
}

// Rebind all adjacent links explicitly, so changing a test subject reaches
// the designated semantic check instead of failing a stale digest first.
fn pair_request(
    sources: [&str; 3],
    alter: impl FnOnce(&mut [Value; 4], &mut Closure),
) -> (Vec<u8>, Closure) {
    use trame_checker_data::to_value;
    let (raw, mut c) = request();
    let mut r = checker::value(&raw).unwrap();
    let mut maps = checker::value(&c["maps"]).unwrap();
    for (i, src) in sources.into_iter().enumerate() {
        let a = text(&mut c, &format!("stage-{i}"), src);
        r["stages"][i]["artifact"] = to_value(a).unwrap();
    }
    let mut plan = checker::value(&c["plan"]).unwrap();
    plan["source"] = r["stages"][0]["artifact"].clone();
    r["plan"] = to_value(put(&mut c, "plan", plan)).unwrap();
    let mut proofs = std::array::from_fn(|i| {
        let mut p = checker::value(&c[&format!("proof-{i}")]).unwrap();
        p["from"] = r["stages"][i]["artifact"].clone();
        p["to"] = r["stages"][i + 1]["artifact"].clone();
        if i < 2 {
            p["method"] = value!("full-state-u16/1");
            p["format"] = value!("trame.rv64i-finite-proof/2");
        }
        p
    });
    alter(&mut proofs, &mut c);
    for (i, p) in proofs.into_iter().enumerate() {
        let mut rel = maps["relations"][i].clone();
        for field in ["from", "to", "cuts"] {
            rel[field] = p[field].clone();
        }
        rel["proof"] = to_value(put(&mut c, &format!("proof-{i}"), p)).unwrap();
        maps["relations"][i] = rel;
    }
    r["maps"] = to_value(put(&mut c, "maps", maps)).unwrap();
    (trame_checker_data::to_vec(&r).unwrap(), c)
}
const SPLIT: &str = include_str!("../../../../rv64i/select-02/work/candidates/split/source.trame");
fn refused((raw, c): (Vec<u8>, Closure), needle: &str) {
    let message = checker::check_request(&raw, &c).unwrap_err();
    assert!(message.contains(needle), "expected {needle}, got {message}");
}

#[test]
fn two_adjacent_rewrites_preserve_every_state_and_bind_the_selected_source() {
    let left = SPLIT.replace("mov 4 0", "or 4 0 0");
    let middle = SPLIT.replace("mov 4 0", "xor 4 0 6");
    let (raw, mut c) = pair_request([&left, &middle, SPLIT], |_, _| {});
    let checked = checker::check_request(&raw, &c).unwrap();
    for (step, stage) in checked.stages[..3].iter().enumerate() {
        assert_eq!(stage.inputs, 65536);
        assert!(stage.missing.is_empty());
        assert_eq!(
            stage.artifact.as_ref().unwrap().name,
            format!("stage-{step}")
        );
        assert_eq!(stage.witnesses, checked.stages[0].witnesses);
    }
    let original = checked.request_binding().unwrap();
    assert_eq!(original, Artifact::bind("request", &raw));
    checked.revalidate_request(&raw, &c).unwrap();
    c.get_mut("stage-1").unwrap().push(b'\n');
    assert!(checked.revalidate_request(&raw, &c).is_err());
    // If selection were checked against the plan source, this reversed
    // case would pass even though its actual postopt program differs.
    refused(
        pair_request([SPLIT, &middle, &left], |_, _| {}),
        "selection source binding",
    );
}

#[test]
fn identity_proof_and_native_methods_cannot_be_repurposed() {
    let left = SPLIT.replace("mov 4 0", "or 4 0 0");
    refused(
        pair_request([&left, SPLIT, SPLIT], |proofs, _| {
            proofs[0]["format"] = value!("trame.rv64i-finite-proof/1");
            proofs[0]["method"] = value!("identity-source/1");
        }),
        "unresolved: nonidentity",
    );
    refused(
        pair_request([SPLIT, &left, SPLIT], |proofs, _| {
            proofs[0]["format"] = value!("trame.rv64i-finite-proof/1");
        }),
        "unresolved: unsupported portable",
    );
    refused(
        pair_request([SPLIT, &left, SPLIT], |proofs, _| {
            proofs[2]["format"] = value!("trame.rv64i-finite-proof/2");
            proofs[2]["method"] = value!("full-state-u16/1");
        }),
        "unresolved: unsupported native",
    );
}

#[test]
fn same_triples_cannot_hide_a_state_or_output_location_change() {
    let reg = SPLIT.replace("ule 2", "ule 7").replace("br0 2", "br0 7");
    refused(
        pair_request([SPLIT, &reg, SPLIT], |_, _| {}),
        "source-state input Some(0) offset Some(1): tick 2 r2 expected 1, found 0",
    );
    let labels = SPLIT.replace("ret 5 6 6", "ret 5 7 6");
    refused(
        pair_request([SPLIT, SPLIT, &labels], |_, _| {}),
        "source-control input Some(2049) offset Some(7)",
    );
    let dead = format!("{}\nret 0 0 0", SPLIT.trim_end());
    refused(
        pair_request([SPLIT, &dead, SPLIT], |_, _| {}),
        "coverage.site",
    );
}

#[test]
fn both_sides_of_each_cut_and_all_contracts_are_checked() {
    for index in 0..2 {
        let middle = SPLIT.replace("mov 4 0", "or 4 0 0");
        refused(
            pair_request([SPLIT, &middle, SPLIT], |proofs, c| {
                let mut rows = checker::value(&c["identity-cuts"]).unwrap();
                rows[1][index + 2][2][1] = value!(2);
                proofs[index]["cuts"] =
                    trame_checker_data::to_value(put(c, "bad-cut", rows)).unwrap();
            }),
            "source cut history at 2049",
        );
    }
    let wrong = SPLIT.replace("ule 2", "ult 2");
    refused(
        pair_request([SPLIT, &wrong, SPLIT], |_, _| {}),
        "replay.result",
    );
}

#[test]
fn budget_limits_are_unresolved_even_inside_a_bound_cut() {
    let (raw, c) = pair_request([SPLIT; 3], |proofs, c| {
        let deep = format!("!1 {}0{}", "[".repeat(129), "]".repeat(129));
        proofs[0]["cuts"] = trame_checker_data::to_value(text(c, "too-deep", &deep)).unwrap();
    });
    let why = checker::check_request(&raw, &c).unwrap_err();
    assert!(why.starts_with("unresolved: source to preopt:"), "{why}");
}
