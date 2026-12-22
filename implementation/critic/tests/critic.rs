#[path = "../examples/support/mod.rs"]
mod support;
use trame_critic::*;
use trame_jobs::{ModelAdapter, State};
use trame_wire::compact::{self, Value, value};
use trame_wire::{Clause, Contract};

const TEXT: &str = "For every u16 k, if k <= 211 return (k,211-k,0); otherwise return (0,0,1). Finish within 16 logical ticks.";
fn completion(dev: &support::Development) -> Value {
    let p = RestrictedControl.generate(&dev.job, &dev.context).unwrap();
    let port = |name: &str| {
        trame_wire::parse_attachment(&p.artifacts.iter().find(|a| a.port == name).unwrap().bytes)
            .unwrap()
    };
    value!({"format":"trame.critic-response/1","state":"proposed","contract":port("contract"),"clauses":port("clauses"),"challenges":port("challenges"),"diagnostics":[]})
}
#[test]
fn complete_independent_domain_and_mutations() {
    let dev = support::development(TEXT);
    let c = completion(&dev);
    let a: Contract = compact::from_value(c["contract"].clone()).unwrap();
    let e = Expectation::from_contract(&a).unwrap();
    for k in 0..=u16::MAX {
        assert_eq!(
            e.evaluate(k).unwrap(),
            if k <= 211 { [k, 211 - k, 0] } else { [0, 0, 1] }
        );
    }
    let mut b = a.clone();
    b.outputs.swap(0, 1);
    assert!(matches!(
        compare_contracts(&a, &b).unwrap(),
        Some(Disagreement::Outputs { k: 0, .. })
    ));
    for op in ["eq", "lt"] {
        b = a.clone();
        for v in &mut b.outputs {
            v[1][0] = value!(op);
        }
        assert!(matches!(
            compare_contracts(&a, &b).unwrap(),
            Some(Disagreement::Outputs { .. })
        ));
    }
    b = a.clone();
    b.max_ticks = 17;
    assert_eq!(
        compare_contracts(&a, &b).unwrap(),
        Some(Disagreement::Ticks {
            expected: 16,
            observed: 17
        })
    );
}
#[test]
fn strict_model_shapes_and_preserved_raw() {
    let dev = support::development(TEXT);
    let valid = completion(&dev);
    let raw = compact::to_vec(&valid).unwrap();
    let mut adapter = CriticAdapter::new(support::profile(), move |_: &[u8]| Ok(raw.clone()));
    let p = adapter.generate(&dev.job, &dev.context).unwrap();
    assert_eq!(p.artifacts.len(), 3);
    assert!(adapter.attempts()[0].proposal.is_some());
    let mut variants = vec![];
    let mut v = valid.clone();
    v["contract"] = value!([
        "um.contract/1",
        "UM16",
        1,
        "development-0",
        "u16",
        [0, 0, 0],
        16,
        []
    ]);
    variants.push(v);
    let mut v = valid.clone();
    v["clauses"][0]["objective"]["sha256"] = value!("0".repeat(64));
    variants.push(v);
    let mut v = valid.clone();
    v["challenges"][0]["witness"] = value!("!1 (k 0 outputs [99 0 0] maxTicks 16)");
    variants.push(v);
    let mut v = valid.clone();
    v["extra"] = value!(true);
    variants.push(v);
    let mut v = valid.clone();
    v["contract"]["outputs"][0] = value!(65536);
    variants.push(v);
    for v in variants {
        assert!(parse_completion(&dev.job, &dev.context, &compact::to_vec(&v).unwrap()).is_err());
    }
    for raw in [
        b"{\"state\":0,\"st\\u0061te\":1}".to_vec(),
        b"[1,2,3]".to_vec(),
        b"{broken".to_vec(),
        b"!1 (state 0 'st\\u{61}te' 1)".to_vec(),
        b"!1 [1 2 3]".to_vec(),
    ] {
        let expected = raw.clone();
        let mut adapter = CriticAdapter::new(support::profile(), move |_: &[u8]| Ok(raw.clone()));
        assert!(adapter.generate(&dev.job, &dev.context).is_err());
        assert_eq!(
            adapter.attempts()[0].raw_completion.as_ref(),
            Some(&expected)
        );
    }
}
#[test]
fn diagnostics_require_closed_shapes_and_have_no_outputs() {
    let dev = support::development("sort records");
    for state in ["question", "conflict", "unsupported", "failure"] {
        let v = value!({"format":"trame.critic-response/1","state":state,"contract":null,"clauses":[],"challenges":[],"diagnostics":[{"code":"proof.open","detail":"Unresolved proposal","input":null,"witness":null}]});
        let p = parse_completion(&dev.job, &dev.context, &compact::to_vec(&v).unwrap()).unwrap();
        assert!(p.artifacts.is_empty());
        for field in ["input", "witness"] {
            let mut bad = v.clone();
            bad["diagnostics"][0].as_object_mut().unwrap().remove(field);
            assert!(
                parse_completion(&dev.job, &dev.context, &compact::to_vec(&bad).unwrap()).is_err()
            );
        }
    }
}
#[test]
fn utf8_spans_no_omissions_overlap_or_unresolved_claims() {
    let good = Clause {
        start: 0,
        end: 3,
        claims: vec!["/outputs".into()],
    };
    assert!(validate_clauses("éx", std::slice::from_ref(&good)).is_ok());
    for end in [0, 1, 2, 4] {
        let mut c = good.clone();
        c.end = end;
        assert!(validate_clauses("éx", &[c]).is_err());
    }
    assert!(validate_clauses("éx", &[good.clone(), good.clone()]).is_err());
    let mut bad = good;
    bad.claims = vec!["invented".into()];
    assert!(validate_clauses("éx", &[bad]).is_err());
}
#[test]
fn deterministic_stops_and_common_overlap() {
    for (text, state) in [
        (
            "Sort records by unspecified key (age or name).",
            State::Question,
        ),
        ("Require integer x > 7 and x <= 7.", State::Conflict),
        ("Require integer x > 6 and x <= 7.", State::Unsupported),
        ("unrecognized task", State::Unsupported),
        (
            "For every u16 k, return (k, 321, 17) within 16 logical ticks.",
            State::Proposed,
        ),
    ] {
        let dev = support::development(text);
        let p = RestrictedControl.generate(&dev.job, &dev.context).unwrap();
        assert_eq!(
            trame_jobs::parse_reply(&p.reply_frame, dev.job.record())
                .unwrap()
                .record()
                .state,
            state
        );
    }
}
#[test]
fn history_accounting_and_isolation() {
    let dev = support::history(
        &[
            "For every u16 k, return (k, 1, 2) within 16 logical ticks.",
            "Keep earlier terms.",
        ],
        false,
    );
    let prompt = prompt_bytes(&dev.job, &dev.context, &support::profile()).unwrap();
    let v: Value = compact::from_slice(&prompt).unwrap();
    assert_eq!(v["history"].as_array().unwrap().len(), 2);
    let p = RestrictedControl.generate(&dev.job, &dev.context).unwrap();
    assert_eq!(
        trame_jobs::parse_reply(&p.reply_frame, dev.job.record())
            .unwrap()
            .record()
            .state,
        State::Unsupported
    );
    for name in ["translation", "author-reply", "trial", "source"] {
        let r = trame_wire::Artifact::from_bytes(name, b"probe").unwrap();
        assert!(dev.context.related(&r).is_err());
        assert!(dev.context.input(name).is_none());
        let r = trame_platform::Artifact::of(name, b"probe").unwrap();
        assert!(
            dev.run
                .workspace(trame_platform::Role::Critic, &[r], &[])
                .is_err()
        );
    }
}
#[test]
fn exact_arithmetic_and_selected_arm() {
    let dev = support::development(TEXT);
    let v = completion(&dev);
    let mut c: Contract = compact::from_value(v["contract"].clone()).unwrap();
    c.outputs = [
        value!(["sub", ["add", "k", 65535], 65535]),
        value!(["if", ["eq", "k", 0], 0, ["sub", 1, 1]]),
        value!(0),
    ];
    assert!(validate_total(&c).is_ok());
    assert_eq!(
        Expectation::from_contract(&c)
            .unwrap()
            .evaluate(65535)
            .unwrap(),
        [65535, 0, 0]
    );
    c.outputs[0] = value!(["add", "k", 1]);
    assert!(validate_total(&c).is_err());
}

