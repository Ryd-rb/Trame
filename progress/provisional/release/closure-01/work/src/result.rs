//! Shared chapter 18 result envelope. All observations still require a
//! verified runner. Generating this record supplies no verification by itself.
use super::{Artifact, Error, Result, check_artifact, closed, require};
use serde::{Deserialize, Serialize};
use trame_wire::valid_id;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Build,
    Replay,
    Run,
    Analyze,
    Explain,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Failure {
    AskHuman = 2,
    Contradiction = 3,
    Reject = 4,
    Unresolved = 5,
    Internal = 6,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub code: String,
    pub detail: String,
    pub input: Option<u16>,
    pub witness: Option<Artifact>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub result: [u16; 3],
    pub ticks: u8,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Artifact(Artifact),
    Observation(Observation),
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outcome {
    format: String,
    run: String,
    exit: u8,
    value: Option<Value>,
    diagnostics: Vec<Finding>,
}

impl Outcome {
    pub fn parse(command: Command, raw: &[u8]) -> Result<Self> {
        let out: Self = closed(raw)?;
        out.validate(command)?;
        Ok(out)
    }
    pub fn success(command: Command, run: &str, value: Value) -> Result<Self> {
        let result = Self {
            format: "trame.result/1".into(),
            run: run.into(),
            exit: 0,
            value: Some(value),
            diagnostics: vec![],
        };
        result.validate(command)?;
        Ok(result)
    }
    pub fn failure(run: &str, status: Failure, diagnostics: Vec<Finding>) -> Result<Self> {
        let result = Self {
            format: "trame.result/1".into(),
            run: run.into(),
            exit: status as u8,
            value: None,
            diagnostics,
        };
        result.validate(Command::Build)?;
        Ok(result)
    }
    pub fn exit(&self) -> u8 {
        self.exit
    }
    pub fn value(&self) -> Option<&Value> {
        self.value.as_ref()
    }
    pub fn diagnostics(&self) -> &[Finding] {
        &self.diagnostics
    }
    pub fn run(&self) -> &str {
        &self.run
    }
    fn validate(&self, command: Command) -> Result<()> {
        require(
            self.format == "trame.result/1" && valid_id(&self.run),
            "result identity",
        )?;
        if self.exit == 0 {
            require(self.diagnostics.is_empty(), "diagnostics on success")?;
            match (&self.value, command) {
                (Some(Value::Observation(o)), Command::Run) => {
                    require((1..=64).contains(&o.ticks), "tick range")?
                }
                (Some(Value::Artifact(a)), cmd) if cmd != Command::Run => {
                    check_artifact_or_manifest(a)?;
                    require(
                        match cmd {
                            Command::Build => a.name == "manifest",
                            Command::Replay => a.name == "verdict",
                            Command::Analyze | Command::Explain => a.name == "report",
                            Command::Run => false,
                        },
                        "wrong result role",
                    )?;
                }
                _ => return Err(Error::Invalid("result shape")),
            }
        } else {
            require(
                (2..=6).contains(&self.exit)
                    && self.value.is_none()
                    && !self.diagnostics.is_empty(),
                "invalid failure",
            )?;
            for d in &self.diagnostics {
                require(
                    valid_id(&d.code) && !d.detail.trim().is_empty(),
                    "malformed diagnostic",
                )?;
                if let Some(r) = &d.witness {
                    check_artifact_or_manifest(r)?;
                }
            }
        }
        Ok(())
    }
}
fn check_artifact_or_manifest(r: &Artifact) -> Result<()> {
    if r.name == "manifest" {
        require(
            super::digest(&r.sha256) && r.bytes <= i32::MAX as u32,
            "invalid manifest identity",
        )
    } else {
        check_artifact(r)
    }
}
pub fn parse_k(s: &str) -> Result<u16> {
    require(
        !s.is_empty()
            && s.len() <= 5
            && s.bytes().all(|b| b.is_ascii_digit())
            && (s.len() == 1 || !s.starts_with('0')),
        "expected a full unsigned decimal u16 token",
    )?;
    s.parse()
        .map_err(|_| Error::Invalid("input outside 0..65535"))
}
