//! Closed scope companion records. Structural validation grants no artifact trust or enforcement.
use crate::{Artifact, Failure, Result, Revisions, identifier};
use serde::{Deserialize, Serialize};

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
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 2_097_152 {
            return Err(Failure::Limit);
        }
        let scope: Self = serde_json::from_slice(bytes).map_err(|_| Failure::InvalidScope)?;
        scope.validate()?;
        Ok(scope)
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