#[test]
fn earlier_question_and_full_history_preserved() {
    let dev = support::history(&["Keep the 16-tick deadline.", "Return (k, 2, 3)."], true);
    let prompt: Value =
        compact::from_slice(&prompt_bytes(&dev.job, &dev.context, &support::profile()).unwrap())
            .unwrap();
    assert!(
        prompt["questions"][0]["content"]["question"]
            .as_str()
            .unwrap()
            .contains("16-tick")
    );
    let maps=prompt["history"].as_array().unwrap().iter().map(|h|value!({"objective":h["reference"],"clauses":[{"start":0,"end":h["objective"]["text"].as_str().unwrap().len(),"claims":["/outputs","/maxTicks"]}]})).collect::<Vec<_>>();
    let mut completion = value!({"format":"trame.critic-response/1","state":"proposed","contract":{"format":"um.contract/1","profile":"UM16","revision":2,"objective":"development-1","input":"u16","outputs":["k",2,3],"maxTicks":16,"effects":[]},"clauses":maps,"challenges":[{"actor":"critic","claim":"/outputs","method":"expectation","witness":"!1 (k 0 outputs [0 2 3] maxTicks 16)","finding":"Ordered boundary expectation."}],"diagnostics":[]});
    assert!(
        parse_completion(
            &dev.job,
            &dev.context,
            &compact::to_vec(&completion).unwrap()
        )
        .is_ok()
    );
    completion["clauses"].as_array_mut().unwrap().remove(0);
    assert!(
        parse_completion(
            &dev.job,
            &dev.context,
            &compact::to_vec(&completion).unwrap()
        )
        .is_err()
    );
}

