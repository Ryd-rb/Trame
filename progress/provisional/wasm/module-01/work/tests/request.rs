use serde_json::json;
use trame_wasm::{
    lower,
    request::{Attachment, CIRCUIT_EXCLUSION, FAULTS_EXCLUSION, Request, Stage, attachments},
};
use trame_wire::Artifact;
fn add(reg: &mut Vec<Attachment>, name: &str, bytes: &[u8]) -> Artifact {
    let a = Attachment::from_bytes(name, bytes).unwrap();
    let r = a.reference().clone();
    reg.push(a);
    r
}
#[test]
fn request_binds_all_seams_without_m1_substitution() {
    let c = lower(include_bytes!(
        "../../../../../../design/examples/split/split.trame"
    ))
    .unwrap();
    let mut reg = attachments(&c).unwrap();
    let refs = c.references().unwrap();
    let objective = add(
        &mut reg,
        "objective",
        include_bytes!("../../../../../../design/examples/split/objective.json"),
    );
    let contract = add(
        &mut reg,
        "contract",
        include_bytes!("../../../../../../design/examples/split/contract.json"),
    );
    let independent = add(
        &mut reg,
        "independent",
        include_bytes!("../../../../../../design/examples/split/contract.json"),
    );
    let challenge = add(&mut reg, "challenge", b"[]");
    let review=add(&mut reg,"review",&serde_json::to_vec(&json!({"format":"um.review/1","objective":objective,"contract":contract,"independent":independent,"clauseMap":[{"start":0,"end":3,"claims":["test-only"]}],"identity":"development-fixture","challengeLog":challenge,"outcome":"aligned"})).unwrap());
    let history = add(
        &mut reg,
        "history",
        &serde_json::to_vec(&json!([objective])).unwrap(),
    );
    let environment = add(&mut reg, "environment", b"development-only");
    let policy = add(&mut reg, "policy", b"no-publication");
    let tool = add(&mut reg, "fixture-tool", b"not-independent");
    let tools=add(&mut reg,"tools",&serde_json::to_vec(&json!({"compiler":tool,"generator":tool,"runner":tool,"checker":tool,"environment":environment,"policy":policy})).unwrap());
    let evidence = ["evidence-one", "evidence-two", "evidence-three"]
        .map(|name| add(&mut reg, name, b"unreviewed development evidence"));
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
    request.bind(&c, &reg).unwrap();
    let raw = serde_json::to_vec(&request).unwrap();
    assert_eq!(Request::parse(&raw).unwrap(), request);
    assert!(trame_wire::parse_record(trame_wire::Kind::Request, &raw).is_err());
    for mut bad in [
        request.clone(),
        request.clone(),
        request.clone(),
        request.clone(),
        request.clone(),
        request.clone(),
    ]
    .into_iter()
    .enumerate()
    {
        match bad.0 {
            0 => bad.1.profile = "UM16".into(),
            1 => bad.1.stages.swap(0, 1),
            2 => bad.1.stages[4].artifact = Some(refs[0].clone()),
            3 => bad.1.stages[5].exclusion = Some("any circuit".into()),
            4 => bad.1.evidence.clear(),
            _ => bad.1.maps = refs[0].clone(),
        };
        assert!(bad.1.bind(&c, &reg).is_err());
    }
    let mut value = serde_json::to_value(&request).unwrap();
    value["stages"][0]
        .as_object_mut()
        .unwrap()
        .remove("exclusion");
    assert!(Request::parse(&serde_json::to_vec(&value).unwrap()).is_err());
    assert!(
        Request::parse(br#"{"format":"trame.web-request/1","format":"um.request/1"}"#).is_err()
    );
    assert!(request.bind(&c, &reg[..reg.len() - 1]).is_err());
    let mut changed = raw.clone();
    changed.push(b'!');
    assert!(Request::parse(&changed).is_err());
}
