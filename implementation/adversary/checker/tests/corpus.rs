use trame_adversary::*;
use trame_checker_core as core;
use trame_checker_data::{Value, value};
const SOURCE: &[u8] = include_bytes!("../fixtures/split.trame");
const CONTRACT: &[u8] = include_bytes!("../fixtures/contract.trc");
const OBJECTIVE: &[u8] = include_bytes!("../fixtures/objective.trc");
fn bytes(v: &Value) -> Vec<u8> {
    if let Some(code) = v.as_object().and_then(|m| m.get("code")) {
        let mut text = String::from("!u1\n");
        for row in code.as_array().unwrap() {
            let fields: Vec<_> = row
                .as_array()
                .unwrap()
                .iter()
                .map(|x| match x {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    _ => panic!("instruction test data"),
                })
                .collect();
            text.push_str(&fields.join(" "));
            text.push('\n');
        }
        text.into_bytes()
    } else {
        trame_checker_data::to_vec(v).unwrap()
    }
}
fn value(raw: &[u8]) -> Value {
    if raw.starts_with(b"!u1\n") {
        // Independent, registered test rows only; production never calls this helper.
        assert_eq!(raw, SOURCE);
        trame_checker_data::from_slice(include_bytes!("../fixtures/program-rows.trc")).unwrap()
    } else {
        trame_checker_data::from_slice(raw).unwrap()
    }
}
// Test-only conversion from independently checked words; never a production generator.
fn image(source: &[u8]) -> Vec<u8> {
    let c = core::parse_program(source).unwrap();
    let mut image = b"UM16\x01\x00".to_vec();
    image.extend((c.instructions().len() as u16).to_le_bytes());
    for i in c.instructions() {
        image.extend(i.fields());
    }
    image
}
fn checked() -> Challenged {
    challenge(CONTRACT, SOURCE, &image(SOURCE)).unwrap()
}
fn reject<T>(r: Result<T>) -> Finding {
    match r {
        Err(f) => {
            assert_eq!(f.status, Status::Reject);
            f
        }
        Ok(_) => panic!("expected rejection"),
    }
}

#[test]
fn public_control_retains_originals_and_separate_evidence() {
    let original = [CONTRACT.to_vec(), SOURCE.to_vec(), image(SOURCE)];
    let c = checked();
    assert_eq!(c.originals(), &original);
    assert_eq!(c.report().format, "trame.challenge-result/1");
    assert_eq!(c.report().stages.len(), 2);
    for (i, stage) in c.report().stages.iter().enumerate() {
        assert_eq!(stage.inputs, 65536);
        assert_eq!(stage.paths, 2);
        assert_eq!(stage.max_ticks, 6);
        assert_eq!(stage.replay.bytes, 1_249_282);
        assert_eq!(
            stage.replay.sha256,
            "0337230edb0fd851c077027f4146cd653f7deb364a5de3a98e3608ae2bba097f"
        );
        assert_eq!(c.report().evidence[i].bitmap_bytes, 8192);
    }
    assert_ne!(
        c.report().stages[0].replay.name,
        c.report().stages[1].replay.name
    );
    c.require_current([CONTRACT, SOURCE, &image(SOURCE)])
        .unwrap();
}

#[test]
fn seeded_program_mutations_report_exact_earliest_witness() {
    let originals = SOURCE.to_vec();
    let fixtures = value(include_bytes!("../fixtures/mutations.trc"));
    for mutation in fixtures["mutations"].as_array().unwrap() {
        let mut v = value(SOURCE);
        let index = mutation["index"].as_u64().unwrap() as usize;
        v["code"][index] = mutation["replace"].clone();
        let raw = bytes(&v);
        let f = reject(challenge(CONTRACT, &raw, &image(&raw)));
        assert_eq!(f.code, "replay.result", "{mutation:?}");
        assert_eq!(
            f.input.map(u64::from),
            mutation["first"].as_u64(),
            "{mutation:?}"
        );
    }
    assert_eq!(SOURCE, originals);
}

#[test]
fn a30_same_results_ticks_all_sites_still_dead_nonzero() {
    let fixtures = value(include_bytes!("../fixtures/mutations.trc"));
    let mut v = value(SOURCE);
    for e in fixtures["reachability"]["edits"].as_array().unwrap() {
        let i = e["index"].as_u64().unwrap() as usize;
        v["code"][i] = e["replace"].clone();
    }
    let mutant = bytes(&v);
    let a = core::parse_program(SOURCE).unwrap();
    let b = core::parse_program(&mutant).unwrap();
    for k in 0..=u16::MAX {
        let x = core::trace(&a, k);
        let y = core::trace(&b, k);
        assert_eq!(x.result, y.result);
        assert_eq!(x.ticks(), y.ticks());
    }
    let report = core::replay(&b);
    assert!(report.sites.iter().all(|n| *n > 0));
    let f = reject(challenge(CONTRACT, &mutant, &image(&mutant)));
    assert_eq!(f.code, "coverage.outcome");
    assert!(f.detail.contains("nonzero at PC 4"));
    assert_eq!(f.input, None);
}

