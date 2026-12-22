use trame_wasm::{
    lower,
    request::{Attachment, CIRCUIT_EXCLUSION, FAULTS_EXCLUSION, Request, Stage, attachments},
};
use trame_wire::Artifact;
use trame_wire::compact::{self, value};
fn add(reg: &mut Vec<Attachment>, name: &str, bytes: &[u8]) -> Artifact {
    let a = Attachment::from_bytes(name, bytes).unwrap();
    let r = a.reference().clone();
    reg.push(a);
    r
}
pub fn private_fixture() -> (trame_wasm::Candidate, Vec<Attachment>, Request) {
    let c = lower(include_bytes!(
        "../../../../../../../implementation/wire/vectors/split.trame"
    ))
    .unwrap();
    let mut reg = attachments(&c).unwrap();
    let refs = c.references().unwrap();
    let objective = add(
        &mut reg,
        "objective",
        include_bytes!("../../../../../../../implementation/wire/vectors/objective.trc"),
    );
    let contract = add(
        &mut reg,
        "contract",
        include_bytes!("../../../../../../../implementation/wire/vectors/contract.trc"),
    );
    let independent = add(
        &mut reg,
        "independent",
        include_bytes!("../../../../../../../implementation/wire/vectors/contract.trc"),
    );
    let challenge = add(&mut reg, "challenge", b"!1 []");
    let review=add(&mut reg,"review",&compact::to_vec(&value!({"format":"um.review/1","objective":objective,"contract":contract,"independent":independent,"clauseMap":[{"start":0,"end":3,"claims":["test-only"]}],"identity":"development-fixture","challengeLog":challenge,"outcome":"aligned"})).unwrap());
    let history = add(
        &mut reg,
        "history",
        &compact::to_vec(&value!([objective])).unwrap(),
    );
    let environment = add(&mut reg, "environment", b"!1 development-only");
    let policy = add(&mut reg, "policy", b"!1 no-publication");
    let tool = add(&mut reg, "fixture-tool", b"!1 not-independent");
    let tools=add(&mut reg,"tools",&compact::to_vec(&value!({"compiler":tool,"generator":tool,"runner":tool,"checker":tool,"environment":environment,"policy":policy})).unwrap());
    let evidence = ["evidence-one", "evidence-two", "evidence-three"]
        .map(|name| add(&mut reg, name, b"!1 'unreviewed development evidence'"));
    let lookup = |name: &str| {
        reg.iter()
            .find(|a| a.reference().name == name)
            .unwrap()
            .reference()
            .clone()
    };
    let mut stages: Vec<_> = refs
        .iter()
        .map(|r| Stage {
            name: r.name.clone(),
            artifact: Some(r.clone()),
            exclusion: None,
        })
        .collect();
    stages.extend([
        Stage {
            name: "circuit".into(),
            artifact: None,
            exclusion: Some(CIRCUIT_EXCLUSION.into()),
        },
        Stage {
            name: "faults".into(),
            artifact: None,
            exclusion: Some(FAULTS_EXCLUSION.into()),
        },
    ]);
    let request = Request {
        format: "trame.web-request/1".into(),
        profile: "web-um16/1".into(),
        run: "private-fixture".into(),
        objective,
        history,
        contract,
        review,
        source: refs[0].clone(),
        stages,
        maps: lookup("maps"),
        model: lookup("model"),
        tools,
        evidence: evidence.into(),
        bundle: lookup("bundle"),
        environment,
        policy,
    };
    (c, reg, request)
}
