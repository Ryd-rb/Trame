//! Cross-record helpers operate only on caller-provided registered bytes. No path or URL IO.
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tools {
    pub compiler: Artifact,
    pub generator: Artifact,
    pub runner: Artifact,
    pub checker: Artifact,
    pub environment: Artifact,
    pub policy: Artifact,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Challenge {
    pub actor: String,
    pub claim: String,
    pub method: String,
    pub witness: String,
    pub finding: String,
}

pub fn parse_tools(bytes: &[u8]) -> Result<Tools, Diagnostic> {
    let v = parse_attachment(bytes)?;
    if !v.is_object() {
        return Err(Diagnostic::new(
            "tools.invalid",
            "",
            "expected named tool sections",
        ));
    }
    let tools: Tools = trame_compact::from_value(v.clone())
        .map_err(|e| Diagnostic::new("tools.invalid", "", e.to_string()))?;
    for role in [
        "compiler",
        "generator",
        "runner",
        "checker",
        "environment",
        "policy",
    ] {
        crate::schema::validate("Artifact", &v[role])?;
    }
    Ok(tools)
}
pub fn parse_challenges(bytes: &[u8]) -> Result<Vec<Challenge>, Diagnostic> {
    let v = parse_attachment(bytes)?;
    // A serde struct visitor also accepts positional arrays. Protocol records
    // are objects, even when an array happens to have exactly five strings.
    let items = v
        .as_array()
        .ok_or_else(|| Diagnostic::new("review.challenge", "", "expected a challenge list"))?;
    for (index, item) in items.iter().enumerate() {
        if !item.is_object() {
            return Err(Diagnostic::new(
                "review.challenge",
                format!("/{index}"),
                "expected named challenge fields",
            ));
        }
    }
    trame_compact::from_value(v).map_err(|e| Diagnostic::new("review.challenge", "", e.to_string()))
}
pub fn parse_history_refs(bytes: &[u8]) -> Result<Vec<Artifact>, Diagnostic> {
    let v = parse_attachment(bytes)?;
    let a = v
        .as_array()
        .ok_or_else(|| Diagnostic::new("objective.history", "", "expected artifact array"))?;
    if a.is_empty() {
        return Err(Diagnostic::new(
            "objective.history",
            "",
            "history must include current objective",
        ));
    }
    for item in a {
        crate::schema::validate("Artifact", item)?;
    }
    trame_compact::from_value(v)
        .map_err(|e| Diagnostic::new("objective.history", "", e.to_string()))
}
/// Verify bytes after an approved registry fetch and before parsing.
pub fn read_record(
    kind: Kind,
    reference: &Artifact,
    bytes: &[u8],
) -> Result<ParsedRecord, Diagnostic> {
    reference.verify(bytes)?;
    parse_record(kind, bytes)
}
impl Request {
    /// Bind the independently installed model and its exact approved exclusion text.
    /// The caller obtains these constants from trusted configuration, never the request.
    pub fn bind_model(
        &self,
        installed_model: &Artifact,
        exclusions: [&str; 2],
    ) -> Result<(), Diagnostic> {
        self.validate()?;
        if &self.model != installed_model {
            return Err(Diagnostic::new(
                "subject.mismatch",
                "/model",
                "request model differs from installed allowlist",
            ));
        }
        for (i, approved) in exclusions.iter().enumerate() {
            if self.stages[i + 5].exclusion.as_deref() != Some(*approved) {
                return Err(Diagnostic::new(
                    "request.exclusion",
                    format!("/stages/{}", i + 5),
                    "exclusion differs from installed model disposition",
                ));
            }
        }
        Ok(())
    }
    /// Validate the core subject bindings and supplied history. This does not authenticate actors.
    pub fn bind_subjects(
        &self,
        objective: &ParsedRecord,
        contract: &ParsedRecord,
        review: &ParsedRecord,
        history_bytes: &[u8],
        history: &[ParsedRecord],
    ) -> Result<(), Diagnostic> {
        self.validate()?;
        self.objective.verify(objective.raw_bytes())?;
        self.contract.verify(contract.raw_bytes())?;
        self.review.verify(review.raw_bytes())?;
        self.history.verify(history_bytes)?;
        let refs = parse_history_refs(history_bytes)?;
        if refs.len() != history.len() {
            return Err(Diagnostic::new(
                "objective.history",
                "",
                "history reference count mismatch",
            ));
        }
        for (reference, record) in refs.iter().zip(history) {
            reference.verify(record.raw_bytes())?;
        }
        validate_history(history, objective)?;
        let (Record::Objective(o), Record::Contract(c), Record::Review(r)) =
            (objective.record(), contract.record(), review.record())
        else {
            return Err(Diagnostic::new(
                "record.tag",
                "",
                "wrong request subject kinds",
            ));
        };
        c.bind_objective(o)?;
        if r.objective != self.objective
            || r.contract != self.contract
            || r.outcome != Status::Aligned
        {
            return Err(Diagnostic::new(
                "review.missing",
                "/review",
                "request requires aligned review of exact objective and contract",
            ));
        }
        Ok(())
    }
}
