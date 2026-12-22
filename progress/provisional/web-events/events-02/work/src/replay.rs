//! Deterministic development sessions. External policy authentication and globally
//! fresh instance allocation remain environmental obligations, never source rights.
use crate::{App, Error, Input, Result, Runtime, Snapshot, Ticket, err, required_option};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use trame_compact::Value;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    pub id: String,
    pub kind: String,
    pub scope: String,
}
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Operation {
    Initialize,
    Admit,
    Step,
    Drain,
    Suspend,
    Resume,
    Cancel,
    Complete,
    Dispose,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub sequence: u64,
    pub instance: u64,
    pub generation: u64,
    pub operation: Operation,
    #[serde(deserialize_with = "required_option")]
    pub route: Option<usize>,
    pub value: Value,
    #[serde(deserialize_with = "required_option")]
    pub ticket: Option<Ticket>,
    #[serde(deserialize_with = "required_option")]
    pub status: Option<u16>,
}
impl Action {
    fn validate(&self) -> Result<()> {
        let shape = match self.operation {
            Operation::Admit => {
                self.route.is_some()
                    && self.ticket.is_none()
                    && self.status.is_none()
                    && matches!(self.value, Value::Null | Value::String(_) | Value::Bool(_))
            }
            Operation::Cancel => {
                self.route.is_none()
                    && self.value.is_null()
                    && self.ticket.is_some()
                    && self.status.is_none()
            }
            Operation::Complete => {
                self.route.is_none()
                    && self.value.is_null()
                    && self.ticket.is_some()
                    && self.status.is_some()
            }
            _ => {
                self.route.is_none()
                    && self.value.is_null()
                    && self.ticket.is_none()
                    && self.status.is_none()
            }
        };
        if !shape {
            return err("action payload does not match operation");
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Outcome {
    Applied,
    Idle,
    Stale,
    Rejected(String),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Observation {
    pub sequence: u64,
    pub outcome: Outcome,
    pub snapshot: Snapshot,
}
/// A checked delivery envelope. Invalid envelope/shape is rejected before runtime
/// access; a valid envelope consumes its sequence even for a specified rejection.
pub struct Session {
    runtime: Runtime,
    next_sequence: u64,
}
impl Session {
    pub fn new(app: App, instance: u64, grants: &[Grant]) -> Result<Self> {
        let mut granted = vec![false; app.capabilities.len()];
        let mut seen = BTreeSet::new();
        for g in grants {
            if !seen.insert(g.id.clone()) {
                return err("duplicate environmental grant");
            }
            let Some((i, c)) = app
                .capabilities
                .iter()
                .enumerate()
                .find(|(_, c)| c.id == g.id)
            else {
                return err("unknown environmental grant");
            };
            if c.kind != g.kind || c.scope != g.scope {
                return err("grant operation/scope mismatch");
            }
            granted[i] = true;
        }
        Ok(Self {
            runtime: Runtime::new(app, instance, granted)?,
            next_sequence: 1,
        })
    }
    pub fn snapshot(&self) -> Snapshot {
        self.runtime.snapshot()
    }
    pub fn dispatch(&mut self, action: &Action) -> Result<Observation> {
        action.validate()?;
        if action.sequence != self.next_sequence
            || action.instance != self.runtime.instance
            || action.generation != self.runtime.generation
        {
            return err("session sequence, instance or generation mismatch");
        }
        let next = self
            .next_sequence
            .checked_add(1)
            .ok_or_else(|| Error("session sequence exhausted".into()))?;
        self.next_sequence = next;
        let r = &mut self.runtime;
        let outcome: Result<Outcome> = match action.operation {
            Operation::Initialize => r.initialize().map(|()| Outcome::Applied),
            Operation::Admit => {
                let input = match &action.value {
                    Value::Null => Input::Null,
                    Value::Bool(v) => Input::Bool(*v),
                    Value::String(v) => Input::Text(v.clone()),
                    _ => unreachable!("shape validated"),
                };
                r.admit(action.route.expect("shape validated"), input)
                    .map(|()| Outcome::Applied)
            }
            Operation::Step => r
                .step_one()
                .map(|v| if v { Outcome::Applied } else { Outcome::Idle }),
            Operation::Drain => r.drain().map(|()| Outcome::Applied),
            Operation::Suspend => r.suspend().map(|()| Outcome::Applied),
            Operation::Resume => r.resume().map(|()| Outcome::Applied),
            Operation::Cancel => r
                .cancel(action.ticket.expect("shape validated"))
                .map(|()| Outcome::Applied),
            Operation::Complete => r
                .complete(
                    action.ticket.expect("shape validated"),
                    action.status.expect("shape validated"),
                )
                .map(|v| if v { Outcome::Applied } else { Outcome::Stale }),
            Operation::Dispose => r.dispose().map(|()| Outcome::Applied),
        };
        Ok(Observation {
            sequence: action.sequence,
            outcome: outcome.unwrap_or_else(|e| Outcome::Rejected(e.0)),
            snapshot: r.snapshot(),
        })
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    format: String,
    instance: u64,
    generation: u64,
    source: String,
    grants: Vec<Grant>,
    actions: Vec<Action>,
}
/// One bounded compact record, with original bytes retained separately from its
/// semantic interpretation. No canonicalization is used for replay identity.
pub struct Replay {
    bytes: Vec<u8>,
    record: Record,
}
impl Replay {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if !bytes.starts_with(b"!1 ") {
            return err("expected !1 session record");
        }
        let record: Record = trame_compact::from_slice(bytes).map_err(|e| Error(e.to_string()))?;
        if record.format != "trame.web-event-session/1"
            || record.instance == 0
            || record.generation != 1
        {
            return err("unsupported session version or identity");
        }
        let app = App::parse(record.source.as_bytes())?;
        Session::new(app, record.instance, &record.grants)?;
        for (i, a) in record.actions.iter().enumerate() {
            a.validate()?;
            if a.sequence != i as u64 + 1
                || a.instance != record.instance
                || a.generation != record.generation
            {
                return err("noncontiguous or mismatched replay envelope");
            }
        }
        Ok(Self {
            bytes: bytes.to_vec(),
            record,
        })
    }
    pub fn original_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn source_bytes(&self) -> &[u8] {
        self.record.source.as_bytes()
    }
    pub fn run(&self) -> Result<Vec<Observation>> {
        let mut session = Session::new(
            App::parse(self.source_bytes())?,
            self.record.instance,
            &self.record.grants,
        )?;
        self.record
            .actions
            .iter()
            .map(|a| session.dispatch(a))
            .collect()
    }
}
