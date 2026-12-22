use super::*;
const SOURCE: &[u8] = include_bytes!("../../checker-core/testdata/split.trame");
const CONTRACT: &[u8] = include_bytes!("../../checker-core/testdata/contract.trc");
const INDEPENDENT: &[u8] = include_bytes!("../../checker-core/testdata/independent.trc");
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
    let expected: trame_checker_data::Value =
        trame_checker_data::from_slice(include_bytes!("../../checker-core/testdata/replay.trc"))
            .unwrap();
    let actual = trame_checker_data::to_value(v.stages()).unwrap();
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
    let bytes = std::str::from_utf8(SOURCE)
        .unwrap()
        .replace("mov 4 0", "br0 6 5")
        .replace("ret 6 4 3", "ret 6 0 3")
        .into_bytes();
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
    differing[4] = std::str::from_utf8(SOURCE)
        .unwrap()
        .replace("mov 4 0", "mov 4 4")
        .into_bytes();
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
    let valid = trame_checker_data::to_string(&b).unwrap();
    let duplicate = valid.replacen('(', r"('\u{66}ormat' trame.inventory-inputs/1 ", 1);
    assert!(transport::parse_bindings(duplicate.as_bytes()).is_err());
    let extra = valid.replacen('(', "(unknown 0 ", 1);
    assert!(transport::parse_bindings(extra.as_bytes()).is_err());
    for number in ["1e0", "1.0", "-1", "01", "9007199254740993"] {
        let bad = valid.replacen(
            &format!("bytes {}", b.contract.bytes),
            &format!("bytes {number}"),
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
    let original = trame_checker_data::to_value(&b).unwrap();
    let positional = trame_checker_data::value!([
        b.format,
        b.run,
        b.model,
        b.contract,
        b.independent,
        b.stages
    ]);
    let mut cases = vec![positional];
    let mut value = original.clone();
    value["contract"] =
        trame_checker_data::value!([b.contract.name, b.contract.bytes, b.contract.sha256]);
    cases.push(value);
    let mut value = original.clone();
    let stage = &b.stages[0];
    value["stages"][0] = trame_checker_data::value!([stage.name, stage.artifact, stage.exclusion]);
    cases.push(value);
    let mut value = original.clone();
    let artifact = b.stages[0].artifact.as_ref().unwrap();
    value["stages"][0]["artifact"] =
        trame_checker_data::value!([artifact.name, artifact.bytes, artifact.sha256]);
    cases.push(value);
    for (index, key) in [(0, "exclusion"), (5, "artifact")] {
        let mut value = original.clone();
        value["stages"][index].as_object_mut().unwrap().remove(key);
        cases.push(value);
    }
    for value in cases {
        assert!(
            transport::parse_bindings(&trame_checker_data::to_vec(&value).unwrap()).is_err(),
            "accepted non-object or missing-null metadata: {value:?}"
        );
    }
    let mut whitespace = trame_checker_data::to_vec(&b).unwrap();
    whitespace.splice(3..3, b" \n\t".iter().copied());
    whitespace.extend(b" \r\n");
    assert!(transport::parse_bindings(&whitespace).is_ok());
}

#[test]
fn metadata_validates_every_reference_before_subject_resolution() {
    let (b, _) = inputs();
    let original = trame_checker_data::to_value(&b).unwrap();
    for pointer in [
        "/contract",
        "/independent",
        "/stages/0/artifact",
        "/stages/4/artifact",
    ] {
        for (field, invalid_value) in [
            ("name", trame_checker_data::value!("../outside")),
            ("name", trame_checker_data::value!("other-role")),
            ("bytes", trame_checker_data::value!(2147483648u64)),
            ("sha256", trame_checker_data::value!("A".repeat(64))),
            ("sha256", trame_checker_data::value!("g".repeat(64))),
            ("sha256", trame_checker_data::value!("a".repeat(63))),
            ("sha256", trame_checker_data::value!("a".repeat(65))),
        ] {
            let mut value = original.clone();
            let reference = match pointer {
                "/contract" => &mut value["contract"],
                "/independent" => &mut value["independent"],
                "/stages/0/artifact" => &mut value["stages"][0]["artifact"],
                _ => &mut value["stages"][4]["artifact"],
            };
            reference[field] = invalid_value;
            assert!(
                transport::parse_bindings(&trame_checker_data::to_vec(&value).unwrap()).is_err(),
                "invalid {pointer}/{field} accepted"
            );
        }
    }
    for run in ["", "Upper", ".hidden", "a/b", &"a".repeat(97)] {
        let mut value = original.clone();
        value["run"] = run.into();
        assert!(transport::parse_bindings(&trame_checker_data::to_vec(&value).unwrap()).is_err());
    }
    for count in [0, 2147483647] {
        let mut value = original.clone();
        value["contract"]["bytes"] = count.into();
        assert!(transport::parse_bindings(&trame_checker_data::to_vec(&value).unwrap()).is_ok());
    }
}

#[test]
fn metadata_omitted_mandatory_null_is_not_explicit_null() {
    let (b, _) = inputs();
    let mut omissions = Vec::new();
    for (index, key) in [(0, "exclusion"), (5, "artifact")] {
        let mut value = trame_checker_data::to_value(&b).unwrap();
        value["stages"][index].as_object_mut().unwrap().remove(key);
        if transport::parse_bindings(&trame_checker_data::to_vec(&value).unwrap()).is_ok() {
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
    let valid = trame_checker_data::to_string(&b).unwrap();
    let cases = [
        valid.replacen('(', r"('\u{66}ormat' trame.inventory-inputs/1 ", 1),
        valid.replacen("contract (", r"contract ('\u{6e}ame' contract ", 1),
        valid.replacen("independent (", r"independent ('\u{6e}ame' independent ", 1),
        valid.replacen("stages [(", r"stages [('\u{6e}ame' source ", 1),
        valid.replacen("artifact (", r"artifact ('\u{6e}ame' source ", 1),
        valid.replace("artifact ~", r"artifact ~ '\u{61}rtifact' ~"),
    ];
    for raw in cases {
        assert_ne!(raw, valid);
        assert_eq!(
            transport::parse_bindings(raw.as_bytes()).unwrap_err().code,
            "transport.bindings"
        );
    }
}

#[test]
fn compact_only_subjects_bind_exact_new_bytes() {
    let (b, raw) = inputs();
    let legacy = [
        include_bytes!("../../../design/examples/split/contract.json").as_slice(),
        include_bytes!("../../../design/examples/exchange/independent.json").as_slice(),
        include_bytes!("../../../design/examples/split/split.trame").as_slice(),
    ];
    for i in 0..6 {
        let mut bad = raw.clone();
        bad[i] = legacy[i.min(2)].to_vec();
        let mut bound = b.clone();
        if i == 0 {
            bound.contract = Artifact::of("contract", &bad[i]).unwrap();
        } else if i == 1 {
            bound.independent = Artifact::of("independent", &bad[i]).unwrap();
        } else {
            bound.stages[i - 2].artifact = Some(Artifact::of(STAGES[i - 2], &bad[i]).unwrap());
        }
        assert!(verify(&bound, &bad).is_err(), "legacy subject {i}");
    }
    let mut alternate = raw.clone();
    alternate[2] = std::str::from_utf8(SOURCE)
        .unwrap()
        .replace("mov 4 0", "  mov\t4 0  ")
        .into_bytes();
    assert_eq!(
        verify(&b, &alternate).err().unwrap().code,
        "binding.mismatch"
    );
    let mut rebound = b.clone();
    rebound.stages[0].artifact = Some(Artifact::of("source", &alternate[2]).unwrap());
    let result = verify(&rebound, &alternate).unwrap();
    assert_eq!(result.subjects()[0].bytes(), alternate[2]);
    let bytes = transport::output_compact(&result).unwrap();
    assert!(bytes.starts_with(b"!1 ("));
    assert!(!bytes.ends_with(b"\n"));
    let value: trame_checker_data::Value = trame_checker_data::from_slice(&bytes).unwrap();
    assert_eq!(trame_checker_data::to_vec(&value).unwrap(), bytes);
}

#[test]
fn compact_metadata_syntax_and_limits_are_strict() {
    for raw in [
        br#"{"format":"trame.inventory-inputs/1"}"#.as_slice(),
        b"!2 ()",
        b"!1 () ()",
        b"!1 (a 1,a 2)",
        b"!1 (a 1 a 2)",
        b"!1 (a 18446744073709551616)",
        br"!1 (a '\u{d800}')",
        br"!1 (a '\u{110000}')",
        br"!1 (a '\x00')",
        b"!1 (a \xff)",
        b"\xef\xbb\xbf!1 ()",
        b" !1 ()",
        b"!u1\nret 0 0 0\n",
    ] {
        assert_eq!(
            transport::parse_bindings(raw).unwrap_err().status,
            Status::Reject,
            "{raw:?}"
        );
    }
    let deep = format!("!1 {}0{}", "[".repeat(129), "]".repeat(129));
    let finding = transport::parse_bindings(deep.as_bytes()).unwrap_err();
    assert_eq!(
        (finding.status, finding.code.as_str()),
        (Status::Unresolved, "transport.depth")
    );
    let huge = vec![b' '; transport::MAX_RECORD + 1];
    assert_eq!(
        transport::parse_bindings(&huge).unwrap_err().status,
        Status::Unresolved
    );
    let (b, raw) = inputs();
    let mut frame = Vec::new();
    let mut huge = b.clone();
    huge.run = "a".repeat(transport::MAX_RECORD);
    let finding = transport::write_frame(&mut frame, &huge, &raw).unwrap_err();
    assert_eq!(
        (finding.status, finding.code.as_str()),
        (Status::Unresolved, "transport.size")
    );
    assert!(frame.is_empty());
    transport::write_frame(&mut frame, &b, &raw).unwrap();
    let n = u32::from_le_bytes(frame[8..12].try_into().unwrap()) as usize;
    assert_eq!(&frame[12..15], b"!1 ");
    let mut legacy = b"TRINV1\0\0".to_vec();
    legacy.extend(2u32.to_le_bytes());
    legacy.extend(b"{}");
    legacy.extend_from_slice(&frame[12 + n..]);
    assert_eq!(
        transport::read_frame(&mut legacy.as_slice())
            .unwrap_err()
            .code,
        "transport.bindings"
    );
}