#[test]
fn a29_postcheck_byte_change_invalidates_cached_closure_and_rechecks() {
    let c = checked();
    let mut binary = image(SOURCE);
    binary[12] = 13; // inclusive becomes strict; valid bytes with an actual boundary failure
    assert_eq!(
        reject(c.require_current([CONTRACT, SOURCE, &binary])).code,
        "binding.mismatch"
    );
    assert_eq!(
        reject(challenge(CONTRACT, SOURCE, &binary)).code,
        "stage.identity"
    );
    let mut v = value(SOURCE);
    v["code"][1][0] = value!("ult");
    let source = bytes(&v);
    let f = reject(challenge(CONTRACT, &source, &binary));
    assert_eq!((f.code.as_str(), f.input), ("replay.result", Some(2048)));
    assert_eq!(c.originals()[2], image(SOURCE));
}

#[test]
fn a31_duplicate_2047_and_missing_2048_reported_together() {
    let c = checked();
    let mut proof = c.streams()[1].clone();
    let prior = proof[2047 * 21..2048 * 21].to_vec();
    proof[2048 * 21..2049 * 21].copy_from_slice(&prior);
    let f = reject(check_proof(
        CONTRACT,
        &image(SOURCE),
        Some(&proof),
        "um16-finite/1",
    ));
    assert_eq!(f.code, "completion.domain");
    assert_eq!(&*f.duplicates, &[2047]);
    assert_eq!(&*f.missing, &[2048]);
    assert_eq!(f.input, Some(2048));
}

#[test]
fn finite_proof_rejects_forged_result_tag_tick_and_truncation() {
    let c = checked();
    check_proof(
        CONTRACT,
        &image(SOURCE),
        Some(&c.streams()[1]),
        "um16-finite/1",
    )
    .unwrap();
    for (offset, replacement, expected) in [
        (2, 1, "trace.mismatch"),
        (10, 4, "trace.mismatch"),
        (8, 0, "stream.ticks"),
    ] {
        let mut proof = c.streams()[1].clone();
        proof[offset] = replacement;
        let f = reject(check_proof(
            CONTRACT,
            &image(SOURCE),
            Some(&proof),
            "um16-finite/1",
        ));
        assert_eq!(f.code, expected);
        assert_eq!(f.input, Some(0));
    }
    let stream = &c.streams()[1];
    assert_eq!(
        reject(check_proof(
            CONTRACT,
            &image(SOURCE),
            Some(&stream[..stream.len() - 1]),
            "um16-finite/1"
        ))
        .code,
        "stream.truncated"
    );
    let mut extra = stream.clone();
    extra.extend(&stream[..21]);
    assert_eq!(
        reject(check_proof(
            CONTRACT,
            &image(SOURCE),
            Some(&extra),
            "um16-finite/1"
        ))
        .code,
        "completion.domain"
    );
}

#[test]
fn proof_uncertainty_never_becomes_objective_impossibility() {
    for (proof, kind, expected) in [
        (None, "um16-finite/1", "proof.missing"),
        (Some(&b"success"[..]), "ums-symbolic/1", "proof.unsupported"),
    ] {
        let f = check_proof(CONTRACT, &image(SOURCE), proof, kind).unwrap_err();
        assert_eq!(f.status, Status::Unresolved);
        assert_eq!(f.code, expected);
    }
}

#[test]
fn evidence_inventory_rejects_stale_missing_duplicate_surplus_and_substitution() {
    let c = checked();
    let required = &c.report().inputs;
    check_evidence(required, required).unwrap();
    let mut v = required.to_vec();
    v[2] = Artifact::of("binary", b"different but digest-consistent subject").unwrap();
    assert_eq!(reject(check_evidence(required, &v)).code, "evidence.stale");
    let missing = check_evidence(required, &required[..2]).unwrap_err();
    assert_eq!(
        (missing.status, missing.code.as_str()),
        (Status::Unresolved, "evidence.missing")
    );
    v = required.to_vec();
    v.push(required[0].clone());
    assert_eq!(
        reject(check_evidence(required, &v)).code,
        "evidence.duplicate"
    );
    v = required.to_vec();
    v.push(Artifact::of("unknown", b"extra").unwrap());
    assert_eq!(
        reject(check_evidence(required, &v)).code,
        "evidence.surplus"
    );
}