#[test]
fn nested_dead_arm_is_unresolved_and_witness_objects_strict() {
    let dev = support::development(
        "For every u16 k, if k < 0 return (1,2,3); otherwise return (0,0,0). Finish within 16 logical ticks.",
    );
    let p = RestrictedControl.generate(&dev.job, &dev.context).unwrap();
    assert_eq!(
        trame_jobs::parse_reply(&p.reply_frame, dev.job.record())
            .unwrap()
            .record()
            .state,
        State::Unsupported
    );
    let dev = support::development(TEXT);
    let mut c = completion(&dev);
    for witness in [
        "!1 [0 [0 211 0] 16]",
        "!1 (k 0 outputs [0 211 0] maxTicks 16 extra 0)",
    ] {
        c["challenges"][0]["witness"] = value!(witness);
        assert!(parse_completion(&dev.job, &dev.context, &compact::to_vec(&c).unwrap()).is_err());
    }
    let mut contract: Contract = compact::from_value(c["contract"].clone()).unwrap();
    contract.outputs = [
        value!(["if", ["lt", "k", 1], ["if", ["eq", "k", 1], 1, 0], 0]),
        value!(0),
        value!(0),
    ];
    assert!(validate_total(&contract).is_ok());
    assert!(challenge_inputs(&contract).is_err());
}

#[test]
fn compact_only_denials_and_exact_size_boundary() {
    let dev = support::development("unrecognized task");
    for (depth, accepted) in [(128, true), (129, false)] {
        let nested = format!("!1 {}0{}", "[".repeat(depth), "]".repeat(depth));
        assert_eq!(
            trame_wire::parse_attachment(nested.as_bytes()).is_ok(),
            accepted
        );
    }
    let valid = b"!1 (format trame.critic-response/1 state unsupported contract ~ clauses [] challenges [] diagnostics [(code proof.open detail unresolved input ~ witness ~)])";
    let mut exact = valid.to_vec();
    exact.resize(trame_jobs::MAX_RECORD, b' ');
    assert!(parse_completion(&dev.job, &dev.context, &exact).is_ok());
    exact.push(b' ');
    assert!(parse_completion(&dev.job, &dev.context, &exact).is_err());
    for raw in [
        br#"{"format":"trame.critic-response/1","state":"unsupported","contract":null,"clauses":[],"challenges":[],"diagnostics":[{"code":"proof.open","detail":"unresolved","input":null,"witness":null}]}"#.to_vec(),
        [b"\xef\xbb\xbf".as_slice(), valid].concat(),
        [valid.as_slice(), b" ()"].concat(),
        [valid.as_slice(), b"\xff"].concat(),
        b"!2 ()".to_vec(),
        b"!1 (state unsupported 'st\\u{61}te' failure)".to_vec(),
        b"!1 (nested (k 0 'k' 1))".to_vec(),
        b"!1 (input 18446744073709551616)".to_vec(),
        b"!1 (input -1)".to_vec(),
        b"!1 (input 01)".to_vec(),
        b"!1 (input 1.0)".to_vec(),
        b"!1 (input 1e0)".to_vec(),
        b"!1 (input '\\u{d800}')".to_vec(),
        format!("!1 {}0{}", "[".repeat(129), "]".repeat(129)).into_bytes(),
    ] {
        assert!(parse_completion(&dev.job, &dev.context, &raw).is_err());
    }
    let raw = String::from_utf8(valid.to_vec())
        .unwrap()
        .replace("state unsupported", "'st\\u{61}te' unsupported")
        .into_bytes();
    let expected = raw.clone();
    let mut adapter = CriticAdapter::new(support::profile(), move |_: &[u8]| Ok(raw.clone()));
    adapter.generate(&dev.job, &dev.context).unwrap();
    assert_eq!(
        adapter.attempts()[0].raw_completion.as_ref(),
        Some(&expected)
    );
}

