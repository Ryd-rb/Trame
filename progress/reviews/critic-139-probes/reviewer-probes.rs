#[path = "implementation/critic/examples/support/mod.rs"]
mod support;
use trame_critic::*;
use trame_jobs::{ModelAdapter, Artifact};
use trame_wire::{Contract, Challenge};
use trame_wire::compact::{self, value};

fn contract() -> Contract {
    compact::from_value(value!({"format":"um.contract/1","profile":"UM16","revision":1,"objective":"development-0","input":"u16","outputs":[["if",["lt","k",2],["if",["eq","k",0],7,8],9],"k",["sub",["add","k",65535],65535]],"maxTicks":16,"effects":[]})).unwrap()
}
fn challenge(k:u16) -> Challenge {
    Challenge {actor:"critic".into(),claim:"/outputs".into(),method:"expectation".into(),witness:format!("!1 (k {k} outputs [{} {k} {k}] maxTicks 16)",if k==0 {7} else if k==1 {8} else {9}),finding:"Independent three-arm boundary.".into()}
}
#[test]
fn nested_arms_require_all_three_concrete_routes_and_exact_math() {
    let c=contract();
    let e=Expectation::from_contract(&c).unwrap();
    for k in 0..=u16::MAX { assert_eq!(e.evaluate(k).unwrap(),[if k==0 {7} else if k==1 {8} else {9},k,k]); }
    for omitted in 0..3 {
        let incomplete=(0..3).filter(|k|*k!=omitted).map(challenge).collect::<Vec<_>>();
        assert!(validate_challenge_set(&c,&incomplete).is_err());
    }
    assert!(validate_challenge_set(&c,&[challenge(0),challenge(1),challenge(2)]).is_ok());
    let mut c=c;
    c.outputs[2]=value!(["if",["lt","k",0],["sub",0,1],0]);
    assert!(validate_total(&c).is_ok());
    assert!(challenge_inputs(&c).is_err());
}
#[test]
fn diagnostics_preserve_simultaneous_findings_reject_ungranted_or_ill_typed_data() {
    let dev=support::development("sort records");
    let mut c=value!({"format":"trame.critic-response/1","state":"question","contract":null,"clauses":[],"challenges":[],"diagnostics":[{"code":"intent.ambiguous","detail":"Choose key","input":0,"witness":dev.context.reference("objective").unwrap()},{"code":"proof.open","detail":"Missing proof","input":65535,"witness":null}]});
    let p=parse_completion(&dev.job,&dev.context,&compact::to_vec(&c).unwrap()).unwrap();
    let reply=trame_jobs::parse_reply(&p.reply_frame,dev.job.record()).unwrap();
    assert_eq!(reply.record().diagnostics.len(),2);
    assert!(p.artifacts.is_empty());
    for bad in [value!("65535"),value!(65536),value!(true),value!([])] {
        let mut d=c.clone(); d["diagnostics"][1]["input"]=bad;
        assert!(parse_completion(&dev.job,&dev.context,&compact::to_vec(&d).unwrap()).is_err());
    }
    c["diagnostics"][0]["witness"]=compact::to_value(Artifact::from_bytes("author-reply",b"probe").unwrap()).unwrap();
    assert!(parse_completion(&dev.job,&dev.context,&compact::to_vec(&c).unwrap()).is_err());
}
#[test]
fn exact_context_input_binding_and_role_are_enforced() {
    let dev=support::development("For every u16 k, return (k, 2, 3) within 16 logical ticks.");
    let p=RestrictedControl.generate(&dev.job,&dev.context).unwrap();
    let output=|name:&str|trame_wire::parse_attachment(&p.artifacts.iter().find(|o|o.port==name).unwrap().bytes).unwrap();
    let c=value!({"format":"trame.critic-response/1","state":"proposed","contract":output("contract"),"clauses":output("clauses"),"challenges":output("challenges"),"diagnostics":[]});
    let raw=compact::to_vec(&c).unwrap();
    for change in 0..3 {
        let mut j=dev.job.record().clone();
        if change==0 {j.inputs[0].value.sha256="0".repeat(64);} else if change==1 {j.inputs[1].value.bytes+=1;} else {j.role=trame_jobs::Role::Author;}
        let parsed=trame_jobs::parse_job(&trame_jobs::frame(&compact::to_vec(&j).unwrap()).unwrap()).unwrap();
        assert!(prompt_bytes(&parsed,&dev.context,&support::profile()).is_err());
        assert!(parse_completion(&parsed,&dev.context,&raw).is_err());
    }
    let mut bad=c; bad["clauses"][0]["objective"]["bytes"]=value!(1);
    assert!(parse_completion(&dev.job,&dev.context,&compact::to_vec(&bad).unwrap()).is_err());
}
#[test]
fn witness_is_a_complete_compact_named_record() {
    let c=contract();
    for raw in ["!u1\nret 0 0 0\n","!s1 ()","!w1 ()","!1 (k 0 outputs [7 0 0])","!1 (k 0 outputs [7 0] maxTicks 16)","!1 (k 0 outputs [7 0 0] maxTicks '16')","{\"k\":0,\"outputs\":[7,0,0],\"maxTicks\":16}","!1 (k 0 outputs [7 0 0] maxTicks 16)\n!1 ()"] {
        let mut ch=challenge(0);ch.witness=raw.into();assert!(validate_challenge(&c,&ch).is_err(),"{raw}");
    }
    let mut ch=challenge(0);ch.witness="!1 ('k' 0 outputs [7 0 0] 'maxTicks' 16)\r\n".into();
    assert!(validate_challenge(&c,&ch).is_ok());
}
#[test]
fn reproduce_development_prompt_semantics_leak() {
    let dev=support::development("For every u16 k, return (k, 2, 3) within 16 logical ticks.");
    let prompt=compact::parse(&prompt_bytes(&dev.job,&dev.context,&support::profile()).unwrap()).unwrap();
    let semantics=prompt["semantics"].as_str().unwrap();
    assert!(semantics.contains("## First shared test"));
    assert!(semantics.contains("| PC | Four bytes in hex | Effect |"));
    assert!(semantics.contains("A source tuple is a JSON array"));
}
