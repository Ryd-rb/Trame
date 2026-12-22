//! Checker-side refinement. Input data never installs semantics or grants release authority.
#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
pub mod records;
pub mod selection;
pub type Result<T> = std::result::Result<T, String>;
pub type Closure = BTreeMap<String, Vec<u8>>;
pub fn hash(raw: &[u8]) -> String {
    format!("{:x}", Sha256::digest(raw))
}
pub(crate) fn require(ok: bool, message: &str) -> Result<()> {
    if ok { Ok(()) } else { Err(message.to_owned()) }
}
// First deserialize a recursive tree that refuses duplicate decoded keys, before
// serde_json::Value can discard them. The original bytes remain the identity.
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Unique;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("unambiguous JSON")
            }
            fn visit_bool<E: serde::de::Error>(self, v: bool) -> std::result::Result<Unique, E> {
                Ok(Unique(Value::Bool(v)))
            }
            fn visit_unit<E: serde::de::Error>(self) -> std::result::Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> std::result::Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> std::result::Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> std::result::Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut a: A,
            ) -> std::result::Result<Unique, A::Error> {
                let mut out = Vec::new();
                while let Some(v) = a.next_element::<Unique>()? {
                    out.push(v.0);
                }
                Ok(Unique(out.into()))
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut a: A,
            ) -> std::result::Result<Unique, A::Error> {
                let mut out = serde_json::Map::new();
                while let Some(k) = a.next_key::<String>()? {
                    if out.contains_key(&k) {
                        return Err(serde::de::Error::custom("duplicate decoded key"));
                    }
                    out.insert(k, a.next_value::<Unique>()?.0);
                }
                Ok(Unique(Value::Object(out)))
            }
        }
        d.deserialize_any(Visitor)
    }
}
pub fn value(raw: &[u8]) -> Result<Value> {
    require(
        raw.len() <= 4 * 1024 * 1024,
        "unresolved: record exceeds 4 MiB",
    )?;
    let (mut quoted, mut escaped) = (false, false);
    for (i, &b) in raw.iter().enumerate() {
        if quoted {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                quoted = false;
            }
        } else if b == b'"' {
            quoted = true;
        } else if b == b'-' && raw.get(i + 1) == Some(&b'0') {
            return Err("json: negative zero forbidden".into());
        }
    }
    serde_json::from_slice::<Unique>(raw)
        .map(|v| v.0)
        .map_err(|e| format!("json: {e}"))
}
pub fn parse<T: serde::de::DeserializeOwned + Serialize>(raw: &[u8]) -> Result<T> {
    let v = value(raw)?;
    let t: T = serde_json::from_value(v.clone()).map_err(|e| format!("shape: {e}"))?;
    require(
        serde_json::to_value(&t).map_err(|e| e.to_string())? == v,
        "shape: all object fields must be explicit; positional records forbidden",
    )?;
    Ok(t)
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub name: String,
    pub bytes: u32,
    pub sha256: String,
}
impl Artifact {
    pub fn bind(name: &str, raw: &[u8]) -> Self {
        Self {
            name: name.into(),
            bytes: raw.len() as u32,
            sha256: hash(raw),
        }
    }
    pub fn resolve<'a>(&self, c: &'a Closure) -> Result<&'a [u8]> {
        require(
            id(&self.name)
                && self.bytes <= 2147483647
                && self.sha256.len() == 64
                && self
                    .sha256
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "artifact syntax",
        )?;
        let b = c
            .get(&self.name)
            .ok_or_else(|| format!("missing artifact {}", self.name))?;
        require(
            b.len() == self.bytes as usize && hash(b) == self.sha256,
            "artifact byte identity changed",
        )?;
        Ok(b)
    }
}
pub fn id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 96
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
}
pub(crate) fn model_error(e: trame_isa_models::Diagnostic) -> String {
    format!(
        "{} input {:?} offset {:?}: {}",
        e.code, e.input, e.offset, e.detail
    )
}

