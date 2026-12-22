//! Closed scope companion records. Structural validation grants no artifact trust or enforcement.
use crate::{Artifact, Failure, Result, Revisions, identifier};
use serde::{Deserialize, Serialize};
use trame_wire::compact::{self, Value};

/// A checked scope and the exact submitted bytes, including legal alternate spelling.
/// No mutable access can detach the checked record from its byte identity.
pub struct ParsedScope {
    raw: Vec<u8>,
    scope: Scope,
}
impl ParsedScope {
    pub fn raw_bytes(&self) -> &[u8] {
        &self.raw
    }
    pub fn scope(&self) -> &Scope {
        &self.scope
    }
    pub fn artifact(&self, name: &str) -> Result<Artifact> {
        Artifact::from_bytes(name, &self.raw)
    }
}
impl std::ops::Deref for ParsedScope {
    type Target = Scope;
    fn deref(&self) -> &Self::Target {
        &self.scope
    }
}

fn fields<'a>(v: &'a Value, names: &[&str]) -> Result<&'a compact::Map> {
    let m = v.as_object().ok_or(Failure::InvalidScope)?;
    if m.len() != names.len() || names.iter().any(|name| !m.contains_key(*name)) {
        return Err(Failure::InvalidScope);
    }
    Ok(m)
}
fn artifact_shape(v: &Value) -> Result<()> {
    fields(v, &["name", "bytes", "sha256"])?;
    Ok(())
}

fn scope_shape(v: &Value) -> Result<()> {
    let m = fields(
        v,
        &[
            "format",
            "run",
            "contract",
            "program",
            "model",
            "mode",
            "entry",
            "bindings",
            "composition",
            "disclosurePolicy",
            "enforcement",
        ],
    )?;
    if !matches!(m["mode"].as_str(), Some("observe" | "batch" | "guarded")) {
        return Err(Failure::InvalidScope);
    }
    for key in [
        "contract",
        "program",
        "model",
        "composition",
        "disclosurePolicy",
    ] {
        artifact_shape(&m[key])?;
    }
    if !m["enforcement"].is_null() {
        artifact_shape(&m["enforcement"])?;
    }
    let bindings = m["bindings"].as_array().ok_or(Failure::InvalidScope)?;
    if bindings.is_empty() || bindings.len() > 512 {
        return Err(Failure::InvalidScope);
    }
    for binding in bindings {
        let b = fields(binding, &["parameter", "source"])?;
        let s = &b["source"];
        let names: &[&str] = match s["type"].as_str() {
            Some("argv") => &["type", "parser", "capture", "normalization"],
            Some("database") => &[
                "type",
                "projection",
                "schema",
                "snapshot",
                "visibility",
                "conversions",
            ],
            _ => return Err(Failure::InvalidScope),
        };
        let source = fields(s, names)?;
        for key in &names[1..] {
            artifact_shape(&source[*key])?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Observe,
    Batch,
    Guarded,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Source {
    Argv {
        parser: Artifact,
        capture: Artifact,
        normalization: Artifact,
    },
    Database {
        projection: Artifact,
        schema: Artifact,
        snapshot: Artifact,
        visibility: Artifact,
        conversions: Artifact,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub parameter: String,
    pub source: Source,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Scope {
    pub format: String,
    pub run: String,
    pub contract: Artifact,
    pub program: Artifact,
    pub model: Artifact,
    pub mode: Mode,
    pub entry: String,
    pub bindings: Vec<Binding>,
    pub composition: Artifact,
    pub disclosure_policy: Artifact,
    #[serde(deserialize_with = "required_enforcement")]
    pub enforcement: Option<Artifact>,
}

fn required_enforcement<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<Artifact>, D::Error> {
    Option::<Artifact>::deserialize(d)
}

impl Scope {
    pub fn parse(bytes: &[u8]) -> Result<ParsedScope> {
        if bytes.len() > compact::LIMIT {
            return Err(Failure::Limit);
        }
        // A scope is an ordinary compact record, never a source form.
        if !bytes.starts_with(b"!1 ") {
            return Err(Failure::InvalidScope);
        }
        let value = compact::parse(bytes).map_err(|e| {
            if e.code == "transport.size" || e.code == "transport.depth" {
                Failure::Limit
            } else {
                Failure::InvalidScope
            }
        })?;
        scope_shape(&value)?;
        let scope: Self = compact::from_value(value).map_err(|_| Failure::InvalidScope)?;
        scope.validate()?;
        Ok(ParsedScope {
            raw: bytes.to_vec(),
            scope,
        })
    }
    pub fn validate(&self) -> Result<()> {
        if self.format != "um.scope/1"
            || !identifier(&self.run, 96)
            || self.entry.is_empty()
            || self.entry.chars().count() > 64
            || self.bindings.is_empty()
            || self.bindings.len() > 512
            || (self.mode == Mode::Observe) != self.enforcement.is_none()
        {
            return Err(Failure::InvalidScope);
        }
        for a in [
            &self.contract,
            &self.program,
            &self.model,
            &self.composition,
            &self.disclosure_policy,
        ]
        .into_iter()
        .chain(self.enforcement.iter())
        {
            a.validate()?;
        }
        let mut parameters = std::collections::BTreeSet::new();
        for binding in &self.bindings {
            if binding.parameter.is_empty()
                || binding.parameter.chars().count() > 64
                || !parameters.insert(&binding.parameter)
            {
                return Err(Failure::InvalidScope);
            }
            let artifacts: Vec<&Artifact> = match &binding.source {
                Source::Argv {
                    parser,
                    capture,
                    normalization,
                } => vec![parser, capture, normalization],
                Source::Database {
                    projection,
                    schema,
                    snapshot,
                    visibility,
                    conversions,
                } => vec![projection, schema, snapshot, visibility, conversions],
            };
            for a in artifacts {
                a.validate()?;
            }
        }
        Ok(())
    }
    pub fn check_base(&self, revisions: &Revisions) -> Result<()> {
        self.validate()?;
        revisions.validate()?;
        if self.contract != revisions.contract
            || self.program != revisions.program
            || self.model != revisions.model
            || self.disclosure_policy != revisions.policy
        {
            return Err(Failure::Stale);
        }
        Ok(())
    }
}
