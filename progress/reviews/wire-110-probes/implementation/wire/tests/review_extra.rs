use trame_wire::{compact, parse_record, Kind};
use compact::{value, Value};

#[test]
fn review_scalar_identity_and_normalization() {
    let input = "!1 ('é' 1 'é' 2 '\\u{1F600}' 3)";
    let v = compact::parse(input.as_bytes()).unwrap();
    assert_eq!(v.as_object().unwrap().len(), 3);
    assert_eq!(v["😀"], 3);
    assert!(compact::parse("!1 ('😀' 0 '\\u{1f600}' 1)".as_bytes()).is_err());
    assert_eq!(compact::parse(b"!1 [true false null + - ~]").unwrap(), value!(["true","false","null",true,false,null]));
    let a = compact::encode(&value!({"𐀀":1,"\u{e000}":2,"a":3})).unwrap();
    assert_eq!(String::from_utf8(a).unwrap(), "!1 (a 3 '' 2 '𐀀' 1)");
}

#[test]
fn review_typed_boundaries_and_mandatory_nulls() {
    assert!(compact::from_value::<(u8,u8)>(value!({"0":1,"1":2})).is_err());
    assert!(compact::from_value::<Vec<u8>>(value!({"0":1})).is_err());
    assert!(compact::from_value::<bool>(Value::Number(1)).is_err());
    for input in [
        "!1 (format um.objective/1 id test origin human text ok)",
        "!1 (format um.objective/1 id test parent [] origin human text ok)",
        "!1 (format um.objective/1 id test parent ~ origin human text ok extra ~)",
    ] { assert!(parse_record(Kind::Objective,input.as_bytes()).is_err()); }
    let input=b"!1  (text 'ok' origin human parent ~ id test format um.objective/1)\r\n";
    assert_eq!(parse_record(Kind::Objective,input).unwrap().raw_bytes(),input);
}

#[test]
fn review_um16_rejections_remain_semantic() {
    for input in [
        "!u1\nret 16 0 0\n", "!u1\nret 0 0 0\njmp 1\n", "!u1\nret 0 0 0\nconst 0 0\n",
        "!u1\nunknown 0 0 0\nret 0 0 0\n", "!u1\nconst 0 65536\nret 0 0 0\n", "!u1\nshr 0 0 16\nret 0 0 0\n",
        "!u1\nmov 0 0 0\nret 0 0 0\n", "!u1\nret 0 0\n", "!u1\nret 0 0 0\u{a0}\n",
    ] { assert!(parse_record(Kind::Program,input.as_bytes()).is_err(),"{input:?}"); }
}
