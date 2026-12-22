use crate::{Artifact, Error, Result, Role, Run, persist, read};
use serde::{Deserialize, Serialize};
use trame_wire::compact;
use trame_wire::{parse_attachment, valid_id};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    AskHuman,
    Stop,
    Reject,
    Unresolved,
}

impl Disposition {
    pub fn exit(self) -> u8 {
        match self {
            Self::AskHuman => 2,
            Self::Stop => 3,
            Self::Reject => 4,
            Self::Unresolved => 5,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub code: String,
    pub detail: String,
    pub input: Option<u16>,
}

/// Only mechanically justified conflicts can use the contradiction constructor.
pub enum Conflict {
    IntegerInterval {
        exclusive_lower: i64,
        inclusive_upper: i64,
    },
    Component {
        k: u16,
        index: u8,
        first: u16,
        second: u16,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Stop {
    objective: Artifact,
    status: Disposition,
    diagnostics: Vec<Finding>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    objective: Artifact,
    status: Disposition,
    diagnostics: Vec<Finding>,
}

impl Stop {
    fn new(
        objective: Artifact,
        status: Disposition,
        code: &str,
        detail: String,
        input: Option<u16>,
    ) -> Self {
        Self {
            objective,
            status,
            diagnostics: vec![Finding {
                code: code.into(),
                detail,
                input,
            }],
        }
    }

    pub fn ambiguity(
        objective: Artifact,
        question: &str,
        readings: [&str; 2],
        witness: Option<(u16, [[u16; 3]; 2])>,
    ) -> Result<Self> {
        if question.trim().is_empty()
            || readings.iter().any(|s| s.trim().is_empty())
            || readings[0].trim() == readings[1].trim()
        {
            return Err(Error::Evidence);
        }
        let mut detail = format!(
            "{question} Alternatives are “{}” and “{}”.",
            readings[0], readings[1]
        );
        if let Some((k, [a, b])) = witness {
            if a == b {
                return Err(Error::Evidence);
            }
            detail.push_str(&format!(" For input {k} they give {a:?} and {b:?}."));
        }
        Ok(Self::new(
            objective,
            Disposition::AskHuman,
            "intent.ambiguous",
            detail,
            witness.map(|w| w.0),
        ))
    }

    pub fn contradiction(objective: Artifact, conflict: Conflict) -> Result<Self> {
        let (detail, input) = match conflict {
            Conflict::IntegerInterval {
                exclusive_lower: a,
                inclusive_upper: b,
            } if a >= b => (
                format!("Every integer x > {a} is greater than {b}, contradicting x <= {b}."),
                None,
            ),
            Conflict::Component {
                k,
                index,
                first,
                second,
            } if index < 3 && first != second => (
                format!("At input {k}, output {index} cannot equal both {first} and {second}."),
                Some(k),
            ),
            _ => return Err(Error::Evidence),
        };
        Ok(Self::new(
            objective,
            Disposition::Stop,
            "intent.contradiction",
            detail,
            input,
        ))
    }

    pub fn unresolved(objective: Artifact, goal: &str) -> Result<Self> {
        if goal.trim().is_empty() {
            return Err(Error::Evidence);
        }
        Ok(Self::new(
            objective,
            Disposition::Unresolved,
            "proof.open",
            goal.into(),
            None,
        ))
    }

    pub fn invalid(
        objective: Artifact,
        code: &str,
        detail: &str,
        input: Option<u16>,
    ) -> Result<Self> {
        if !valid_id(code) || detail.trim().is_empty() {
            return Err(Error::Evidence);
        }
        Ok(Self::new(
            objective,
            Disposition::Reject,
            code,
            detail.into(),
            input,
        ))
    }

    pub fn status(&self) -> Disposition {
        self.status
    }
    pub fn diagnostics(&self) -> &[Finding] {
        &self.diagnostics
    }
    pub fn objective(&self) -> &Artifact {
        &self.objective
    }

    pub fn save(&self, run: &Run) -> Result<Artifact> {
        self.objective
            .verify(&read(run, "objective", Role::Intake)?)?;
        if self.objective.name != "objective" {
            return Err(Error::History);
        }
        let data = compact::to_vec(self)?;
        parse_attachment(&data)?;
        persist(run, Role::Coordinator, "stop", &data)
    }

    pub fn load(run: &Run) -> Result<Self> {
        let raw = read(run, "stop", Role::Coordinator)?;
        let stop = Self::decode(&raw)?;
        stop.objective
            .verify(&read(run, "objective", Role::Intake)?)?;
        Ok(stop)
    }

    pub(crate) fn decode(raw: &[u8]) -> Result<Self> {
        let Stored {
            objective,
            status,
            diagnostics,
        } = compact::from_value(parse_attachment(raw)?)?;
        let report = Self {
            objective,
            status,
            diagnostics,
        };
        if report.objective.name != "objective"
            || report.diagnostics.is_empty()
            || report
                .diagnostics
                .iter()
                .any(|f| !valid_id(&f.code) || f.detail.trim().is_empty())
            || compact::to_vec(&report)? != raw
        {
            return Err(Error::Evidence);
        }
        Ok(report)
    }
}