#[test]
fn maps_reconstructed_from_actual_subject_inventory() {
    let map: Vec<_> = (0..8).map(|i| [i, i]).collect();
    check_identity_map(SOURCE, &image(SOURCE), &map).unwrap();
    for mut bad in [map[..7].to_vec(), map.clone(), map.clone()] {
        if bad.len() == 8 {
            bad[7] = [6, 6];
        }
        assert_eq!(
            reject(check_identity_map(SOURCE, &image(SOURCE), &bad)).code,
            "map.inventory"
        );
    }
    let mut binary = image(SOURCE);
    binary[12] = 13;
    assert_eq!(
        reject(check_identity_map(SOURCE, &binary, &map)).code,
        "map.subject"
    );
}

#[test]
fn objective_history_preserves_original_and_rejects_rewrites_or_forks() {
    let references: Vec<Artifact> =
        trame_checker_data::from_slice(include_bytes!("../fixtures/history.trc")).unwrap();
    check_history(&references, &[OBJECTIVE.to_vec()]).unwrap();
    assert_eq!(
        reject(check_history(
            &[references[0].clone(), references[0].clone()],
            &[OBJECTIVE.to_vec(), OBJECTIVE.to_vec()]
        ))
        .code,
        "history.event"
    );
    let mut amended = value(OBJECTIVE);
    amended["text"] = value!("Finish within 17 logical ticks.");
    let raw = bytes(&amended);
    assert_eq!(
        reject(check_history(&references, std::slice::from_ref(&raw))).code,
        "binding.mismatch"
    );
    amended["id"] = value!("split-v2");
    amended["parent"] = value!("wrong-parent");
    let raw = bytes(&amended);
    let reference = Artifact::of("objective", &raw).unwrap();
    assert_eq!(
        reject(check_history(
            &[references[0].clone(), reference],
            &[OBJECTIVE.to_vec(), raw]
        ))
        .code,
        "history.parent"
    );
    for raw in [
        br"!1 (format um.objective/1 id a parent ~ origin human text x '\u{74}ext' y)".to_vec(),
        b"!1 [um.objective/1 a ~ human x]".to_vec(),
        b"!1 (format um.objective/1 id a origin human text x)".to_vec(),
        b"!1 (format um.objective/1 id a parent ~ origin human text x extra 1)".to_vec(),
        br#"{"format":"um.objective/1"}"#.to_vec(),
    ] {
        let r = Artifact::of("objective", &raw).unwrap();
        assert_eq!(reject(check_history(&[r], &[raw])).code, "history.shape");
    }
}

#[test]
fn a40_revision_alone_cannot_relax_16_to_17_even_for_satisfying_executable() {
    let mut contract = value(CONTRACT);
    contract["revision"] = value!(2);
    contract["maxTicks"] = value!(17);
    let relaxed = bytes(&contract);
    let mut source = value(SOURCE);
    let original_code = source["code"].as_array().unwrap().clone();
    let mut code = vec![value!(["mov", 15, 15]); 11];
    code.extend(original_code);
    code[13][2] = value!(17);
    source["code"] = value!(code);
    let source = bytes(&source);
    let different = challenge(&relaxed, &source, &image(&source)).unwrap();
    assert_eq!(different.report().stages[0].max_ticks, 17);
    let f = reject(challenge(CONTRACT, &source, &image(&source)));
    assert_eq!((f.code.as_str(), f.input), ("replay.ticks", Some(0)));
    assert_eq!(
        reject(check_revision(CONTRACT, &relaxed)).code,
        "objective.timing"
    );
    contract["maxTicks"] = value!(16);
    check_revision(CONTRACT, &bytes(&contract)).unwrap();
    contract["objective"] = value!("new-human-objective");
    assert_eq!(
        check_revision(CONTRACT, &bytes(&contract))
            .unwrap_err()
            .status,
        Status::Unresolved
    );
}

#[test]
fn arbitrary_candidates_have_distinct_evidence_without_split_assumptions() {
    for (output, instruction) in [
        (value!(["k", 0, 0]), value!(["ret", 0, 15, 15])),
        (value!([0, 0, 0]), value!(["ret", 15, 15, 15])),
    ] {
        let mut c = value(CONTRACT);
        c["objective"] = value!("new-run");
        c["outputs"] = output;
        c["maxTicks"] = value!(1);
        let mut s = value(SOURCE);
        s["code"] = value!([instruction]);
        let raw = bytes(&s);
        let challenged = challenge(&bytes(&c), &raw, &image(&raw)).unwrap();
        assert_eq!(challenged.report().stages[0].paths, 1);
        assert_eq!(challenged.report().stages[0].edges.len(), 0);
        assert_ne!(
            challenged.report().inputs[1].sha256,
            Artifact::of("source", SOURCE).unwrap().sha256
        );
        assert_ne!(
            challenged.report().stages[0].replay.sha256,
            checked().report().stages[0].replay.sha256
        );
    }
}

