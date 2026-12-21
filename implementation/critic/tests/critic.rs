#[path = "../examples/support/mod.rs"]
mod support;
use serde_json::{Value, json};
use trame_critic::*;
use trame_jobs::{ModelAdapter, State};
use trame_wire::{Clause, Contract};

const TEXT: &str = "For every u16 k, if k <= 211 return (k,211-k,0); otherwise return (0,0,1). Finish within 16 logical ticks.";
fn completion(dev: &support::Development) -> Value {
    let p = RestrictedControl.generate(&dev.job, &dev.context).unwrap();
    let port = |name: &str| {
        trame_wire::parse_attachment(&p.artifacts.iter().find(|a| a.port == name).unwrap().bytes)
            .unwrap()
    };
    json!({"format":"trame.critic-response/1","state":"proposed","contract":port("contract"),"clauses":port("clauses"),"challenges":port("challenges"),"diagnostics":[]})
}
#[test]
fn complete_independent_domain_and_mutations() {
    let dev = support::development(TEXT);
    let c = completion(&dev);
    let a: Contract = serde_json::from_value(c["contract"].clone()).unwrap();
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
            v[1][0] = json!(op);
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
    let raw = serde_json::to_vec(&valid).unwrap();
    let mut adapter = CriticAdapter::new(support::profile(), move |_: &[u8]| Ok(raw.clone()));
    let p = adapter.generate(&dev.job, &dev.context).unwrap();
    assert_eq!(p.artifacts.len(), 3);
    assert!(adapter.attempts()[0].proposal.is_some());
    let mut variants = vec![];
    let mut v = valid.clone();
    v["contract"] = json!([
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
    v["clauses"][0]["objective"]["sha256"] = json!("0".repeat(64));
    variants.push(v);
    let mut v = valid.clone();
    v["challenges"][0]["witness"] = json!("{\"k\":0,\"outputs\":[99,0,0],\"maxTicks\":16}");
    variants.push(v);
    let mut v = valid.clone();
    v["extra"] = json!(true);
    variants.push(v);
    let mut v = valid.clone();
    v["contract"]["outputs"][0] = json!(65536);
    variants.push(v);
    for v in variants {
        assert!(
            parse_completion(&dev.job, &dev.context, &serde_json::to_vec(&v).unwrap()).is_err()
        );
    }
    for raw in [
        b"{\"state\":0,\"st\\u0061te\":1}".to_vec(),
        b"[1,2,3]".to_vec(),
        b"{broken".to_vec(),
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
        let v = json!({"format":"trame.critic-response/1","state":state,"contract":null,"clauses":[],"challenges":[],"diagnostics":[{"code":"proof.open","detail":"Unresolved proposal","input":null,"witness":null}]});
        let p = parse_completion(&dev.job, &dev.context, &serde_json::to_vec(&v).unwrap()).unwrap();
        assert!(p.artifacts.is_empty());
        for field in ["input", "witness"] {
            let mut bad = v.clone();
            bad["diagnostics"][0].as_object_mut().unwrap().remove(field);
            assert!(
                parse_completion(&dev.job, &dev.context, &serde_json::to_vec(&bad).unwrap())
                    .is_err()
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
    let v: Value = serde_json::from_slice(&prompt).unwrap();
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
    let mut c: Contract = serde_json::from_value(v["contract"].clone()).unwrap();
    c.outputs = [
        json!(["sub", ["add", "k", 65535], 65535]),
        json!(["if", ["eq", "k", 0], 0, ["sub", 1, 1]]),
        json!(0),
    ];
    assert!(validate_total(&c).is_ok());
    assert_eq!(
        Expectation::from_contract(&c)
            .unwrap()
            .evaluate(65535)
            .unwrap(),
        [65535, 0, 0]
    );
    c.outputs[0] = json!(["add", "k", 1]);
    assert!(validate_total(&c).is_err());
}

#[test]
fn earlier_question_and_full_history_preserved() {
    let dev = support::history(&["Keep the 16-tick deadline.", "Return (k, 2, 3)."], true);
    let prompt: Value =
        serde_json::from_slice(&prompt_bytes(&dev.job, &dev.context, &support::profile()).unwrap())
            .unwrap();
    assert!(
        prompt["questions"][0]["content"]["question"]
            .as_str()
            .unwrap()
            .contains("16-tick")
    );
    let maps=prompt["history"].as_array().unwrap().iter().map(|h|json!({"objective":h["reference"],"clauses":[{"start":0,"end":h["objective"]["text"].as_str().unwrap().len(),"claims":["/outputs","/maxTicks"]}]})).collect::<Vec<_>>();
    let mut completion = json!({"format":"trame.critic-response/1","state":"proposed","contract":{"format":"um.contract/1","profile":"UM16","revision":2,"objective":"development-1","input":"u16","outputs":["k",2,3],"maxTicks":16,"effects":[]},"clauses":maps,"challenges":[{"actor":"critic","claim":"/outputs","method":"expectation","witness":"{\"k\":0,\"outputs\":[0,2,3],\"maxTicks\":16}","finding":"Ordered boundary expectation."}],"diagnostics":[]});
    assert!(
        parse_completion(
            &dev.job,
            &dev.context,
            &serde_json::to_vec(&completion).unwrap()
        )
        .is_ok()
    );
    completion["clauses"].as_array_mut().unwrap().remove(0);
    assert!(
        parse_completion(
            &dev.job,
            &dev.context,
            &serde_json::to_vec(&completion).unwrap()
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
        "[0,[0,211,0],16]",
        "{\"k\":0,\"outputs\":[0,211,0],\"maxTicks\":16,\"extra\":0}",
    ] {
        c["challenges"][0]["witness"] = json!(witness);
        assert!(
            parse_completion(&dev.job, &dev.context, &serde_json::to_vec(&c).unwrap()).is_err()
        );
    }
    let mut contract: Contract = serde_json::from_value(c["contract"].clone()).unwrap();
    contract.outputs = [
        json!(["if", ["lt", "k", 1], ["if", ["eq", "k", 1], 1, 0], 0]),
        json!(0),
        json!(0),
    ];
    assert!(validate_total(&contract).is_ok());
    assert!(challenge_inputs(&contract).is_err());
}
