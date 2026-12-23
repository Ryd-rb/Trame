//! Independent, bounded replay of one pinned public rebuild observation.
//! No producer library is a dependency of this crate.
#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};
use std::io::{self, Read, Write};
use std::process::ExitCode;
use trame_bootstrap_audit::{Product, Status, audit};
use trame_checker_core::{
    Diagnostic, Result, Status as Verdict,
    compact::{Value, encode, parse_with_limit},
};

const LIMIT: usize = 16 * 1024;
// A given checker accepts exactly one observation. The input cannot
// choose the profile, the pins or the producer identity.
#[cfg(not(feature = "borrowed-words"))]
const BATCH: &[u8] = include_bytes!("../../evidence/batch.trc");
#[cfg(feature = "borrowed-words")]
const BATCH: &[u8] = include_bytes!("../../evidence/borrowed-words/batch.trc");
const PINS: &[u8] = include_bytes!("../../inputs.tsv");
const ONE: &[u8] = b"!u1\nconst 0 1\nret 0 0 0";
const TWO: &[u8] = b"!u1\nconst 0 2\nret 0 0 0";
const COUNT: usize = 18;

fn error(status: Verdict, code: &'static str, detail: impl Into<String>) -> Diagnostic {
    Diagnostic {
        status,
        code,
        detail: detail.into(),
        input: None,
    }
}
fn require(valid: bool, code: &'static str) -> Result<()> {
    if valid {
        Ok(())
    } else {
        Err(error(Verdict::Reject, code, "unmatched observation"))
    }
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn hex(s: &str) -> Result<Vec<u8>> {
    require(
        s.len() <= 528
            && s.len().is_multiple_of(2)
            && s.bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f')),
        "batch.hex",
    )?;
    Ok(s.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| {
            let nibble = |c| if c <= b'9' { c - b'0' } else { c - b'a' + 10 };
            nibble(p[0]) * 16 + nibble(p[1])
        })
        .collect())
}
struct Row<'a> {
    source: &'a [u8],
    bytes: Option<Vec<u8>>,
}
fn decode(row: &Value) -> Result<Row<'_>> {
    let [source, status, position, ticks, image] = row.array()? else {
        return Err(error(Verdict::Reject, "batch.row", "five fields required"));
    };
    let source = source.string()?.as_bytes();
    require(source.len() <= 1024, "batch.source")?;
    let status = status.uint(10)?;
    let position = position.uint(1024)?;
    require(ticks.uint(250000)? > 0, "batch.clock")?;
    let bytes = if status == 0 {
        let raw = hex(image.string()?)?;
        require(position == raw.len() as u64, "batch.length")?;
        Some(raw)
    } else {
        require(
            matches!(status, 1..=7 | 10) && *image == Value::Null,
            "batch.disposition",
        )?;
        None
    };
    Ok(Row { source, bytes })
}
fn checked(row: &Row<'_>, number: usize) -> Result<Vec<u8>> {
    let report = audit(
        row.source,
        row.bytes
            .as_deref()
            .map_or(Product::Rejected, Product::Image),
    );
    if report.status != Status::Pass {
        let status = if report.status == Status::Unresolved {
            Verdict::Unresolved
        } else {
            Verdict::Reject
        };
        return Err(error(
            status,
            "batch.audit",
            format!("case {number} {} {:?}", report.code, report.witness),
        ));
    }
    require(
        report.inputs == if row.bytes.is_some() { 65536 } else { 0 },
        "batch.coverage",
    )?;
    Ok(report.to_compact())
}

fn parts(raw: &[u8]) -> Result<Value> {
    let value = parse_with_limit(raw, LIMIT)?;
    require(encode(&value)? == raw, "batch.canonical")?;
    let m = value.fields(&[
        "format",
        "scope",
        "pins",
        "sources",
        "rust",
        "linkTicks",
        "accepted",
        "products",
    ])?;
    require(
        m["format"].string()? == "trame.compiler-rebuild/1"
            && m["scope"].string()? == "closed-development-modules",
        "batch.version",
    )?;
    require(m["pins"].string()? == digest(PINS), "batch.pins")?;
    let rows = m["products"].array()?;
    require(rows.len() == COUNT, "batch.count")?;
    let mut accepted = 0;
    for row in rows {
        if decode(row)?.bytes.is_some() {
            accepted += 1
        }
    }
    require(
        m["accepted"].uint(COUNT as u64)? == accepted && accepted > 0 && accepted < COUNT as u64,
        "batch.accepted",
    )?;
    Ok(value)
}

fn verify(raw: &[u8]) -> Result<Vec<u8>> {
    let value = parts(raw)?;
    // The pinned packet binds producer-only observations (clocks, diagnostics,
    // input order and build hashes). It cannot establish translation correctness.
    if raw != BATCH {
        let first = BATCH
            .iter()
            .zip(raw)
            .position(|(a, b)| a != b)
            .unwrap_or(BATCH.len().min(raw.len()));
        return Err(error(
            Verdict::Reject,
            "batch.changed",
            format!("byte {first}"),
        ));
    }
    let Value::Object(m) = value else {
        unreachable!()
    };
    let rows = m["products"].array()?;
    let mut reports = Sha256::new();
    let mut inputs = 0u64;
    let mut wrong = None;
    let mut seen = false;
    for (i, p) in rows.iter().enumerate() {
        let row = decode(p)?;
        let report = checked(&row, i)?;
        reports.update((report.len() as u64).to_le_bytes());
        reports.update(&report);
        if row.bytes.is_some() {
            inputs += 65536
        }
        if row.source == ONE {
            seen = true
        }
        if row.source == TWO {
            wrong = row.bytes
        }
    }
    let substitute =
        wrong.ok_or_else(|| error(Verdict::Reject, "batch.substitute", "missing second image"))?;
    let report = audit(ONE, Product::Image(&substitute));
    require(
        seen && report.status == Status::Fail
            && report
                .witness
                .as_ref()
                .is_some_and(|w| (w.pc, w.expected, w.actual) == (Some(0), Some(1), Some(2))),
        "batch.substitute",
    )?;
    let s = |v: &str| Value::String(v.into());
    encode(&Value::Object(
        [
            ("format".into(), s("trame.compiler-audit/1")),
            ("scope".into(), s("exact-um16-products")),
            ("batch".into(), s(&digest(raw))),
            ("cases".into(), Value::Number(rows.len().to_string())),
            ("inputs".into(), Value::Number(inputs.to_string())),
            ("reports".into(), s(&format!("{:x}", reports.finalize()))),
            ("substitution".into(), s(&digest(&report.to_compact()))),
        ]
        .into(),
    ))
}

