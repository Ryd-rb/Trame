use super::*;
const SOURCE: &[u8] = include_bytes!("../../../design/examples/split/split.trame");
const CONTRACT: &[u8] = include_bytes!("../../../design/examples/split/contract.json");
const INDEPENDENT: &[u8] = include_bytes!("../../../design/examples/exchange/independent.json");
fn binary() -> Vec<u8> {
    let hex = "554d3136010008000101000805020001100206000403010002040000120604030105010012050606";
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}
pub(crate) fn inputs() -> (Bindings, [Vec<u8>; 7]) {
    let raw = [
        CONTRACT.to_vec(),
        INDEPENDENT.to_vec(),
        SOURCE.to_vec(),
        SOURCE.to_vec(),
        SOURCE.to_vec(),
        SOURCE.to_vec(),
        binary(),
    ];
    let stages = STAGES
        .iter()
        .enumerate()
        .map(|(i, s)| Disposition {
            name: (*s).into(),
            artifact: Some(Artifact::of(s, &raw[i + 2]).unwrap()),
            exclusion: None,
        })
        .chain([
            Disposition {
                name: "circuit".into(),
                artifact: None,
                exclusion: Some(CIRCUIT.into()),
            },
            Disposition {
                name: "faults".into(),
                artifact: None,
                exclusion: Some(FAULTS.into()),
            },
        ])
        .collect();
    let b = Bindings {
        format: "trame.inventory-inputs/1".into(),
        run: "public-regression".into(),
        model: "UM16/1".into(),
        contract: Artifact::of("contract", &raw[0]).unwrap(),
        independent: Artifact::of("independent", &raw[1]).unwrap(),
        stages,
    };
    (b, raw)
}
fn generated(subject: &Subject) -> Vec<u8> {
    let mut stream = Vec::new();
    for k in 0..=u16::MAX {
        stream.extend(core::trace(subject.code(), k).record(k))
    }
    stream
}
#[test]
fn five_exact_split_ledgers() {
    let (b, raw) = inputs();
    let v = verify(&b, &raw).unwrap();
    let expected: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../../design/examples/split/replay.json"))
            .unwrap();
    let actual = serde_json::to_value(v.stages()).unwrap();
    assert_eq!(actual, expected["stages"]);
    for stage in STAGES {
        let i = STAGES.iter().position(|s| *s == stage).unwrap();
        let ev = &v.evidence()[i];
        assert_eq!(ev.bitmap_bytes, 8192);
        assert!(ev.sites.iter().all(|n| *n > 0));
        assert_eq!(ev.terminals.iter().map(|t| t.count).sum::<u32>(), 65536);
        assert_eq!(
            ev.executed_paths.iter().map(|p| p.count).sum::<u32>(),
            65536
        );
        assert_eq!(v.stream(stage).unwrap().len(), 1249282);
        let (result, _) = validate_stream(
            v.subjects()[i].clone(),
            &core::parse_contract(CONTRACT).unwrap(),
            v.stream(stage).unwrap(),
        )
        .unwrap();
        assert_eq!(&result, &v.stages()[i]);
    }
}
#[test]
fn a31_duplicate_and_missing_reported_together() {
    let (b, raw) = inputs();
    let c = core::parse_contract(CONTRACT).unwrap();
    let s = Subject::read("source", b.stages[0].artifact.as_ref().unwrap(), &raw[2]).unwrap();
    let mut stream = generated(&s);
    let repeated = stream[2047 * 21..2048 * 21].to_vec();
    stream[2048 * 21..2049 * 21].copy_from_slice(&repeated);
    let e = validate_stream(s, &c, &stream).unwrap_err();
    assert_eq!(e.code, "completion.domain");
    assert_eq!(e.duplicates.as_ref(), [2047]);
    assert_eq!(e.missing.as_ref(), [2048]);
    assert_eq!(e.stage.as_deref(), Some("source"));
}
#[test]
fn a30_same_destination_and_all_sites_do_not_hide_missing_label() {
    let mut source: serde_json::Value = serde_json::from_slice(SOURCE).unwrap();
    source["code"][4] = serde_json::json!(["br0", 6, 5]);
    source["code"][5] = serde_json::json!(["ret", 6, 0, 3]);
    let bytes = serde_json::to_vec(&source).unwrap();
    let s = Subject::read("source", &Artifact::of("source", &bytes).unwrap(), &bytes).unwrap();
    let c = core::parse_contract(CONTRACT).unwrap();
    let mut ledger = StageLedger::new("source", s.clone(), &c).unwrap();
    for k in 0..=u16::MAX {
        let t = core::trace(s.code(), k);
        ledger.record(k, &t).unwrap()
    }
    assert!(ledger.sites.iter().all(|n| *n > 0));
    assert_eq!(
        ledger
            .edges
            .iter()
            .filter(|e| e.pc == 4 && e.to == 5)
            .count(),
        2
    );
    let e = ledger.finish(&generated(&s)).unwrap_err();
    assert_eq!(e.code, "coverage.outcome");
    assert!(e.detail.contains("nonzero at PC 4"));
}
#[test]
fn bindings_identity_exclusions_and_bytes_are_enforced() {
    let (b, raw) = inputs();
    let mut tampered = raw.clone();
    tampered[6][9] = 2;
    assert_eq!(
        verify(&b, &tampered).err().unwrap().code,
        "binding.mismatch"
    );
    let mut swapped = b.clone();
    swapped.stages.swap(0, 1);
    assert_eq!(verify(&swapped, &raw).err().unwrap().code, "binding.order");
    for index in [5, 6] {
        let mut bad = b.clone();
        bad.stages[index].exclusion = Some("not applicable".into());
        assert_eq!(verify(&bad, &raw).err().unwrap().code, "binding.exclusion")
    }
    let mut bad = b.clone();
    bad.stages[0].artifact = bad.stages[1].artifact.clone();
    assert!(verify(&bad, &raw).is_err());
    let mut differing = raw.clone();
    let mut p: serde_json::Value = serde_json::from_slice(SOURCE).unwrap();
    p["code"][4] = serde_json::json!(["mov", 4, 4]);
    differing[4] = serde_json::to_vec(&p).unwrap();
    let mut changed = b.clone();
    changed.stages[2].artifact = Some(Artifact::of("postopt", &differing[4]).unwrap());
    assert_eq!(
        verify(&changed, &differing).err().unwrap().code,
        "stage.identity"
    );
}
#[test]
fn stage_grants_are_not_interchangeable() {
    let (b, raw) = inputs();
    let s = Subject::read("source", b.stages[0].artifact.as_ref().unwrap(), &raw[2]).unwrap();
    let c = core::parse_contract(CONTRACT).unwrap();
    assert!(StageLedger::new("preopt", s.clone(), &c).is_err());
    let mut ledger = StageLedger::new("source", s.clone(), &c).unwrap();
    let mut forged = core::trace(s.code(), 2048);
    forged.steps[2].outcome = Outcome::Zero;
    assert_eq!(
        ledger.record(2048, &forged).unwrap_err().code,
        "trace.mismatch"
    );
    assert!(!ledger.completion.contains(2048));
    // Ignoring a rejected submission cannot repair or certify that ledger.
    assert_eq!(
        ledger
            .record(2048, &core::trace(s.code(), 2048))
            .unwrap_err()
            .code,
        "trace.mismatch"
    );
    assert_eq!(ledger.finish(&[]).unwrap_err().code, "trace.mismatch");
    let mut ledger = StageLedger::new("source", s.clone(), &c).unwrap();
    let good = core::trace(s.code(), 2047);
    ledger.record(2047, &good).unwrap();
    assert_eq!(
        ledger.record(2047, &good).unwrap_err().code,
        "completion.duplicate"
    );
    assert_eq!(ledger.completion.count, 1);
}
#[test]
fn stream_truncation_order_tags_and_observations() {
    let (b, raw) = inputs();
    let s = Subject::read("binary", b.stages[4].artifact.as_ref().unwrap(), &raw[6]).unwrap();
    let c = core::parse_contract(CONTRACT).unwrap();
    let stream = generated(&s);
    let mut bad = stream.clone();
    bad[10] = 4;
    assert_eq!(
        validate_stream(s.clone(), &c, &bad).unwrap_err().code,
        "trace.mismatch"
    );
    let mut bad = stream.clone();
    bad[2] = 1;
    assert_eq!(
        validate_stream(s.clone(), &c, &bad).unwrap_err().code,
        "trace.mismatch"
    );
    assert_eq!(
        validate_stream(s.clone(), &c, &stream[..stream.len() - 1])
            .unwrap_err()
            .code,
        "stream.truncated"
    );
    let mut reordered = stream.clone();
    reordered[..21].copy_from_slice(&stream[21..42]);
    reordered[21..42].copy_from_slice(&stream[..21]);
    assert_eq!(
        validate_stream(s, &c, &reordered).unwrap_err().code,
        "stream.record"
    );
}
#[test]
fn a07_a08_separate_branch_path_and_proof_counts() {
    use component::{Ledger, Model};
    let mut l = Ledger::new(Model::TwoDecisions);
    l.execute(0).unwrap();
    l.execute(3).unwrap();
    let a = l.assess();
    assert_eq!(
        (a.outcomes_executed, a.outcomes_required, a.paths_executed),
        (4, 4, 2)
    );
    assert_eq!(a.missing_paths, [vec![false, true], vec![true, false]]);
    assert_eq!(a.status, Some(Status::Unresolved));
    l.prove_class(&[false, true]).unwrap();
    l.prove_class(&[true, false]).unwrap();
    let a = l.require_closed().unwrap();
    assert_eq!((a.paths_executed, a.paths_proved), (2, 2));
}
#[test]
fn a09_a10_proof_never_credits_concrete_hits_in_any_stage() {
    use component::{Ledger, Model};
    for model in [Model::BooleanDecision, Model::AlignmentGuard] {
        let mut l = Ledger::new(model);
        l.execute(if model == Model::BooleanDecision {
            1
        } else {
            0
        })
        .unwrap();
        l.prove_class(&[false]).unwrap();
        l.prove_class(&[true]).unwrap();
        let a = l.assess();
        assert_eq!(a.paths_executed, 1);
        assert_eq!(a.paths_proved, 1);
        assert!(a.missing_paths.is_empty());
        assert_eq!(a.missing_outcomes, [(0, false)]);
        assert_eq!(a.status, Some(Status::Unresolved));
        if model == Model::AlignmentGuard {
            assert_eq!(a.stage, "binary");
            assert_eq!(
                l.require_closed().unwrap_err().stage.as_deref(),
                Some("binary")
            );
        }
    }
}
#[test]
fn a11_widened_u8_impossible_true_requires_removal() {
    use component::{Ledger, Model};
    let mut l = Ledger::new(Model::WidenedU8);
    for k in 0..=255 {
        l.execute(k).unwrap()
    }
    let a = l.assess();
    assert_eq!(a.impossible_outcomes, [(0, true)]);
    assert_eq!(a.status, Some(Status::Reject));
    assert_eq!(l.require_closed().unwrap_err().code, "component.impossible");
    assert!(l.prove_class(&[true]).is_err());
}
#[test]
fn metadata_and_framing_are_closed_and_bounded() {
    let (b, raw) = inputs();
    let mut frame = Vec::new();
    transport::write_frame(&mut frame, &b, &raw).unwrap();
    let (decoded, again) = transport::read_frame(&mut frame.as_slice()).unwrap();
    assert_eq!(again, raw);
    assert_eq!(decoded.run, b.run);
    for n in [0, 7, 9, frame.len() - 1] {
        assert!(transport::read_frame(&mut &frame[..n]).is_err())
    }
    frame.push(0);
    assert_eq!(
        transport::read_frame(&mut frame.as_slice())
            .unwrap_err()
            .code,
        "transport.trailing"
    );
    let valid = serde_json::to_string(&b).unwrap();
    let duplicate = valid.replacen('{', r#"{"\u0066ormat":"trame.inventory-inputs/1","#, 1);
    assert!(transport::parse_bindings(duplicate.as_bytes()).is_err());
    let extra = valid.replacen('{', r#"{"unknown":0,"#, 1);
    assert!(transport::parse_bindings(extra.as_bytes()).is_err());
    for number in ["1e0", "1.0", "-1", "01", "9007199254740993"] {
        let bad = valid.replacen(
            &format!("\"bytes\":{}", b.contract.bytes),
            &format!("\"bytes\":{number}"),
            1,
        );
        assert!(
            transport::parse_bindings(bad.as_bytes()).is_err(),
            "{number}"
        );
    }
    let mut huge = b"TRINV1\0\0".to_vec();
    huge.extend((transport::MAX_RECORD as u32 + 1).to_le_bytes());
    assert_eq!(
        transport::read_frame(&mut huge.as_slice())
            .unwrap_err()
            .status,
        Status::Unresolved
    );
}

#[test]
fn distributed_order_uses_smallest_witness_and_never_credits_another_stage() {
    let (b, raw) = inputs();
    let c = core::parse_contract(CONTRACT).unwrap();
    let source = Subject::read("source", b.stages[0].artifact.as_ref().unwrap(), &raw[2]).unwrap();
    let preopt = Subject::read("preopt", b.stages[1].artifact.as_ref().unwrap(), &raw[3]).unwrap();
    let mut ledger = StageLedger::new("source", source.clone(), &c).unwrap();
    for k in (0..=u16::MAX).rev() {
        ledger.record(k, &core::trace(source.code(), k)).unwrap()
    }
    let (result, evidence) = ledger.finish(&generated(&source)).unwrap();
    assert_eq!(result.inputs, 65536);
    assert_eq!(
        result
            .edges
            .iter()
            .find(|e| e.pc == 2 && e.kind == "nonzero")
            .unwrap()
            .first,
        Some(0)
    );
    assert_eq!(
        result
            .edges
            .iter()
            .find(|e| e.pc == 2 && e.kind == "zero")
            .unwrap()
            .first,
        Some(2049)
    );
    assert_eq!(
        evidence.executed_paths.iter().map(|p| p.count).sum::<u32>(),
        65536
    );
    let e = StageLedger::new("preopt", preopt, &c)
        .unwrap()
        .finish(&[])
        .unwrap_err();
    assert_eq!(e.stage.as_deref(), Some("preopt"));
    assert_eq!(e.missing.len(), 65536);
    assert!(e.duplicates.is_empty());
}

#[test]
fn metadata_requires_objects_and_explicit_nullable_fields() {
    let (b, _) = inputs();
    let original = serde_json::to_value(&b).unwrap();
    let positional = serde_json::json!([
        b.format,
        b.run,
        b.model,
        b.contract,
        b.independent,
        b.stages
    ]);
    let mut cases = vec![positional];
    let mut value = original.clone();
    value["contract"] = serde_json::json!([b.contract.name, b.contract.bytes, b.contract.sha256]);
    cases.push(value);
    let mut value = original.clone();
    let stage = &b.stages[0];
    value["stages"][0] = serde_json::json!([stage.name, stage.artifact, stage.exclusion]);
    cases.push(value);
    let mut value = original.clone();
    let artifact = b.stages[0].artifact.as_ref().unwrap();
    value["stages"][0]["artifact"] =
        serde_json::json!([artifact.name, artifact.bytes, artifact.sha256]);
    cases.push(value);
    for (index, key) in [(0, "exclusion"), (5, "artifact")] {
        let mut value = original.clone();
        value["stages"][index].as_object_mut().unwrap().remove(key);
        cases.push(value);
    }
    for value in cases {
        assert!(
            transport::parse_bindings(&serde_json::to_vec(&value).unwrap()).is_err(),
            "accepted non-object or missing-null metadata: {value}"
        );
    }
    let mut whitespace = b" \n\t".to_vec();
    whitespace.extend(serde_json::to_vec_pretty(&b).unwrap());
    assert!(transport::parse_bindings(&whitespace).is_ok());
}

#[test]
fn metadata_validates_every_reference_before_subject_resolution() {
    let (b, _) = inputs();
    let original = serde_json::to_value(&b).unwrap();
    for pointer in [
        "/contract",
        "/independent",
        "/stages/0/artifact",
        "/stages/4/artifact",
    ] {
        for (field, invalid_value) in [
            ("name", serde_json::json!("../outside")),
            ("name", serde_json::json!("other-role")),
            ("bytes", serde_json::json!(2147483648u64)),
            ("sha256", serde_json::json!("A".repeat(64))),
            ("sha256", serde_json::json!("g".repeat(64))),
            ("sha256", serde_json::json!("a".repeat(63))),
            ("sha256", serde_json::json!("a".repeat(65))),
        ] {
            let mut value = original.clone();
            value.pointer_mut(pointer).unwrap()[field] = invalid_value;
            assert!(
                transport::parse_bindings(&serde_json::to_vec(&value).unwrap()).is_err(),
                "invalid {pointer}/{field} accepted"
            );
        }
    }
    for run in ["", "Upper", ".hidden", "a/b", &"a".repeat(97)] {
        let mut value = original.clone();
        value["run"] = run.into();
        assert!(transport::parse_bindings(&serde_json::to_vec(&value).unwrap()).is_err());
    }
    for count in [0, 2147483647] {
        let mut value = original.clone();
        value["contract"]["bytes"] = count.into();
        assert!(transport::parse_bindings(&serde_json::to_vec(&value).unwrap()).is_ok());
    }
}

#[test]
fn metadata_omitted_mandatory_null_is_not_explicit_null() {
    let (b, _) = inputs();
    let mut omissions = Vec::new();
    for (index, key) in [(0, "exclusion"), (5, "artifact")] {
        let mut value = serde_json::to_value(&b).unwrap();
        value["stages"][index].as_object_mut().unwrap().remove(key);
        if transport::parse_bindings(&serde_json::to_vec(&value).unwrap()).is_ok() {
            omissions.push((index, key));
        }
    }
    assert!(
        omissions.is_empty(),
        "accepted missing mandatory nullable keys: {omissions:?}"
    );
}

#[test]
fn metadata_duplicate_keys_are_rejected_before_shape_normalization() {
    let (b, _) = inputs();
    let valid = serde_json::to_string(&b).unwrap();
    let cases = [
        valid.replacen('{', r#"{"\u0066ormat":"trame.inventory-inputs/1","#, 1),
        valid.replacen(
            r#""contract":{"#,
            r#""contract":{"\u006eame":"contract","#,
            1,
        ),
        valid.replacen(
            r#""independent":{"#,
            r#""independent":{"\u006eame":"independent","#,
            1,
        ),
        valid.replacen(r#""stages":[{"#, r#""stages":[{"\u006eame":"source","#, 1),
        valid.replacen(r#""artifact":{"#, r#""artifact":{"\u006eame":"source","#, 1),
        valid.replacen(
            r#""name":"circuit","artifact":null"#,
            r#""name":"circuit","artifact":null,"\u0061rtifact":null"#,
            1,
        ),
    ];
    for raw in cases {
        assert_ne!(raw, valid);
        assert_eq!(
            transport::parse_bindings(raw.as_bytes()).unwrap_err().code,
            "transport.bindings"
        );
    }
}
