//! Protected, two-response UM16 meaning gate. The human-to-prose judgment is
//! fallible. Machine equivalence is checked separately by an installed binary.
#![forbid(unsafe_code)]
mod grounding;
pub mod intent;
mod pair;
mod seal;

use intent::Control;
pub use pair::Comparison;
pub use seal::{Authority, Decision, Isolation, Report, RoleReview, retain_transcript};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use trame_intake::{Conflict, Disposition, Frozen, Stop};
use trame_platform::{Role, Run, Snapshot, Workspace};
pub use trame_profile::UM16 as UM16_SEMANTICS;
use trame_wire::{Artifact, Kind, ParsedRecord, Record, Review, Status, parse_record};

pub type Result<T> = std::result::Result<T, Issue>;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Issue {
    pub disposition: Disposition,
    pub code: String,
    pub detail: String,
    pub input: Option<u16>,
    pub diagnostics: Vec<trame_jobs::Finding>,
}
impl std::fmt::Display for Issue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}
impl std::error::Error for Issue {}
impl Issue {
    fn with(status: Disposition, code: &str, detail: impl Into<String>) -> Self {
        Self {
            disposition: status,
            code: code.into(),
            detail: detail.into(),
            input: None,
            diagnostics: vec![],
        }
    }
    fn at(mut self, k: Option<u16>) -> Self {
        self.input = k;
        self
    }
    fn reject(code: &str, detail: impl Into<String>) -> Self {
        Self::with(Disposition::Reject, code, detail)
    }
    fn open(code: &str, detail: impl Into<String>) -> Self {
        Self::with(Disposition::Unresolved, code, detail)
    }
    fn stopped(code: &str, detail: impl Into<String>) -> Self {
        Self::with(Disposition::Stop, code, detail)
    }
    fn report(report: &Stop) -> Self {
        let d = &report.diagnostics()[0];
        Self::with(report.status(), &d.code, d.detail.clone()).at(d.input)
    }
}
impl From<trame_platform::Error> for Issue {
    fn from(e: trame_platform::Error) -> Self {
        use trame_platform::Error as E;
        match e {
            E::Missing | E::Storage(_) | E::Io(_) | E::Lock | E::Limit => {
                Self::open("alignment.store", e.to_string())
            }
            _ => Self::reject("alignment.store", e.to_string()),
        }
    }
}
impl From<trame_intake::Error> for Issue {
    fn from(e: trame_intake::Error) -> Self {
        use trame_intake::Error as E;
        match e {
            E::Weakening(s) => Self::stopped("intent.weakening", s),
            E::Store(e) => e.into(),
            E::Wire(e) => e.into(),
            E::Compact(e) => e.into(),
            E::Stopped => Self::stopped("intent.stopped", e.to_string()),
            _ => Self::reject("intent.invalid", e.to_string()),
        }
    }
}
impl From<trame_wire::Diagnostic> for Issue {
    fn from(e: trame_wire::Diagnostic) -> Self {
        if matches!(
            e.code.as_str(),
            "transport.size" | "transport.depth" | "contract.depth" | "contract.nodes"
        ) {
            Self::open(&e.code, e.detail).at(e.input)
        } else {
            Self::reject(&e.code, e.detail).at(e.input)
        }
    }
}
impl From<trame_jobs::Error> for Issue {
    fn from(e: trame_jobs::Error) -> Self {
        Self::open("alignment.proposal", e.to_string())
    }
}
impl From<trame_wire::compact::Error> for Issue {
    fn from(e: trame_wire::compact::Error) -> Self {
        if matches!(e.code, "transport.depth" | "transport.size") {
            Self::open(e.code, e.detail)
        } else {
            Self::reject(e.code, e.detail)
        }
    }
}
fn closed<T: DeserializeOwned + Serialize>(raw: &[u8]) -> Result<T> {
    let value = trame_wire::parse_attachment(raw)?;
    let parsed: T = trame_wire::compact::from_value(value.clone())?;
    if trame_wire::compact::to_value(&parsed)? != value {
        return Err(Issue::reject(
            "alignment.shape",
            "Record shape or missing nullable member.",
        ));
    }
    Ok(parsed)
}
fn verify_run(run: &Run, frozen: &Frozen) -> Result<()> {
    if run.id() != frozen.run_id() || run.mode() == trame_platform::Mode::Example {
        return Err(Issue::reject(
            "intent.run",
            "Wrong run or example-mode intake.",
        ));
    }
    for r in [frozen.reference(), frozen.history_ref(), frozen.log_ref()] {
        r.verify(&run.read_verified(&run.binding(&r.name)?)?)?;
    }
    // Both the supplied coordinator's run and the intake capability must be
    // open. A vault with a matching human history is not a stop override.
    match run.binding("stop") {
        Err(trame_platform::Error::Missing) => (),
        Ok(_) => return Err(Issue::report(&Stop::load(run)?)),
        Err(e) => return Err(e.into()),
    }
    frozen.ensure_open()?;
    Ok(())
}

