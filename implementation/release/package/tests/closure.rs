use std::collections::BTreeMap;
use std::fs;
use tempfile::tempdir;
use trame_package::result::*;
use trame_package::*;
use trame_wire::compact::{Value as RecordValue, value};
type Data = BTreeMap<String, Vec<u8>>;
fn r(name: &str, bytes: &[u8]) -> Artifact {
    Artifact::from_bytes(name, bytes).unwrap()
}

// A deliberately tiny synthetic metadata format. Live deployment must use
// its installed typed resolver and authority, never the test grammar here.
struct TestSchema;
impl Dependencies for TestSchema {
    fn children(&self, parent: &Artifact, bytes: &[u8]) -> Result<Vec<Artifact>> {
        match parent.name.as_str() {
            "request" | "verdict" | "provenance" | "replay" => closed(bytes),
            "binary" | "policy" | "trial" | "model" | "checker" if !bytes.is_empty() => Ok(vec![]),
            _ => Err(Error::Invalid("unknown role or empty terminal")),
        }
    }
}
fn subjects(trial: bool) -> Data {
    let mut m = Data::new();
    m.insert("binary".into(), b"opaque private executable".to_vec());
    m.insert(
        "policy".into(),
        b"install locally and check revocation".to_vec(),
    );
    // Distinct roles may share bytes.
    m.insert("model".into(), b"synthetic component".to_vec());
    m.insert("checker".into(), m["model"].clone());
    m.insert(
        "request".into(),
        trame_wire::compact::to_vec(&[r("binary", &m["binary"]), r("model", &m["model"])]).unwrap(),
    );
    m.insert(
        "verdict".into(),
        trame_wire::compact::to_vec(&[r("checker", &m["checker"]), r("request", &m["request"])])
            .unwrap(),
    );
    m.insert("provenance".into(), b"!1 []".to_vec());
    m.insert("replay".into(), b"!1 []".to_vec());
    if trial {
        m.insert("trial".into(), b"redacted commitments".to_vec());
    }
    let a = Admission {
        format: "trame.admission/1".into(),
        run: "run-42".into(),
        profile: "um16".into(),
        request: r("request", &m["request"]),
        verdict: r("verdict", &m["verdict"]),
        subject: r("binary", &m["binary"]),
        policy: r("policy", &m["policy"]),
        provenance: r("provenance", &m["provenance"]),
        replay: r("replay", &m["replay"]),
        mode: if trial { Mode::Trial } else { Mode::Ordinary },
        trial: m.get("trial").map(|b| r("trial", b)),
    };
    m.insert("admission".into(), trame_wire::compact::to_vec(&a).unwrap());
    m
}
fn checked() -> Closure {
    Closure::assemble(subjects(false), &TestSchema).unwrap()
}
fn objects(c: &Closure) -> Data {
    c.values().map(|(s, b)| (s.into(), b.into())).collect()
}
fn change(raw: &[u8], edit: impl FnOnce(&mut RecordValue)) -> Vec<u8> {
    let mut v: RecordValue = trame_wire::compact::from_slice(raw).unwrap();
    edit(&mut v);
    trame_wire::compact::to_vec(&v).unwrap()
}

#[test]
fn manifest_capacity_is_inclusive_and_distinct_from_a_sealed_length() {
    let c = checked();
    let t = tempdir().unwrap();
    let dir = t.path().join("package");
    c.stage_private(&dir).unwrap();
    let file = dir.join("manifest.trc");
    let mut raw = c.raw().to_vec();
    raw.resize(4 * 1024 * 1024, b' ');
    fs::write(&file, &raw).unwrap();
    let loaded = Closure::from_directory(&dir, &TestSchema).unwrap();
    assert_eq!(loaded.raw(), raw);
    assert_eq!(loaded.manifest(), c.manifest());
    assert_eq!(loaded.reference(), &r("manifest", &raw));
    assert_ne!(loaded.reference(), c.reference());

    raw.push(b' ');
    fs::write(&file, &raw).unwrap();
    assert!(matches!(
        Closure::from_directory(&dir, &TestSchema),
        Err(Error::Unresolved(_))
    ));
    assert!(matches!(
        Closure::check(raw, objects(&c), &TestSchema),
        Err(Error::Unresolved(_))
    ));

    fs::write(&file, c.raw()).unwrap();
    let sealed = c.binding("binary").unwrap();
    let object = dir.join("objects").join(&sealed.sha256);
    let mut longer = c.get("binary").unwrap().to_vec();
    longer.push(0);
    fs::write(&object, &longer).unwrap();
    assert!(matches!(
        Closure::from_directory(&dir, &TestSchema),
        Err(Error::Invalid(_))
    ));
    let mut blobs = objects(&c);
    blobs.insert(sealed.sha256.clone(), longer);
    assert!(matches!(
        Closure::check(c.raw().to_vec(), blobs, &TestSchema),
        Err(Error::Invalid(_))
    ));
}