fn main() -> ExitCode {
    let mut raw = Vec::new();
    if io::stdin()
        .lock()
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut raw)
        .is_err()
    {
        return ExitCode::from(6);
    }
    match verify(&raw) {
        Ok(bytes) => {
            if io::stdout().lock().write_all(&bytes).is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(6)
            }
        }
        Err(d) => {
            eprintln!("{} {}", d.code, d.detail);
            ExitCode::from(if d.status == Verdict::Unresolved {
                5
            } else {
                4
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn codes(raw: &[u8]) -> &'static str {
        verify(raw).err().unwrap().code
    }
    fn edit(mut change: impl FnMut(&mut std::collections::BTreeMap<String, Value>)) -> Vec<u8> {
        let mut v = parts(BATCH).unwrap();
        let Value::Object(ref mut m) = v else {
            panic!()
        };
        change(m);
        encode(&v).unwrap()
    }
    #[test]
    fn exact_replay() {
        let receipt = verify(BATCH).expect("all unconditional checks");
        let text = parse_with_limit(&receipt, 1024).unwrap();
        let m = text
            .fields(&[
                "format",
                "scope",
                "batch",
                "cases",
                "inputs",
                "reports",
                "substitution",
            ])
            .unwrap();
        assert_eq!(m["scope"].string().unwrap(), "exact-um16-products");
        assert_eq!(m["cases"].uint(18).unwrap(), 18);
        assert!(m["inputs"].uint(u64::MAX).unwrap() >= 65536);
        assert_eq!(m["batch"].string().unwrap(), digest(BATCH));
    }
    #[test]
    fn pinned_inputs_and_canonical_encoding() {
        assert_eq!(codes(&[BATCH, b"\n"].concat()), "batch.canonical");
        assert_eq!(
            verify(&vec![0; LIMIT + 1]).unwrap_err().status,
            Verdict::Unresolved
        );
        assert_eq!(
            codes(&edit(|m| {
                m.insert("release".into(), Value::Bool(true));
            })),
            "record.fields"
        );
        assert_eq!(
            codes(&edit(|m| {
                m.insert("pins".into(), Value::String("0".repeat(64)));
            })),
            "batch.pins"
        );
        assert_eq!(
            codes(&edit(|m| {
                m.insert("linkTicks".into(), Value::Number("0".into()));
            })),
            "batch.changed"
        );
        assert_eq!(
            codes(&edit(|m| {
                let Some(Value::Array(rows)) = m.get_mut("products") else {
                    panic!()
                };
                rows.pop();
            })),
            "batch.count"
        );
        assert_eq!(
            codes(&edit(|m| {
                let Some(Value::Array(rows)) = m.get_mut("products") else {
                    panic!()
                };
                rows.swap(1, 2);
            })),
            "batch.changed"
        );
    }
    #[test]
    fn every_rejection_needs_a_disposition() {
        assert!(hex("00ff").is_ok());
        for s in ["1", "0A", "00aB", "é"] {
            assert!(hex(s).is_err())
        }
        let mut bad = Value::Array(vec![
            Value::String("!u1\n".into()),
            Value::Number("8".into()),
            Value::Number("0".into()),
            Value::Number("1".into()),
            Value::Null,
        ]);
        assert!(matches!(decode(&bad),Err(e)if e.code=="batch.disposition"));
        let Value::Array(cols) = &mut bad else {
            panic!()
        };
        cols[1] = Value::Number("3".into());
        cols[4] = Value::String("00".into());
        assert!(matches!(decode(&bad),Err(e)if e.code=="batch.disposition"));
    }
    #[test]
    fn substitution_still_fails_without_the_batch_pin() {
        let Value::Object(m) = parts(BATCH).unwrap() else {
            panic!()
        };
        let rows = m["products"].array().unwrap();
        let a = decode(&rows[1]).unwrap();
        let b = decode(&rows[2]).unwrap();
        assert_eq!(a.source, ONE);
        assert_eq!(b.source, TWO);
        let invalid = decode(&rows[7]).unwrap();
        assert!(invalid.bytes.is_none());
        for (src, image) in [
            (ONE, b.bytes.clone()),
            (TWO, a.bytes.clone()),
            (ONE, None),
            (invalid.source, b.bytes),
        ] {
            assert!(
                matches!(checked(&Row{source:src,bytes:image},1),Err(e) if e.status==Verdict::Reject && e.code=="batch.audit")
            );
        }
        let unsupported = Row {
            source: b"!u2\nret 0 0 0",
            bytes: None,
        };
        assert_eq!(
            checked(&unsupported, 0).unwrap_err().status,
            Verdict::Unresolved
        );
    }
}