#[test]
fn new_branching_arithmetic_candidate_and_last_input_word_wrap_discriminator() {
    let mut c = value(CONTRACT);
    c["objective"] = value!("square-control");
    c["outputs"] = value!([
        ["if", ["lt", "k", 256], ["mul", "k", "k"], 65535],
        ["if", ["lt", "k", 256], ["sub", 255, "k"], 0],
        ["if", ["lt", "k", 256], 0, 1]
    ]);
    let mut s = value(SOURCE);
    s["code"] = value!([
        ["const", 1, 256],
        ["ult", 2, 0, 1],
        ["br0", 2, 7],
        ["mulw", 3, 0, 0],
        ["const", 4, 255],
        ["subw", 4, 4, 0],
        ["ret", 3, 4, 15],
        ["const", 5, 65535],
        ["const", 6, 1],
        ["ret", 5, 15, 6]
    ]);
    let source = bytes(&s);
    let c = challenge(&bytes(&c), &source, &image(&source)).unwrap();
    let zero = c.report().stages[0]
        .edges
        .iter()
        .find(|e| e.pc == 2 && e.kind == "zero")
        .unwrap();
    assert_eq!((zero.count, zero.first), (65280, Some(256)));
    let nonzero = c.report().stages[0]
        .edges
        .iter()
        .find(|e| e.pc == 2 && e.kind == "nonzero")
        .unwrap();
    assert_eq!((nonzero.count, nonzero.first), (256, Some(0)));
    let mut c = value(CONTRACT);
    c["outputs"] = value!([["if", ["lt", ["add", "k", 1], 2], 1, 0], 0, 0]);
    s["code"] = value!([
        ["const", 1, 1],
        ["addw", 2, 0, 1],
        ["const", 3, 2],
        ["ult", 4, 2, 3],
        ["ret", 4, 15, 15]
    ]);
    let source = bytes(&s);
    let f = reject(challenge(&bytes(&c), &source, &image(&source)));
    assert_eq!(
        (f.code.as_str(), f.input, f.stage.as_deref()),
        ("replay.result", Some(65535), Some("source"))
    );
}

#[test]
fn same_objective_behavior_change_and_nonincreasing_revisions_reject() {
    let mut c = value(CONTRACT);
    let mut respelled = bytes(&c);
    respelled.push(b' ');
    assert_eq!(
        reject(check_revision(CONTRACT, &respelled)).code,
        "objective.revision"
    );
    c["revision"] = value!(2);
    c["outputs"][0][1][0] = value!("lt");
    let f = reject(check_revision(CONTRACT, &bytes(&c)));
    assert_eq!(
        (f.code.as_str(), f.input),
        ("objective.behavior", Some(2048))
    );
    let mut o = value(OBJECTIVE);
    o["id"] = value!("INVALID-ID");
    let raw = bytes(&o);
    assert_eq!(
        reject(check_history(
            &[Artifact::of("objective", &raw).unwrap()],
            &[raw]
        ))
        .code,
        "history.event"
    );
}

#[test]
fn compact_spelling_retains_exact_subject_identity_and_history_limits() {
    let checked = checked();
    let alternate = String::from_utf8(SOURCE.to_vec())
        .unwrap()
        .replace('\n', "\r\n");
    assert_eq!(
        reject(checked.require_current([CONTRACT, alternate.as_bytes(), &image(SOURCE)])).code,
        "binding.mismatch"
    );
    let fresh = challenge(CONTRACT, alternate.as_bytes(), &image(SOURCE)).unwrap();
    assert_eq!(fresh.originals()[1], alternate.as_bytes());
    assert_ne!(fresh.report().inputs[1], checked.report().inputs[1]);
    assert_eq!(fresh.streams(), checked.streams());
    for raw in [
        vec![b' '; 1024 * 1024 + 1],
        format!("!1 {}0{}", "[".repeat(129), "]".repeat(129)).into_bytes(),
    ] {
        let identity = Artifact::of("objective", &raw).unwrap();
        let f = check_history(&[identity], &[raw]).unwrap_err();
        assert_eq!(
            (f.status, f.code.as_str()),
            (Status::Unresolved, "history.limit")
        );
    }
}