#[test]
fn same_blob_distinct_roles_and_exact_copies() {
    for trial in [false, true] {
        let c = Closure::assemble(subjects(trial), &TestSchema).unwrap();
        assert_eq!(c.roles().count(), c.values().count() + 2);
        assert_eq!(
            c.binding("checker").unwrap().sha256,
            c.binding("model").unwrap().sha256
        );
        assert_ne!(c.binding("checker").unwrap(), c.binding("model").unwrap());
        assert_eq!(c.admission().trial.is_some(), trial);
        let mut reencoded = c.raw().to_vec();
        reencoded.push(b' ');
        let second = Closure::check(reencoded, objects(&c), &TestSchema).unwrap();
        assert_eq!(second.manifest(), c.manifest());
        assert_ne!(second.reference(), c.reference());
        assert!(second.binding("missing").is_err());
    }
}

#[test]
fn digest_correct_surplus_objects_and_unreachable_aliases_are_invalid() {
    let c = checked();
    let mut map = subjects(false);
    map.insert("unknown".into(), map["policy"].clone());
    assert!(Closure::assemble(map, &TestSchema).is_err());
    let mut blobs = objects(&c);
    let s = r("extra", b"EXTRA");
    let mut m = c.manifest().clone();
    blobs.insert(s.sha256.clone(), b"EXTRA".to_vec());
    m.objects.push((s.sha256, s.bytes));
    m.objects.sort();
    assert!(matches!(
        Closure::check(trame_wire::compact::to_vec(&m).unwrap(), blobs, &TestSchema),
        Err(Error::Invalid("surplus object"))
    ));
    let mut blobs = objects(&c);
    let key = &c.binding("binary").unwrap().sha256;
    blobs.get_mut(key).unwrap()[0] ^= 1;
    assert!(Closure::check(c.raw().to_vec(), blobs, &TestSchema).is_err());
    let mut blobs = objects(&c);
    blobs.remove(key);
    assert!(Closure::check(c.raw().to_vec(), blobs, &TestSchema).is_err());
}

#[test]
fn closed_ports_scope_order_and_identity() {
    let c = checked();
    let deny = |edit: fn(&mut RecordValue)| {
        assert!(Closure::check(change(c.raw(), edit), objects(&c), &TestSchema).is_err())
    };
    deny(|x| x["extra"] = value!(true));
    deny(|x| x["run"] = value!("another"));
    deny(|x| x["profile"] = value!("web-app"));
    deny(|x| x["request"]["name"] = value!("policy"));
    deny(|x| x["subject"]["bytes"] = value!(42));
    deny(|x| x["verdict"]["sha256"] = value!("0".repeat(64)));
    deny(|x| x["objects"].as_array_mut().unwrap().reverse());
    deny(|x| x["objects"][1] = x["objects"][0].clone());
    deny(|x| x["objects"][0][0] = value!("../other"));
    deny(|x| x["objects"][0][1] = value!(2147483648_u32));
    deny(|x| x["objects"][0][0] = value!("A".repeat(64)));
    let mut prefix = b"!1 (run run-42 ".to_vec();
    assert!(c.raw().starts_with(b"!1 ("));
    prefix.extend_from_slice(&c.raw()[4..]);
    assert!(Manifest::parse(&prefix).is_err());
    let a = c.get("admission").unwrap();
    assert!(
        Admission::parse(&change(a, |v| {
            v.as_object_mut().unwrap().remove("trial");
        }))
        .is_err()
    );
    assert!(Admission::parse(&change(a, |v| v["mode"] = value!("trial"))).is_err());
    assert!(Admission::parse(&change(a, |v| v["trial"] = value!(r("trial", b"score")))).is_err());
    assert!(Admission::parse(&change(a, |v| v["mode"] = value!("example"))).is_err());
}

struct Adversarial(Artifact);
impl Dependencies for Adversarial {
    fn children(&self, parent: &Artifact, bytes: &[u8]) -> Result<Vec<Artifact>> {
        let mut v = TestSchema.children(parent, bytes)?;
        if parent.name == "request" {
            v.push(self.0.clone())
        }
        Ok(v)
    }
}
#[test]
fn typed_traversal_blocks_cycles_conflicts_and_unvalidated_unknown_roles() {
    let c = checked();
    for a in [
        c.binding("request").unwrap().clone(),
        c.binding("admission").unwrap().clone(),
        r("model", c.get("verdict").unwrap()),
        r("unknown", c.get("binary").unwrap()),
        r("manifest", c.raw()),
        r("other", b"missing"),
    ] {
        assert!(Closure::check(c.raw().to_vec(), objects(&c), &Adversarial(a)).is_err());
    }
}