/// No public constructor: a copied summary cannot stand in for completed checking.
#[derive(Debug)]
pub struct Checked {
    raw: Closure,
    request: Option<Vec<u8>>,
    pub report: trame_isa_models::Report,
    pub stages: Vec<StageEvidence>,
}
#[derive(Clone, Debug, Serialize)]
pub struct StageEvidence {
    pub stage: String,
    pub artifact: Option<Artifact>,
    pub model: String,
    pub inputs: u32,
    pub inventory: Vec<(usize, String)>,
    pub witnesses: Vec<(usize, String, u16)>,
    pub proved_classes: Vec<String>,
    pub missing: Vec<String>,
    pub exclusion: Option<String>,
}
pub(crate) fn stage_evidence(
    stages: &[records::Stage],
    report: &trame_isa_models::Report,
) -> Vec<StageEvidence> {
    stages
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let witnesses = if i < 3 {
                report
                    .source_witnesses
                    .iter()
                    .map(|(&(pc, tag), &k)| (pc, tag.to_string(), k))
                    .collect::<Vec<_>>()
            } else if i < 5 {
                let m = if i == 3 {
                    &report.symbolic_witnesses
                } else {
                    &report.binary_witnesses
                };
                m.iter()
                    .map(|(&(pc, tag), &k)| {
                        (if i == 3 { pc / 4 } else { pc }, format!("{tag:?}"), k)
                    })
                    .collect()
            } else {
                vec![]
            };
            StageEvidence {
                stage: s.stage.clone(),
                artifact: s.artifact.clone(),
                model: if i < 3 {
                    "UM16/1".into()
                } else {
                    trame_isa_models::MODEL.into()
                },
                inputs: if i < 5 { report.inputs } else { 0 },
                inventory: witnesses
                    .iter()
                    .map(|(pc, t, _)| (*pc, t.clone()))
                    .collect(),
                witnesses,
                proved_classes: vec![],
                missing: vec![],
                exclusion: s.exclusion.clone(),
            }
        })
        .collect()
}
impl Checked {
    pub fn request_binding(&self) -> Option<Artifact> {
        self.request.as_ref().map(|b| Artifact::bind("request", b))
    }
    pub fn revalidate(&self, c: &Closure) -> Result<()> {
        require(
            self.raw == *c,
            "stale closure: recheck all dependent obligations",
        )
    }
    pub fn revalidate_request(&self, raw: &[u8], c: &Closure) -> Result<()> {
        self.revalidate(c)?;
        require(
            self.request.as_deref() == Some(raw),
            "stale request: recheck required",
        )
    }
    pub fn bindings(&self) -> BTreeMap<String, Artifact> {
        self.raw
            .iter()
            .map(|(n, b)| (n.clone(), Artifact::bind(n, b)))
            .collect()
    }
}

