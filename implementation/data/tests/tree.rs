use serde::{Deserialize, Serialize};
use trame_data::{Value, from_value, to_value, value};
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
struct Row {
    id: String,
    count: u8,
    tags: Vec<Option<u32>>,
}
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug)]
enum Item {
    Empty,
    New(String),
    Tuple(u8, bool),
    Named { v: u32 },
}
#[test]
fn nested_record() {
    let r = Row {
        id: "r".into(),
        count: 3,
        tags: vec![None, Some(12)],
    };
    let mut m = value!({"count":3,"id":r.id,"tags":[null,12]});
    assert_eq!(to_value(&r).unwrap(), m);
    assert_eq!(from_value::<Row>(m.clone()).unwrap(), r);
    m["count"] = value!(256);
    assert!(from_value::<Row>(m).is_err());
    assert!(from_value::<Row>(value!(["r", 3, [null, 12]])).is_err());
}
#[test]
fn tagged_variants() {
    let a = vec![
        Item::Empty,
        Item::New("name".into()),
        Item::Tuple(3, true),
        Item::Named { v: 17 },
    ];
    assert_eq!(from_value::<Vec<Item>>(to_value(&a).unwrap()).unwrap(), a);
    assert!(from_value::<Item>(value!({"Empty":null})).is_err());
}
#[test]
fn bounded_numbers_and_arity() {
    assert!(to_value(-1).is_err());
    assert!(to_value(1.0f64).is_err());
    assert!(to_value(u128::MAX).is_err());
    assert_eq!(to_value(u64::MAX).unwrap().as_u64(), Some(u64::MAX));
    assert!(from_value::<[u8; 2]>(value!([1, 2, 3])).is_err());
    assert!(from_value::<u8>(value!("1")).is_err());
    assert!(from_value::<f64>(value!(1)).is_err());
}
#[test]
fn pointer_paths_and_order() {
    let mut v = value!({"z":[{"a/b~":32}],"a":true});
    assert_eq!(v.pointer("/z/0/a~1b~0"), Some(&value!(32)));
    assert!(v.pointer("/z/00").is_none());
    assert!(v.pointer("/z/0/a~1b~").is_none());
    assert_eq!(v.as_object().unwrap().keys().next().unwrap(), "a");
    v["z"][0]["a/b~"] = Value::Null;
    assert!(v["z"][0]["a/b~"].is_null());
}