#[test]
fn private_directory_recheck_no_replace_no_surplus_and_no_reopen_after_copy() {
    let t = tempdir().unwrap();
    let path = t.path().join("staging");
    let c = checked();
    c.stage_private(&path).unwrap();
    assert!(c.stage_private(&path).is_err());
    let load = || Closure::from_directory(&path, &TestSchema);
    let verified = load().unwrap();
    assert_eq!(verified.reference(), c.reference());
    let name = path
        .join("objects")
        .join(&c.binding("binary").unwrap().sha256);
    fs::write(&name, b"altered").unwrap();
    assert!(load().is_err());
    assert_eq!(
        verified.get("binary").unwrap(),
        b"opaque private executable"
    );
    fs::write(&name, c.get("binary").unwrap()).unwrap();
    let other = path.join("objects/extra");
    fs::write(&other, b"extra").unwrap();
    assert!(load().is_err());
    fs::remove_file(other).unwrap();
    fs::write(path.join("extra"), b"extra").unwrap();
    assert!(load().is_err());
    let path2 = t.path().join("next");
    c.stage_private(&path2).unwrap();
    let leaf = path2
        .join("objects")
        .join(&c.binding("binary").unwrap().sha256);
    fs::remove_file(&leaf).unwrap();
    fs::create_dir(leaf).unwrap();
    assert!(Closure::from_directory(&path2, &TestSchema).is_err());
}

#[test]
fn result_exit_codes_shape_and_numeric_boundaries() {
    assert_eq!(parse_k("0").unwrap(), 0);
    assert_eq!(parse_k("65535").unwrap(), u16::MAX);
    for s in [
        "", "000", "01", "65536", "1e3", " 5", "+1", "-1", "12.0", "9\n", "1 ", "１２",
    ] {
        assert!(parse_k(s).is_err());
    }
    for cmd in [
        Command::Build,
        Command::Replay,
        Command::Run,
        Command::Explain,
        Command::Analyze,
    ] {
        let value = match cmd {
            Command::Run => Value::Observation(Observation {
                result: [1, 2, 3],
                ticks: 64,
            }),
            Command::Build => Value::Artifact(r("manifest", b"doc")),
            Command::Replay => Value::Artifact(r("verdict", b"doc")),
            _ => Value::Artifact(r("report", b"doc")),
        };
        let ok = Outcome::success(cmd, "attempt", value).unwrap();
        let data = trame_wire::compact::to_vec(&ok).unwrap();
        assert_eq!(Outcome::parse(cmd, &data).unwrap(), ok);
        assert!(Outcome::parse(cmd, &change(&data, |x| x["exit"] = value!(4))).is_err());
        assert!(Outcome::parse(cmd, &change(&data, |x| x["diagnostics"] = value!([{}]))).is_err());
        assert!(
            Outcome::success(
                cmd,
                "attempt",
                Value::Artifact(r("binary", b"unauthorized"))
            )
            .is_err()
        );
    }
    for f in [
        Failure::AskHuman,
        Failure::Contradiction,
        Failure::Reject,
        Failure::Unresolved,
        Failure::Internal,
    ] {
        let why = Finding {
            code: "test.error".into(),
            detail: "no authority".into(),
            input: None,
            witness: None,
        };
        let out = Outcome::failure("attempt", f, vec![why]).unwrap();
        assert_eq!(out.exit(), f as u8);
        let v = trame_wire::compact::to_vec(&out).unwrap();
        assert!(
            Outcome::parse(
                Command::Build,
                &change(&v, |x| {
                    x["diagnostics"][0].as_object_mut().unwrap().remove("input");
                })
            )
            .is_err()
        );
        assert!(Outcome::failure("attempt", f, vec![]).is_err());
    }
}

#[test]
fn package_and_cli_have_no_legacy_path_or_record_fallback() {
    let c = checked();
    let t = tempdir().unwrap();
    let path = t.path().join("private");
    c.stage_private(&path).unwrap();
    assert!(c.raw().starts_with(b"!1 ("));
    let file = path.join("manifest.trc");
    assert_eq!(fs::read(&file).unwrap(), c.raw());
    let old = path.join("manifest.json");
    assert!(!old.exists());
    fs::write(&old, c.raw()).unwrap();
    assert!(Closure::from_directory(&path, &TestSchema).is_err());
    fs::remove_file(&file).unwrap();
    assert!(Closure::from_directory(&path, &TestSchema).is_err());
    let old_result=br#"{"format":"trame.result/1","run":"attempt","exit":0,"value":{"result":[0,0,0],"ticks":1},"diagnostics":[]}"#;
    assert!(Outcome::parse(Command::Run, old_result).is_err());
    let result=b"!1 (format trame.result/1 run attempt exit 0 value (result [0 0 0] ticks 1) diagnostics [])";
    assert!(Outcome::parse(Command::Run, result).is_ok());
    let shallow=b"!1 (format trame.result/1 run attempt exit 0 value (result [0 0 0] ticks 1 ticks 1) diagnostics [])";
    assert!(Outcome::parse(Command::Run, shallow).is_err());
    let deep = format!("!1 {}0{}", "[".repeat(129), "]".repeat(129));
    assert!(
        matches!(Manifest::parse(deep.as_bytes()),Err(Error::Transport(d)) if d.code=="transport.depth")
    );
}
