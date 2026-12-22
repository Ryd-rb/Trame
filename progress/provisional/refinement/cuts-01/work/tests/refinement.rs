use serde_json::{Value, json};
use trame_isa_models::{self as model, Edge, NativeStep, Row, Subject};
use trame_refinement::{self as checker, Artifact, Closure};

fn generated() -> Closure {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/generated");
    std::fs::read_dir(root)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (
                e.file_name().to_str().unwrap().into(),
                std::fs::read(e.path()).unwrap(),
            )
        })
        .collect()
}
fn fixture_subject(index: usize) -> Subject {
    let fixtures: Value = serde_json::from_slice(include_bytes!(
        "../../../../../../design/fixtures/lowering.json"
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
                source: serde_json::from_value(l["steps"].clone()).unwrap(),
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
        "../../../../../../design/examples/split/split.trame"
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
    for name in ["target-cuts.json", "binary-cuts.json", "cuts.json"] {
        let mut m = c.clone();
        let mut v: Value = checker::value(&m[name]).unwrap();
        v[0][1] = json!(2047);
        let raw = serde_json::to_vec(&v).unwrap();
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
    let mut b: Value = checker::value(&c["bundle.json"]).unwrap();
    b["subjects"][name] = serde_json::to_value(Artifact::bind(name, &c[name])).unwrap();
    c.insert("bundle.json".into(), serde_json::to_vec(&b).unwrap());
}
#[test]
fn strict_wire_rejects_duplicate_escaped_missing_unknown_and_positional() {
    assert!(checker::value(br#"{"a":1,"\u0061":2}"#).is_err());
    assert!(checker::value(br#"{"n":1.0}"#).is_err());
    for raw in [
        br#"{"stage":"source","artifact":null}"#.as_slice(),
        br#"["source",null,null]"#,
        br#"{"stage":"source","artifact":null,"exclusion":null,"extra":1}"#,
    ] {
        assert!(checker::parse::<checker::records::Stage>(raw).is_err());
    }
}

fn put(c: &mut Closure, n: &str, v: Value) -> Artifact {
    let raw = serde_json::to_vec(&v).unwrap();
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
    let target = Artifact::bind("selection.json", &c["selection.json"]);
    let package = Artifact::bind("package.json", &c["package.json"]);
    let source_v = checker::value(&c["source.trame"]).unwrap();
    let cuts = json!([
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
    assert_eq!(source_v["code"].as_array().unwrap().len(), 8);
    let identity = put(&mut c, "identity-cuts", cuts);
    let contract_raw = include_bytes!("../../../../../../design/examples/split/contract.json");
    c.insert("contract".into(), contract_raw.to_vec());
    let contract = Artifact::bind("contract", contract_raw);
    let abi = put(
        &mut c,
        "abi",
        json!({"format":"trame.rv64i-abi/1","input":10,"outputs":[10,11,12],"clobbers":[5,6,7,13,14,15,16,17,28,29,30,31]}),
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
        json!({"format":"trame.rv64i-limits/1","max_ticks":16}),
    );
    let plan = put(
        &mut c,
        "plan",
        json!({"format":"trame.target-plan/1","profile":"rv64i/1","source":source,"abi":abi,"environment":environment,"observations":observations,"features":features,"limits":limits,"pins":[],"faults":null}),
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
                "target-cuts.json"
            } else {
                "binary-cuts.json"
            };
            Artifact::bind(n, &c[n])
        };
        let proof = put(
            &mut c,
            &format!("proof-{i}"),
            json!({"format":"trame.rv64i-finite-proof/1","from":refs[i],"to":refs[i+1],"cuts":cut,"method":if i<2{"identity-source/1"}else{"exhaustive-u16/1"}}),
        );
        rels.push(json!({"from":refs[i],"to":refs[i+1],"cuts":cut,"proof":proof}));
    }
    let maps = put(
        &mut c,
        "maps",
        json!({"format":"trame.target-maps/1","relations":rels}),
    );
    let mut stages = vec![];
    for (i, n) in ["source", "preopt", "postopt", "target", "binary"]
        .iter()
        .enumerate()
    {
        stages.push(json!({"stage":n,"artifact":refs[i],"exclusion":null}));
    }
    stages.push(json!({"stage":"circuit","artifact":null,"exclusion":"Pure register CPU region without circuit implementation"}));
    stages.push(json!({"stage":"faults","artifact":null,"exclusion":"Healthy RV64I model without fault inputs"}));
    let opaque = text(&mut c, "opaque", "external protected approval required");
    (serde_json::to_vec(&json!({"format":"trame.target-request/1","run":"test","objective":opaque,"history":opaque,"contract":contract,"review":opaque,"model":model,"tools":opaque,"plan":plan,"package":package,"maps":maps,"stages":stages,"evidence":[]})).unwrap(),c)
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
    v["run"] = json!("other");
    assert!(
        checked
            .revalidate_request(&serde_json::to_vec(&v).unwrap(), &c)
            .is_err()
    );
    v["stages"][4]["artifact"] = v["stages"][3]["artifact"].clone();
    assert!(
        checker::check_request(&serde_json::to_vec(&v).unwrap(), &c)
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
        json!({"format":"trame.rv64i-byte-pin-contract/1","package":r["package"],"source":plan["source"],"abi":plan["abi"],"asset":"code","offset":0,"length":4}),
    );
    let bytes = c["code.bin"][..4].to_vec();
    c.insert("pin-bytes".into(), bytes.clone());
    let pin = Artifact::bind("pin-bytes", &bytes);
    plan["pins"] = json!([{"asset":"code","offset":0,"bytes":pin,"contract":pc}]);
    r["plan"] = serde_json::to_value(put(&mut c, "plan", plan.clone())).unwrap();
    raw = serde_json::to_vec(&r).unwrap();
    checker::check_request(&raw, &c).unwrap();
    let duplicate = plan["pins"][0].clone();
    plan["pins"].as_array_mut().unwrap().push(duplicate);
    r["plan"] = serde_json::to_value(put(&mut c, "plan", plan)).unwrap();
    let e = checker::check_request(&serde_json::to_vec(&r).unwrap(), &c).unwrap_err();
    assert!(e.contains("pin-overlap"));
    let mut plan: Value = checker::value(&c["plan"]).unwrap();
    plan["pins"].as_array_mut().unwrap().pop();
    c.get_mut("pin-bytes").unwrap()[0] ^= 1;
    plan["pins"][0]["bytes"] =
        serde_json::to_value(Artifact::bind("pin-bytes", &c["pin-bytes"])).unwrap();
    r["plan"] = serde_json::to_value(put(&mut c, "plan", plan)).unwrap();
    let e = checker::check_request(&serde_json::to_vec(&r).unwrap(), &c).unwrap_err();
    assert!(e.contains("pin input") && e.contains("offset Some(0)"));
}
