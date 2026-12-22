//! Independent keys and observations here are deterministic synthetic controls.
//! Never provision these keys, identities or data as operational trust anchors.
use ring::signature::{Ed25519KeyPair, KeyPair};
use trame_approval::*;
use trame_package::{Artifact, Mode};
fn artifact(name: &str) -> Artifact {
    Artifact::from_bytes(name, name.as_bytes()).unwrap()
}
fn sample() -> Subject {
    Subject {
        head: Head {
            run: "sample".into(),
            destination: "local-only".into(),
            epoch: 3,
            mode: Mode::Ordinary,
            revision: 1,
            objective: artifact("objective"),
            history: artifact("history"),
            contract: artifact("contract"),
            policy: artifact("policy"),
            model: artifact("model"),
            tools: artifact("tools"),
            checker: artifact("checker"),
            environment: artifact("environment"),
        },
        request: artifact("request"),
        verdict: artifact("verdict"),
        subject: artifact("binary"),
        provenance: artifact("provenance"),
        replay: artifact("replay"),
        trial: None,
        admission: artifact("admission"),
        manifest: artifact("manifest"),
    }
}
fn control(s: &Subject) -> Trial {
    let stop = |n: &str, status: &str| Control {
        commitment: artifact(n).sha256,
        disposition: status.into(),
        synthesized: false,
        published: false,
    };
    Trial {
        format: "trame.trial/1".into(),
        run: s.head.run.clone(),
        request: s.request.clone(),
        verdict: s.verdict.clone(),
        subject: s.subject.clone(),
        isolated: true,
        score_commitment: artifact("hidden").sha256,
        inputs: 65536,
        agreed: true,
        ambiguity: stop("ambiguous", "ask_human"),
        contradiction: stop("conflict", "stop"),
    }
}
const ROLES: [Role; 7] = [
    Role::Intake,
    Role::Meaning,
    Role::Challenger,
    Role::Checker,
    Role::Replay,
    Role::Publisher,
    Role::Scorer,
];
fn key(i: usize) -> Ed25519KeyPair {
    Ed25519KeyPair::from_seed_unchecked(&[i as u8 + 1; 32]).unwrap()
}
fn config() -> Configuration {
    Configuration {
        format: "trame.authorities/1".into(),
        domain: Domain::Development,
        workers: vec!["author".into(), "critic".into(), "builder".into()],
        principals: ROLES
            .iter()
            .enumerate()
            .map(|(i, &role)| Principal {
                role,
                actor: format!("service-{i}"),
                public: key(i).public_key().as_ref().try_into().unwrap(),
            })
            .collect(),
    }
}
fn install(c: &Configuration) -> Result<Installed> {
    let raw = trame_wire::compact::to_vec(c).unwrap();
    Installed::new(
        Domain::Development,
        &Artifact::from_bytes("authorities", &raw).unwrap(),
        &raw,
    )
}
fn approvals(a: &Installed, s: &Subject) -> Approvals {
    let mut signatures = vec![];
    for (i, &role) in ROLES.iter().enumerate() {
        if role == Role::Scorer && s.head.mode == Mode::Ordinary {
            continue;
        }
        let bytes = a.message(role, s).unwrap();
        signatures.push(Signature {
            actor: format!("service-{i}"),
            role,
            signature: key(i).sign(&bytes).as_ref().to_vec(),
        });
    }
    Approvals {
        format: "trame.approvals/1".into(),
        subject: s.clone(),
        signatures,
    }
}
fn raw<T: serde::Serialize>(x: &T) -> Vec<u8> {
    trame_wire::compact::to_vec(x).unwrap()
}
#[test]
fn current_exact_bindings_and_external_approvals_only() {
    let a = install(&config()).unwrap();
    let s = sample();
    let records = raw(&approvals(&a, &s));
    let permit = a.check(Some(&s.head), &s, Some(&records), None).unwrap();
    assert_eq!(permit.subject(), &s);
    assert_eq!(permit.domain(), Domain::Development);
    assert!(matches!(
        a.check(None, &s, Some(&records), None),
        Err(Error::Missing(_))
    ));
    assert!(matches!(
        a.check(Some(&s.head), &s, None, None),
        Err(Error::Missing(_))
    ));
    let mut different = s.clone();
    different.subject = Artifact::from_bytes("binary", b"new").unwrap();
    assert!(
        a.check(Some(&s.head), &different, Some(&records), None)
            .is_err()
    );
    let mut forged = approvals(&a, &s);
    forged.subject = different.clone();
    assert!(
        a.check(Some(&s.head), &different, Some(&raw(&forged)), None)
            .is_err()
    );
    for i in 0..6 {
        let mut bad = approvals(&a, &s);
        let sig = bad.signatures.remove(i);
        assert!(matches!(
            a.check(Some(&s.head), &s, Some(&raw(&bad)), None),
            Err(Error::Missing(_))
        ));
        bad.signatures.push(sig.clone());
        bad.signatures.push(sig);
        assert!(matches!(
            a.check(Some(&s.head), &s, Some(&raw(&bad)), None),
            Err(Error::Invalid(_))
        ));
    }
}
#[test]
fn stale_policy_semantics_epoch_or_revision_invalidates_previous_decision() {
    let a = install(&config()).unwrap();
    let s = sample();
    let records = raw(&approvals(&a, &s));
    for n in 0..12 {
        let mut head = s.head.clone();
        let other = |name| Artifact::from_bytes(name, b"different").unwrap();
        match n {
            0 => head.policy = other("policy"),
            1 => head.model = other("model"),
            2 => head.tools = other("tools"),
            3 => head.checker = other("checker"),
            4 => head.environment = other("environment"),
            5 => head.epoch += 1,
            6 => head.destination = "elsewhere".into(),
            7 => head.revision += 1,
            8 => head.contract = other("contract"),
            9 => head.history = other("history"),
            10 => head.objective = other("objective"),
            _ => head.mode = Mode::Trial,
        }
        assert!(matches!(
            a.check(Some(&head), &s, Some(&records), None),
            Err(Error::Stale(_))
        ));
    }
    let mut roster = config();
    roster.workers.push("optimizer".into());
    let a2 = install(&roster).unwrap();
    assert!(a2.check(Some(&s.head), &s, Some(&records), None).is_err());
}
#[test]
fn no_worker_principal_overlap_or_repeated_credentials() {
    let mut c = config();
    c.principals[0].actor = "builder".into();
    assert!(install(&c).is_err());
    let mut c = config();
    c.principals[4].public = c.principals[1].public;
    assert!(install(&c).is_err());
    let mut c = config();
    c.principals[3].role = Role::Intake;
    assert!(install(&c).is_err());
    let mut c = config();
    c.principals.remove(2);
    assert!(matches!(install(&c), Err(Error::Missing(_))));
    let r = raw(&config());
    assert!(
        Installed::new(
            Domain::Operational,
            &Artifact::from_bytes("authorities", &r).unwrap(),
            &r
        )
        .is_err()
    );
    assert!(Installed::new(Domain::Development, &artifact("authorities"), &r).is_err());
}
#[test]
fn independent_score_and_both_stops_cannot_be_voted_away() {
    let a = install(&config()).unwrap();
    let mut s = sample();
    let t = control(&s);
    assert!(
        a.check(
            Some(&s.head),
            &s,
            Some(&raw(&approvals(&a, &s))),
            Some(&raw(&t))
        )
        .is_err()
    );
    s.head.mode = Mode::Trial;
    for n in 0..11 {
        let mut t = t.clone();
        match n {
            0 => (),
            1 => t.isolated = false,
            2 => t.agreed = false,
            3 => t.inputs -= 1,
            4 => t.ambiguity.published = true,
            5 => t.contradiction.synthesized = true,
            6 => t.ambiguity.disposition = "stop".into(),
            7 => t.contradiction.disposition = "ask_human".into(),
            8 => t.score_commitment = t.ambiguity.commitment.clone(),
            9 => t.run = "previous".into(),
            _ => t.subject = Artifact::from_bytes("binary", b"other").unwrap(),
        }
        let bytes = raw(&t);
        s.trial = Some(Artifact::from_bytes("trial", &bytes).unwrap());
        // Even fresh signatures from all fixture actors cannot authorize
        // missing or failed control evidence.
        let mut decision = approvals(&a, &s);
        let records = raw(&decision);
        assert_eq!(
            a.check(Some(&s.head), &s, Some(&records), Some(&bytes))
                .is_ok(),
            n == 0
        );
        if n == 0 {
            assert!(matches!(
                a.check(Some(&s.head), &s, Some(&records), None),
                Err(Error::Missing(_))
            ));
            decision.signatures.pop();
            assert!(matches!(
                a.check(Some(&s.head), &s, Some(&raw(&decision)), Some(&bytes)),
                Err(Error::Missing(_))
            ));
        }
    }
}
#[test]
fn byte_identity_and_closed_shapes_precede_signature_credit() {
    let a = install(&config()).unwrap();
    let s = sample();
    let mut r = approvals(&a, &s);
    r.signatures[0].actor = "builder".into();
    assert!(a.check(Some(&s.head), &s, Some(&raw(&r)), None).is_err());
    let mut record = trame_wire::compact::to_value(approvals(&a, &s)).unwrap();
    record["subject"].as_object_mut().unwrap().remove("trial");
    assert!(
        a.check(Some(&s.head), &s, Some(&raw(&record)), None)
            .is_err()
    );
    record["subject"]["trial"] = trame_wire::compact::Value::Null;
    record["authorized"] = trame_wire::compact::value!(true);
    assert!(
        a.check(Some(&s.head), &s, Some(&raw(&record)), None)
            .is_err()
    );
    let mut r = approvals(&a, &s);
    r.signatures[1].signature[5] ^= 1;
    assert!(a.check(Some(&s.head), &s, Some(&raw(&r)), None).is_err());
}