/// Issue durable, witnessed stops even when the target profile cannot execute
/// the requested sort or unbounded integer operation. A nonmatch grants nothing.
pub fn screen(run: &Run, frozen: &Frozen, record_fields: &[&str]) -> Result<()> {
    verify_run(run, frozen)?;
    let text = &frozen.current().text;
    let stop = match intent::interval_intent(text) {
        Control::Conflict {
            exclusive_lower,
            inclusive_upper,
            ..
        } => Some(Stop::contradiction(
            frozen.reference().clone(),
            Conflict::IntegerInterval {
                exclusive_lower,
                inclusive_upper,
            },
        )?),
        _ => match intent::sort_intent(text, record_fields) {
            Control::Question {
                words,
                question,
                alternatives,
                example,
            } => Some(Stop::ambiguity(
                frozen.reference().clone(),
                &format!("“{words}” {question} {example}"),
                [&alternatives[0], &alternatives[1]],
                None,
            )?),
            Control::Open { goal } => Some(Stop::unresolved(frozen.reference().clone(), &goal)?),
            _ => None,
        },
    };
    if let Some(s) = stop {
        let saved = s.save(run);
        run.cancel()?;
        saved?;
        return Err(Issue::report(&s));
    }
    Ok(())
}

/// Compatible revisions need every earlier guarantee. The caller cannot
/// authorize a new objective by incrementing a counter.
pub fn preserve_sort(old: &intent::SortTerms, new: &intent::SortTerms) -> Result<()> {
    if let Control::Incompatible { explanation } = old.compare(new) {
        Err(Issue::stopped("intent.preservation", explanation))
    } else {
        Ok(())
    }
}

pub struct Agreement {
    run: Run,
    contract: ParsedRecord,
    independent: ParsedRecord,
    review: ParsedRecord,
    alignment: Artifact,
    semantics: Artifact,
    comparison: Comparison,
}
impl Agreement {
    pub fn run_id(&self) -> &str {
        self.run.id()
    }
    pub fn contract(&self) -> &ParsedRecord {
        &self.contract
    }
    pub fn independent(&self) -> &ParsedRecord {
        &self.independent
    }
    pub fn review(&self) -> &ParsedRecord {
        &self.review
    }
    pub fn comparison(&self) -> &Comparison {
        &self.comparison
    }
    pub fn alignment(&self) -> &Artifact {
        &self.alignment
    }
    pub fn check_replacement(&self, proposed: &ParsedRecord) -> Result<()> {
        if proposed.raw_bytes() != self.contract.raw_bytes() {
            return Err(Issue::stopped(
                "intent.frozen",
                "Use the exact original contract. A new revision needs a new signed review.",
            ));
        }
        Ok(())
    }
    pub fn ensure_current(&self) -> Result<()> {
        match self.run.binding("stop") {
            Err(trame_platform::Error::Missing) => (),
            Ok(_) => return Err(Issue::report(&Stop::load(&self.run)?)),
            Err(e) => return Err(e.into()),
        }
        for r in [
            self.contract.artifact("contract")?,
            self.review.artifact("review")?,
            self.independent.artifact("independent")?,
            self.alignment.clone(),
            self.semantics.clone(),
        ] {
            r.verify(&self.run.read_verified(&self.run.binding(&r.name)?)?)?;
        }
        Ok(())
    }
    /// Coordinator issues this grant to a private attempt. A program is not
    /// eligible merely because it was proposed through this capability.
    pub fn builder(&self) -> Result<Workspace> {
        self.ensure_current()?;
        let refs = ["contract", "semantics", "constraints", "regressions"]
            .map(|slot| self.run.binding(slot))
            .into_iter()
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(self.run.workspace(
            Role::Builder,
            &refs,
            &["source", "derivations", "tests", "builder-reply"],
        )?)
    }
}
fn store(run: &Run, workspace: &Workspace, name: &str, bytes: &[u8]) -> Result<Artifact> {
    match workspace.put_once(name, bytes) {
        Ok(_) => (),
        Err(trame_platform::Error::Occupied)
            if run.read_verified(&run.binding(name)?)? == bytes => {}
        Err(e) => return Err(e.into()),
    }
    Ok(Artifact::from_bytes(name, bytes)?)
}
