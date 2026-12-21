//! Public, synthetic record-shape counterexamples at the package boundary.
#[test]
fn challenge_log_requires_named_records() {
    let v = br#"[["critic","/input","proof","all","checked"]]"#;
    assert!(
        trame_wire::parse_challenges(v).is_err(),
        "wire accepted an array as a Challenge object"
    );
}
#[test]
fn closed_records_cannot_be_positional_arrays() {
    let v = br#"[["critic","/input","proof","all","checked"]]"#;
    assert!(trame_package::closed::<Vec<trame_wire::Challenge>>(v).is_err());
}
