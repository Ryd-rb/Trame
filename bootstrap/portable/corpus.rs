//! Freeze only the public compiler test corpus. The executable never reads
//! a path, runs a subprocess or links a producer parser at run time.
use sha2::{Digest, Sha256};
use std::fmt::Write;
use trame_wire::compact::{self, Value};

const BATCH: &[u8] = include_bytes!("../rebuild/evidence/batch.trc");
const RECEIPT: &[u8] = include_bytes!("../rebuild/evidence/check.trc");

pub fn fixtures() -> String {
    let digest = |b: &[u8]| format!("{:x}", Sha256::digest(b));
    let receipt = compact::parse(RECEIPT).unwrap();
    let batch = compact::parse(BATCH).unwrap();
    let id = digest(BATCH);
    assert_eq!(
        id,
        "df837559766cd8592ee7770fe4741e4aaf333cfd6e6eb553231d18dde1540b3f"
    );
    assert_eq!(
        digest(RECEIPT),
        "e1227fea8175ececf875f142465bf0ce19ef101380a8bc78024ab0ce24de6006"
    );
    assert_eq!(receipt["batch"].as_str(), Some(id.as_str()));
    let mut text = format!("pub const BATCH_ID:&str={id:?};\npub const CORPUS:&[Case]=&[\n");
    let rows = batch["products"].as_array().unwrap();
    assert_eq!(rows.len(), 18);
    for row in rows {
        let fields = row.as_array().unwrap();
        assert_eq!(fields.len(), 5);
        let src = fields[0].as_str().unwrap();
        assert!(src.is_ascii());
        let tuple = &fields[1..4]
            .iter()
            .map(|v| v.as_u64().unwrap())
            .collect::<Vec<_>>();
        let image = match &fields[4] {
            Value::Null => "None".to_owned(),
            Value::String(hex) => {
                assert!(hex.is_ascii() && hex.len().is_multiple_of(2));
                let bytes = (0..hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                    .collect::<Vec<_>>();
                format!("Some(&{bytes:?})")
            }
            _ => panic!("pinned image field"),
        };
        writeln!(
            text,
            "Case{{src:b{src:?},status:{},position:{},ticks:{},image:{image}}},",
            tuple[0], tuple[1], tuple[2]
        )
        .unwrap();
    }
    text.push_str("];\n");
    text
}
