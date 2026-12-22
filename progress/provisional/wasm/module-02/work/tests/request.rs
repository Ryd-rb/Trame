use trame_wasm::request::Request;
use trame_wire::compact;
mod support;
#[test]
fn request_binds_all_seams_without_m1_substitution() {
    let (c, reg, request) = support::private_fixture();
    let refs = c.references().unwrap();
    request.bind(&c, &reg).unwrap();
    let raw = compact::to_vec(&request).unwrap();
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
    let mut value = compact::to_value(&request).unwrap();
    value["stages"][0]
        .as_object_mut()
        .unwrap()
        .remove("exclusion");
    assert!(Request::parse(&compact::to_vec(&value).unwrap()).is_err());
    assert!(Request::parse(b"!1 (format trame.web-request/1 format um.request/1)").is_err());
    assert!(request.bind(&c, &reg[..reg.len() - 1]).is_err());
    let mut changed = raw.clone();
    changed.push(b'!');
    assert!(Request::parse(&changed).is_err());
}