#[test]
fn compact_witness_boundaries_and_no_legacy_or_tuple_escape() {
    for ticks in [1, 64] {
        let dev = support::development(&format!(
            "For every u16 k, return (k, 65535, 0) within {ticks} logical ticks."
        ));
        let c = completion(&dev);
        let contract: Contract = compact::from_value(c["contract"].clone()).unwrap();
        let challenge = |witness: String| trame_wire::Challenge {
            actor: "critic".into(),
            claim: "/outputs".into(),
            method: "expectation".into(),
            witness,
            finding: "Exact endpoint".into(),
        };
        for k in [0, 65535] {
            assert!(
                validate_challenge(
                    &contract,
                    &challenge(format!("!1 (k {k} outputs [{k} 65535 0] maxTicks {ticks})"))
                )
                .is_ok()
            );
        }
        for witness in [
            format!(r#"{{"k":0,"outputs":[0,65535,0],"maxTicks":{ticks}}}"#),
            format!("!1 [0 [0 65535 0] {ticks}]"),
            format!("!1 (k 65536 outputs [0 65535 0] maxTicks {ticks})"),
            format!("!1 (k 0 outputs [0 65536 0] maxTicks {ticks})"),
            "!1 (k 0 outputs [0 65535 0] maxTicks 0)".into(),
            "!1 (k 0 outputs [0 65535 0] maxTicks 65)".into(),
            format!("!1 (k 0 outputs [0 65535 0] maxTicks {ticks} extra ~)"),
            format!("!1 (k 0 'k' 0 outputs [0 65535 0] maxTicks {ticks})"),
            format!("!1 (k 0 outputs [0 65535 0] maxTicks {ticks}) ~"),
        ] {
            assert!(validate_challenge(&contract, &challenge(witness)).is_err());
        }
    }
}

#[test]
fn example_prompt_grants_only_the_current_machine_rules() {
    let dev = support::development(TEXT);
    let raw = prompt_bytes(&dev.job, &dev.context, &support::profile()).unwrap();
    let p = compact::parse(&raw).unwrap();
    let semantics = p["semantics"].as_str().unwrap();
    assert_eq!(semantics.as_bytes(), trame_profile::UM16);
    let shape = trame_wire::parse_attachment(semantics.as_bytes()).unwrap();
    assert_eq!(shape["format"], "trame.semantics/1");
    assert_eq!(shape["instructions"].as_array().unwrap().len(), 16);
    let text = std::str::from_utf8(&raw).unwrap();
    for leak in [
        "split objective",
        "First shared test",
        "2048 - k",
        "01 01 00 08",
        "JSON array",
        "um1.schema.json",
    ] {
        assert!(
            !text.contains(leak),
            "unexpected public or historical content {leak}"
        );
    }
}

#[test]
fn compact_prompt_keeps_authority_identity_and_protocol() {
    let dev = support::development(TEXT);
    let profile = support::profile();
    let raw = prompt_bytes(&dev.job, &dev.context, &profile).unwrap();
    assert!(raw.starts_with(b"!1 ("));
    let prompt = compact::parse(&raw).unwrap();
    assert_eq!(prompt["job"], compact::to_value(dev.job.record()).unwrap());
    assert_eq!(prompt["modelProfile"], compact::to_value(profile).unwrap());
    assert_eq!(prompt["history"][0]["objective"]["text"], TEXT);
    let instructions = prompt["instructions"].as_str().unwrap();
    for required in [
        "never permission",
        "No author drafts",
        "Preserve prior restrictions",
        "competing reading requires question",
        "Failed search is unsupported",
        "UTF-8 byte offsets",
        "!1 (k 0 outputs [0 19 3] maxTicks 16)",
    ] {
        assert!(instructions.contains(required), "{required}");
    }
    let transport = prompt["transport"].as_str().unwrap();
    for required in [
        "128 open containers",
        "no BOM",
        "no wrapping",
        "Decoded string keys unique",
        "No commas",
        "255 total nodes",
    ] {
        assert!(transport.contains(required), "{required}");
    }
}