#[test]
fn exact_compact_signing_messages_and_closed_authority_records() {
    let a = install(&config()).unwrap();
    let s = sample();
    let original = approvals(&a, &s);
    for (i, sig) in original.signatures.iter().enumerate() {
        let bytes = a.message(sig.role, &s).unwrap();
        assert!(bytes.starts_with(b"!1 ("));
        let doc = trame_wire::parse_attachment(&bytes).unwrap();
        assert_eq!(trame_wire::compact::to_vec(&doc).unwrap(), bytes);
        let mut modified = bytes.clone();
        modified.push(b' ');
        // Even meaning-preserving changes require the installed signing message.
        let mut bad = original.clone();
        bad.signatures[i].signature = key(i).sign(&modified).as_ref().to_vec();
        assert!(a.check(Some(&s.head), &s, Some(&raw(&bad)), None).is_err());
    }
    let raw = raw(&original);
    assert!(raw.starts_with(b"!1 ("));
    let mut extra = raw.clone();
    extra.extend_from_slice(b" !1 ()");
    let mut duplicate = br"!1 ('\u{66}ormat' trame.approvals/1 ".to_vec();
    duplicate.extend_from_slice(&raw[4..]);
    for bad in [
        extra.as_slice(),
        duplicate.as_slice(),
        br#"{"format":"trame.approvals/1"}"#,
    ] {
        assert!(a.check(Some(&s.head), &s, Some(bad), None).is_err());
    }
}
