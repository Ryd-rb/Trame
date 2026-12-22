//! Independent exact UM16 identity-translation audit, never a release verdict.
#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};
use trame_checker_core::{Status as CoreStatus, compact::Value, decode, parse_program, trace};

pub const MAX_BYTES: usize = 4 * 1024 * 1024;
pub const MODEL: &str = "UM16/1+compact/1";
pub const CHECKER: &str = "trame-bootstrap-audit/1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Artifact {
    pub bytes: usize,
    pub sha256: String,
}
impl Artifact {
    fn of(raw: &[u8]) -> Self {
        Self {
            bytes: raw.len(),
            sha256: format!("{:x}", Sha256::digest(raw)),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail,
    Unresolved,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Product<'a> {
    Image(&'a [u8]),
    Rejected,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteWitness {
    pub offset: usize,
    pub pc: Option<usize>,
    pub expected: Option<u8>,
    pub actual: Option<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub status: Status,
    pub source: Option<Artifact>,
    pub image: Option<Artifact>,
    pub rejected: bool,
    pub code: String,
    pub detail: String,
    pub witness: Option<ByteWitness>,
    pub input: Option<u16>,
    pub inputs: u32,
    pub trace_sha256: Option<String>,
}
impl Report {
    fn fail(&mut self, status: Status, code: &str, detail: impl Into<String>) {
        self.status = status;
        self.code = code.into();
        self.detail = detail.into();
    }
    /// A closed, canonically encoded compact record. No release field exists.
    pub fn to_compact(&self) -> Vec<u8> {
        fn s(v: impl Into<String>) -> Value {
            Value::String(v.into())
        }
        fn n(v: usize) -> Value {
            Value::Number(v.to_string())
        }
        fn map(items: Vec<(&str, Value)>) -> Value {
            Value::Object(items.into_iter().map(|(k, v)| (k.into(), v)).collect())
        }
        fn artifact(v: &Option<Artifact>) -> Value {
            v.as_ref().map_or(Value::Null, |v| {
                map(vec![("bytes", n(v.bytes)), ("sha256", s(&v.sha256))])
            })
        }
        let witness = self.witness.as_ref().map_or(Value::Null, |w| {
            map(vec![
                ("offset", n(w.offset)),
                ("pc", w.pc.map_or(Value::Null, n)),
                ("expected", w.expected.map_or(Value::Null, |v| n(v.into()))),
                ("actual", w.actual.map_or(Value::Null, |v| n(v.into()))),
            ])
        });
        trame_checker_core::compact::encode(&map(vec![
            ("format", s(CHECKER)),
            ("model", s(MODEL)),
            ("scope", s("exact-um16-identity-translation-only")),
            (
                "status",
                s(match self.status {
                    Status::Pass => "pass",
                    Status::Fail => "fail",
                    Status::Unresolved => "unresolved",
                }),
            ),
            ("source", artifact(&self.source)),
            ("image", artifact(&self.image)),
            ("rejected", Value::Bool(self.rejected)),
            ("code", s(&self.code)),
            ("detail", s(&self.detail)),
            ("witness", witness),
            ("input", self.input.map_or(Value::Null, |v| n(v.into()))),
            ("inputs", n(self.inputs as usize)),
            (
                "traceSha256",
                self.trace_sha256.as_ref().map_or(Value::Null, s),
            ),
        ]))
        .expect("fixed bounded report fields")
    }
}
/// A caller-side I/O or resource error cannot establish compiler rejection.
pub fn unavailable(code: &str, detail: &str) -> Report {
    Report {
        status: Status::Unresolved,
        source: None,
        image: None,
        rejected: false,
        code: code.into(),
        detail: detail.chars().take(512).collect(),
        witness: None,
        input: None,
        inputs: 0,
        trace_sha256: None,
    }
}
/// Check a single translation or refusal of these exact source bytes.
/// The result has no compiler-wide, coverage, intent, self-build or release claim.
pub fn audit(source: &[u8], product: Product<'_>) -> Report {
    let mut r = unavailable("audit.pending", "audit has not completed");
    r.rejected = matches!(product, Product::Rejected);
    // Never label a prefix digest as an identity of an oversized input.
    if source.len() > MAX_BYTES || matches!(product,Product::Image(b) if b.len()>MAX_BYTES) {
        r.fail(
            Status::Unresolved,
            "audit.resource",
            "source or image exceeds 4 MiB audit resource limit",
        );
        return r;
    }
    r.source = Some(Artifact::of(source));
    if let Product::Image(b) = product {
        r.image = Some(Artifact::of(b));
    }
    // Supported profiles are explicit. Unsupported syntax is never a proof of invalidity.
    if source.starts_with(b"!s")
        || source.starts_with(b"!w")
        || (source.starts_with(b"!u")
            && (source.get(2) != Some(&b'1') || source.get(3).is_some_and(u8::is_ascii_digit)))
    {
        r.fail(
            Status::Unresolved,
            "audit.unsupported",
            "only compact !u1 UM16 source is supported",
        );
        return r;
    }
    // Bound token allocation before the checker parser constructs its field vector.
    // This rejects only syntactically impossible !u1 lines; arbitrary legal spacing remains admitted.
    if source.starts_with(b"!u1\n") || source.starts_with(b"!u1\r\n") {
        for line in source.split(|b| *b == b'\n').skip(1) {
            if line
                .split(|b| b.is_ascii_whitespace())
                .filter(|x| !x.is_empty())
                .take(5)
                .count()
                > 4
            {
                r.fail(
                    if r.rejected {
                        Status::Pass
                    } else {
                        Status::Fail
                    },
                    "program.arity",
                    "more than four instruction fields; source is invalid",
                );
                return r;
            }
        }
    }
    let code = match parse_program(source) {
        Ok(code) => code,
        Err(e) => {
            let status = if e.status == CoreStatus::Unresolved {
                Status::Unresolved
            } else if r.rejected {
                Status::Pass
            } else {
                Status::Fail
            };
            r.fail(status, e.code, e.detail);
            return r;
        }
    };
    let image = match product {
        Product::Rejected => {
            r.fail(
                Status::Fail,
                "audit.wrong-rejection",
                "compiler rejected structurally valid supported UM16 source",
            );
            return r;
        }
        Product::Image(b) => b,
    };
    let mut expected = Vec::with_capacity(264);
    expected.extend_from_slice(b"UM16\x01\x00");
    expected.extend_from_slice(&(code.instructions().len() as u16).to_le_bytes());
    for i in code.instructions() {
        expected.extend_from_slice(&i.fields());
    }
    // Compare every byte, including reserved fields and all unreachable words.
    if let Some(offset) =
        (0..expected.len().max(image.len())).find(|&i| expected.get(i) != image.get(i))
    {
        r.witness = Some(ByteWitness {
            offset,
            pc: (offset >= 8).then(|| (offset - 8) / 4),
            expected: expected.get(offset).copied(),
            actual: image.get(offset).copied(),
        });
        r.fail(
            Status::Fail,
            "audit.byte-mismatch",
            "candidate differs from independently reconstructed source encoding",
        );
        return r;
    }
    let binary = match decode(image) {
        Ok(code) => code,
        Err(e) => {
            r.fail(Status::Fail, e.code, e.detail);
            return r;
        }
    };
    let mut hash = Sha256::new();
    for k in 0..=u16::MAX {
        let src = trace(&code, k);
        let bin = trace(&binary, k);
        if src != bin {
            r.input = Some(k);
            r.fail(
                Status::Fail,
                "audit.trace-mismatch",
                format!("source {src:?}; binary {bin:?}"),
            );
            return r;
        }
        hash.update(src.record(k));
        r.inputs += 1;
    }
    r.trace_sha256 = Some(format!("{:x}", hash.finalize()));
    r.fail(
        Status::Pass,
        "audit.translation",
        "all source fields and exact bytes match; all 65536 logical traces agree",
    );
    r
}

#[cfg(test)]
mod tests;
