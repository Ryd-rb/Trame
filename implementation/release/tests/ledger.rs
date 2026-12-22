mod tools;
use trame_release::ledgers::{Error, verify};
use trame_wire::compact::value;
use trame_wire::{Kind, ParsedRecord, parse_attachment, parse_record};
fn contract(offset: u16) -> ParsedRecord {
    let record = value!({"format":"um.contract/1","profile":"UM16","revision":1,"objective":"synthetic","input":"u16","outputs":[["if",["lt","k",214],"k",offset],["if",["lt","k",214],29,31],3],"maxTicks":64,"effects":[]});
    parse_record(
        Kind::Contract,
        &trame_wire::compact::to_vec(&record).unwrap(),
    )
    .unwrap()
}
#[test]
fn isolated_inventory_proves_all_identity_stages_and_refuses_substitution() {
    let checker = tools::inventory();
    let tmp = tempfile::tempdir().unwrap();
    let c = contract(227);
    let alternative = contract(226);
    // Two conditional outputs and one constant need the separate bounded repair.
    let failed = trame_synthesis::synthesize(&c, &[]).err().unwrap();
    assert_eq!(failed.code, "synthesis.unsupported");
    let repaired = trame_synthesis::repair::partition(&c).unwrap();
    let candidate = trame_synthesis::preflight(&c, &repaired, &[]).unwrap();
    let check = |contract, independent| {
        verify(
            &checker,
            tmp.path(),
            "private",
            contract,
            independent,
            &candidate,
        )
    };
    let a = check(&c, &c).unwrap();
    assert_eq!(a.checker(), checker.digest());
    assert_eq!(a.results().len(), 5);
    assert_eq!(a.stages().len(), 7);
    for r in a.results() {
        assert_eq!((r.inputs, r.paths), (65536, 2));
        r.replay.verify(candidate.stream()).unwrap();
    }
    let parsed = parse_attachment(a.report()).unwrap();
    assert_eq!(parsed["evidence"].as_array().unwrap().len(), 5);
    assert!(matches!(check(&alternative, &c), Err(Error::Invalid(_))));
    assert!(
        matches!(check(&c,&alternative),Err(Error::Rejected(reason)) if reason.contains("214"))
    );
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 0);
}