/// Checks the finite technical portion of a chapter-15 request.
/// Authority/model approval is external: this returns checked data, never eligibility.
pub fn check_request(raw: &[u8], c: &Closure) -> Result<Checked> {
    use records::*;
    let r: Request = parse(raw)?;
    require(
        r.format == "trame.target-request/1" && id(&r.run),
        "request format/run",
    )?;
    for a in [
        &r.objective,
        &r.history,
        &r.contract,
        &r.review,
        &r.model,
        &r.tools,
        &r.plan,
        &r.package,
        &r.maps,
    ]
    .into_iter()
    .chain(r.evidence.iter())
    {
        a.resolve(c)?;
    }
    require(
        r.model.resolve(c)? == trame_isa_models::MODEL.as_bytes(),
        "unresolved: unsupported model",
    )?;
    let p: Plan = parse(r.plan.resolve(c)?)?;
    require(
        p.format == "trame.target-plan/1" && p.profile == "rv64i/1" && p.faults.is_none(),
        "unresolved: plan profile or faults",
    )?;
    require(r.stages.len() == 7, "seven ordered stages required")?;
    let names = [
        "source", "preopt", "postopt", "target", "binary", "circuit", "faults",
    ];
    for (i, s) in r.stages.iter().enumerate() {
        require(s.stage == names[i], "stage order")?;
        if i < 5 {
            require(
                s.exclusion.is_none() && s.artifact.is_some(),
                "executable stage excluded",
            )?;
            s.artifact.as_ref().unwrap().resolve(c)?;
        } else {
            require(
                s.artifact.is_none()
                    && s.exclusion.as_deref()
                        == Some(if i == 5 {
                            "Pure register CPU region without circuit implementation"
                        } else {
                            "Healthy RV64I model without fault inputs"
                        }),
                "unsupported or ambiguous stage exclusion",
            )?;
        }
    }
    require(
        r.stages[0].artifact.as_ref() == Some(&p.source)
            && r.stages[4].artifact.as_ref() == Some(&r.package),
        "stage binding",
    )?;
    for a in [
        &p.abi,
        &p.environment,
        &p.observations,
        &p.features,
        &p.limits,
    ] {
        a.resolve(c)?;
    }
    let abi: Abi = parse(p.abi.resolve(c)?)?;
    require(
        abi.format == "trame.rv64i-abi/1" && abi.input == 10 && abi.outputs == [10, 11, 12],
        "ABI",
    )?;
    require(
        p.environment.resolve(c)? == b"trame.rv64i-pure-region-environment/1"
            && p.observations.resolve(c)? == b"trame.um16-full-logical-observations/1"
            && p.features.resolve(c)? == b"trame.rv64i-base-register-features/1",
        "unresolved: environment/observations/features",
    )?;
    let limits: Limits = parse(p.limits.resolve(c)?)?;
    require(
        limits.format == "trame.rv64i-limits/1" && (1..=64).contains(&limits.max_ticks),
        "limits",
    )?;
    let src = trame_checker_core::parse_program(p.source.resolve(c)?).map_err(|e| e.to_string())?;
    let contract =
        trame_checker_core::parse_contract(r.contract.resolve(c)?).map_err(|e| e.to_string())?;
    trame_checker_core::check_finite(&contract, &src).map_err(|e| e.to_string())?;
    for i in [1, 2] {
        let s =
            trame_checker_core::parse_program(r.stages[i].artifact.as_ref().unwrap().resolve(c)?)
                .map_err(|e| e.to_string())?;
        require(
            s.instructions() == src.instructions(),
            "unresolved: nonidentity portable-stage refinement",
        )?;
        trame_checker_core::check_finite(&contract, &s).map_err(|e| e.to_string())?;
    }
    let maps: Maps = parse(r.maps.resolve(c)?)?;
    require(
        maps.format == "trame.target-maps/1" && maps.relations.len() == 4,
        "adjacent relations required",
    )?;
    for (i, rel) in maps.relations.iter().enumerate() {
        require(
            Some(&rel.from) == r.stages[i].artifact.as_ref()
                && Some(&rel.to) == r.stages[i + 1].artifact.as_ref(),
            "relation endpoints",
        )?;
        let proof: Proof = parse(rel.proof.resolve(c)?)?;
        require(
            proof.format == "trame.rv64i-finite-proof/1"
                && proof.from == rel.from
                && proof.to == rel.to
                && proof.cuts == rel.cuts,
            "proof binding",
        )?;
        require(
            proof.method
                == if i < 2 {
                    "identity-source/1"
                } else {
                    "exhaustive-u16/1"
                },
            "unresolved: unsupported proof method",
        )?;
        rel.cuts.resolve(c)?;
    }
    // Portable cuts are independently compared with actual source histories.
    for rel in &maps.relations[..2] {
        selection::check_source_cuts(rel.cuts.resolve(c)?, src.raw())?;
    }
    let target = r.stages[3].artifact.as_ref().unwrap().resolve(c)?;
    let mut subject = selection::subject(
        c,
        p.source.resolve(c)?,
        target,
        r.package.resolve(c)?,
        maps.relations[2].cuts.resolve(c)?,
        maps.relations[3].cuts.resolve(c)?,
        limits.max_ticks,
    )?;
    require(
        subject.package.clobbers == abi.clobbers,
        "ABI clobber list differs from target",
    )?;
    for pin in &p.pins {
        require(
            pin.asset == subject.package.asset && pin.offset <= 2147483647,
            "pin asset/offset",
        )?;
        let pc: PinContract = parse(pin.contract.resolve(c)?)?;
        require(
            pc.format == "trame.rv64i-byte-pin-contract/1"
                && pc.package == r.package
                && pc.source == p.source
                && pc.abi == p.abi
                && pc.asset == pin.asset
                && pc.offset == pin.offset
                && pc.length == pin.bytes.bytes,
            "unresolved: pin contract must bind independently checked enclosing pure region",
        )?;
        subject.package.pins.push(trame_isa_models::Pin {
            offset: pin.offset as usize,
            bytes: pin.bytes.resolve(c)?.to_vec(),
        });
    }
    let report = trame_isa_models::check(&subject).map_err(model_error)?;
    Ok(Checked {
        raw: c.clone(),
        request: Some(raw.to_vec()),
        stages: stage_evidence(&r.stages, &report),
        report,
    })
}
