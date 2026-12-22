use super::*;
use formal::{Selection, check_request, decide, inspect_verdict};
use trame_refinement::records::*;

fn put(c: &mut Closure, name: &str, v: impl serde::Serialize) -> Artifact {
    raw(c, name, wire::to_vec(&v).unwrap())
}
fn raw(c: &mut Closure, name: &str, b: Vec<u8>) -> Artifact {
    let a = Artifact::bind(name, &b);
    c.insert(name.to_string(), b);
    a
}
fn triples(p: &Path) -> Vec<(&str, usize, Edge)> {
    p.iter().map(|&(i, e)| ("code", i, e)).collect()
}
fn contract(r: &Region) -> (Request, Closure) {
    let (u, out) = witness(r, &r.image, true);
    let replay = check_bytes(&u, &out).unwrap();
    let p = Profile::parse(&r.profile).unwrap();
    let mut c = Closure::new();
    let source = raw(&mut c, "original.trame", SPLIT.into());
    let pre = raw(&mut c, "pre.trame", SPLIT.into());
    let post = raw(&mut c, "post.trame", SPLIT.into());
    let content = raw(&mut c, "code.bin", out["code.bin"].clone());
    let model = put(&mut c, "model", p.model());
    let abi = put(
        &mut c,
        "abi",
        Abi {
            format: "rivo.abi/1".into(),
            input: p.input(),
            outputs: p.outputs(),
            clobbers: replay
                .clobbers
                .iter()
                .copied()
                .filter(|&x| p.scratch(x))
                .collect(),
        },
    );
    let loader=raw(&mut c,"loader",b"!1 (continuation exclusive-end-runner-boundary effects [] format rivo.loader/1 operation identity)".to_vec());
    let package = put(
        &mut c,
        "package",
        Package {
            format: "trame.target-package/1".into(),
            profile: r.profile.clone(),
            entry: "code".into(),
            assets: vec![Asset {
                id: "code".into(),
                kind: "code".into(),
                base: Some(replay.base.clone()),
                alignment: p.align() as u32,
                content: content.clone(),
            }],
            loader,
        },
    );
    let mut pins = vec![];
    for (offset, hex) in &r.pins {
        let bytes = raw(&mut c, "fixed", bytes(hex));
        let offset = *offset as u32;
        let contract = put(
            &mut c,
            "pin",
            PinContract {
                format: "rivo.enclosing-pin/1".into(),
                package: package.clone(),
                source: source.clone(),
                abi: abi.clone(),
                asset: "code".into(),
                offset,
                length: bytes.bytes,
            },
        );
        pins.push(Pin {
            asset: "code".into(),
            offset,
            bytes,
            contract,
        });
    }
    let plan = Plan {
        format: "trame.target-plan/1".into(),
        profile: r.profile.clone(),
        source: source.clone(),
        abi,
        pins,
        faults: None,
        environment: put(&mut c, "env", "rivo.fixed-region/1"),
        features: put(&mut c, "feature", "rivo.base-registers/1"),
        observations: put(&mut c, "obs", "rivo.um16-history/1"),
        limits: put(
            &mut c,
            "limits",
            Limits {
                format: "rivo.limits/1".into(),
                max_ticks: 16,
            },
        ),
    };
    let plan = put(&mut c, "plan", plan);
    let target = put(
        &mut c,
        "target",
        Selection {
            format: "rivo.typed/1".into(),
            profile: r.profile.clone(),
            entry: 0,
            end: content.bytes as usize,
            base: replay.base.clone(),
            model: model.clone(),
            post: post.clone(),
            image: content,
            flags: replay.flags,
            instructions: replay.selected,
            clobbers: replay.clobbers,
            relocations: replay.relocations,
        },
    );
    let assets = [source, pre, post, target, package.clone()];
    let stages = [
        "source", "preopt", "postopt", "target", "binary", "circuit", "faults",
    ]
    .iter()
    .enumerate()
    .map(|(i, n)| trame_refinement::records::Stage {
        stage: n.to_string(),
        artifact: assets.get(i).cloned(),
        exclusion: match i {
            5 => Some("Pure register CPU region without circuit implementation".into()),
            6 => Some("Healthy CPU model without fault inputs".into()),
            _ => None,
        },
    })
    .collect();
    let mut relations = vec![];
    for (n, pair) in assets.windows(2).enumerate() {
        let from = pair[0].clone();
        let to = pair[1].clone();
        let name = format!("c{n}");
        let cuts = match n {
            0 | 1 => put(
                &mut c,
                &name,
                replay
                    .cuts
                    .iter()
                    .map(|x| {
                        (
                            x.lo,
                            x.hi,
                            &x.source,
                            &x.source,
                            if x.lo == 0 {
                                ["r6", "r4", "r3"]
                            } else {
                                ["r5", "r6", "r6"]
                            },
                        )
                    })
                    .collect::<Vec<_>>(),
            ),
            2 => put(
                &mut c,
                &name,
                replay
                    .cuts
                    .iter()
                    .map(|x| (x.lo, x.hi, &x.postopt, triples(&x.target), &x.outputs))
                    .collect::<Vec<_>>(),
            ),
            _ => put(
                &mut c,
                &name,
                replay
                    .cuts
                    .iter()
                    .map(|x| {
                        (
                            x.lo,
                            x.hi,
                            triples(&x.target),
                            triples(&x.binary),
                            &x.outputs,
                        )
                    })
                    .collect::<Vec<_>>(),
            ),
        };
        let proof = put(
            &mut c,
            &format!("p{n}"),
            Proof {
                format: "rivo.finite/1".into(),
                from: from.clone(),
                to: to.clone(),
                cuts: cuts.clone(),
                method: "exhaustive-u16/1".into(),
            },
        );
        relations.push(Relation {
            from,
            to,
            cuts,
            proof,
        })
    }
    let maps = put(
        &mut c,
        "maps",
        Maps {
            format: "trame.target-maps/1".into(),
            relations,
        },
    );
    let objective = raw(
        &mut c,
        "objective",
        include_bytes!("../../../../../examples/split.objective.trc").to_vec(),
    );
    let contract = raw(
        &mut c,
        "contract",
        include_bytes!("../../../../../examples/split.contract.trc").to_vec(),
    );
    let history = put(&mut c, "history", [&objective]);
    let review = put(&mut c, "review", "public-control");
    let tools = put(&mut c, "tools", "test-double");
    (
        Request {
            format: "trame.target-request/1".into(),
            run: "public-01".into(),
            objective,
            history,
            contract,
            review,
            model,
            tools,
            plan,
            package,
            maps,
            stages,
            evidence: vec![],
        },
        c,
    )
}
#[test]
fn three_profiles_no_publication() {
    for i in [0, 2, 3] {
        let (req, c) = contract(&public().regions[i]);
        let b = wire::to_vec(&req).unwrap();
        let (v, mut objects) = decide(&b, &c, b"development").unwrap();
        formal::replay_verdict(&v, &b, b"development", &c, &objects).unwrap();
        let mut verdict = inspect_verdict(&v, &b, b"development", &objects).unwrap();
        assert_eq!(verdict.reports.len(), 7, "{verdict:?}");
        assert_eq!(verdict.status, "unresolved");
        assert!(verdict.released.is_none());
        assert!(inspect_verdict(&v, &b, b"forged", &objects).is_err());
        verdict.status = "eligible".into();
        assert!(
            inspect_verdict(
                &wire::to_vec(&verdict).unwrap(),
                &b,
                b"development",
                &objects
            )
            .is_err()
        );
        objects.get_mut("binary.report.trc").unwrap().push(0);
        assert!(inspect_verdict(&v, &b, b"development", &objects).is_err());
    }
}
#[test]
fn rebinding_cannot_authorize_model_or_evidence() {
    let (mut req, mut c) = contract(&public().regions[1]);
    let stale = req.model.clone();
    req.model = put(&mut c, "model", "rivo.rv64i-v20260120/2");
    assert_eq!(
        check_request(&wire::to_vec(&req).unwrap(), &c)
            .unwrap_err()
            .status,
        "unresolved"
    );
    req.model = put(&mut c, "model", Profile::Rv.model());
    assert_eq!(req.model, stale);
    req.stages.swap(0, 1);
    assert_eq!(
        check_request(&wire::to_vec(&req).unwrap(), &c)
            .unwrap_err()
            .code,
        "stages"
    );
    req.stages.swap(0, 1);
    let mut maps: Maps = wire::from_slice(&c["maps"]).unwrap();
    let mut proof: Proof = wire::from_slice(&c["p3"]).unwrap();
    let t = String::from_utf8(c["c3"].clone())
        .unwrap()
        .replacen("code 0 next", "code 0 jump", 1);
    proof.cuts = raw(&mut c, "c3", t.into_bytes());
    maps.relations[3].cuts = proof.cuts.clone();
    maps.relations[3].proof = put(&mut c, "p3", proof);
    req.maps = put(&mut c, "maps", maps);
    let err = check_request(&wire::to_vec(&req).unwrap(), &c).unwrap_err();
    assert_eq!(err.code, "path");
    assert!(err.detail.contains("input 0 pc 0 event 0"));
    c.get_mut("code.bin").unwrap()[0] ^= 1;
    assert_eq!(
        check_request(&wire::to_vec(&req).unwrap(), &c)
            .unwrap_err()
            .code,
        "artifact"
    )
}
