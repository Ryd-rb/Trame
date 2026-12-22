//! Development-only typed external input adapters. No API grants release or deletion authority.
pub mod arguments;
pub mod database;
#[cfg(test)]
mod database_test_support;
pub mod scope;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Deliberately carries no database messages, paths, values, arguments or hashes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    InvalidBinding,
    InvalidScope,
    Unsupported,
    Unauthorized,
    Incomplete,
    Empty,
    Query,
    Null,
    LossyConversion,
    Limit,
    Storage,
    Stale,
    Argument,
    MissingArgument,
}

pub type Result<T> = std::result::Result<T, Failure>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub name: String,
    pub bytes: u32,
    pub sha256: String,
}

impl Artifact {
    /// Bind exact bytes, without normalization; identity alone grants no authority.
    pub fn from_bytes(name: &str, bytes: &[u8]) -> Result<Self> {
        let artifact = Self {
            name: name.into(),
            bytes: u32::try_from(bytes.len()).map_err(|_| Failure::Limit)?,
            sha256: format!("{:x}", Sha256::digest(bytes)),
        };
        artifact.validate()?;
        Ok(artifact)
    }

    pub fn validate(&self) -> Result<()> {
        if !identifier(&self.name, 96)
            || self.bytes > i32::MAX as u32
            || self.sha256.len() != 64
            || !self
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(Failure::InvalidBinding);
        }
        Ok(())
    }
}

fn identifier(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.len() <= max
        && value
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
}

/// Dependency changes invalidate the capture; these references are not authenticated authority.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Revisions {
    pub contract: Artifact,
    pub program: Artifact,
    pub model: Artifact,
    pub parser: Artifact,
    pub launcher: Artifact,
    pub policy: Artifact,
    pub lowering: Artifact,
}

impl Revisions {
    pub fn validate(&self) -> Result<()> {
        for a in [
            &self.contract,
            &self.program,
            &self.model,
            &self.parser,
            &self.launcher,
            &self.policy,
            &self.lowering,
        ] {
            a.validate()?;
        }
        Ok(())
    }
}

impl std::fmt::Debug for Revisions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Revisions(<private>)")
    }
}

fn compact_bytes(value: &impl Serialize) -> Result<Vec<u8>> {
    trame_wire::compact::to_vec(value).map_err(|e| {
        if e.code == "transport.size" || e.code == "transport.depth" {
            Failure::Limit
        } else {
            Failure::InvalidBinding
        }
    })
}

/// A report is an analysis outcome, never a proof of absence or authorization.
#[derive(Debug, PartialEq, Eq)]
pub struct PublicReport {
    pub status: &'static str,
    pub reason: Option<Failure>,
    pub original_obligations_retained: bool,
    pub publication_authorized: bool,
}

pub fn report(result: Result<()>) -> PublicReport {
    PublicReport {
        status: if result.is_ok() {
            "captured"
        } else {
            "unresolved"
        },
        reason: result.err(),
        original_obligations_retained: true,
        publication_authorized: false,
    }
}
