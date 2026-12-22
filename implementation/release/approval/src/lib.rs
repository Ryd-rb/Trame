//! External authority log for a private installation. No signing key, network,
//! registry discovery, worker input, or executable dispatch is defined here.
//! The caller independently verifies the full package and current trust state.
#![forbid(unsafe_code)]
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use trame_package::{Artifact, Mode, closed};
use trame_wire::valid_id;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid approval evidence: {0}")]
    Invalid(&'static str),
    #[error("current authority unavailable: {0}")]
    Missing(&'static str),
    #[error("recheck required: {0}")]
    Stale(&'static str),
    #[error(transparent)]
    Transport(#[from] trame_package::Error),
    #[error(transparent)]
    Wire(#[from] trame_wire::Diagnostic),
    #[error(transparent)]
    Compact(#[from] trame_wire::compact::Error),
}
pub type Result<T> = std::result::Result<T, Error>;
fn require(ok: bool, why: &'static str) -> Result<()> {
    if ok { Ok(()) } else { Err(Error::Invalid(why)) }
}
fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}
fn port(r: &Artifact, name: &'static str) -> Result<()> {
    require(
        r.name == name && (1..=i32::MAX as u32).contains(&r.bytes) && digest(&r.sha256),
        name,
    )
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Domain {
    Development,
    Operational,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Intake,
    Meaning,
    Challenger,
    Checker,
    Replay,
    Publisher,
    Scorer,
}
const COMMON: [Role; 6] = [
    Role::Intake,
    Role::Meaning,
    Role::Challenger,
    Role::Checker,
    Role::Replay,
    Role::Publisher,
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Principal {
    pub role: Role,
    pub actor: String,
    pub public: [u8; 32],
}
/// Installed out-of-band. The worker list is the authenticated host inventory
/// of identities that may propose evidence but must never attest a release.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Configuration {
    pub format: String,
    pub domain: Domain,
    pub principals: Vec<Principal>,
    pub workers: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Head {
    pub run: String,
    pub destination: String,
    pub epoch: u32,
    pub mode: Mode,
    pub revision: u32,
    pub objective: Artifact,
    pub history: Artifact,
    pub contract: Artifact,
    pub policy: Artifact,
    pub model: Artifact,
    pub tools: Artifact,
    pub checker: Artifact,
    pub environment: Artifact,
}
impl Head {
    fn validate(&self) -> Result<()> {
        require(
            valid_id(&self.run)
                && valid_id(&self.destination)
                && (1..=i32::MAX as u32).contains(&self.epoch)
                && (1..=i32::MAX as u32).contains(&self.revision),
            "active run identity",
        )?;
        for (r, name) in [
            (&self.objective, "objective"),
            (&self.history, "history"),
            (&self.contract, "contract"),
            (&self.policy, "policy"),
            (&self.model, "model"),
            (&self.tools, "tools"),
            (&self.checker, "checker"),
            (&self.environment, "environment"),
        ] {
            port(r, name)?;
        }
        Ok(())
    }
}
/// Regenerate from a newly checked immutable closure. The external signature
/// can bind the final manifest because it is not embedded inside the closure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    pub head: Head,
    pub request: Artifact,
    pub verdict: Artifact,
    pub subject: Artifact,
    pub provenance: Artifact,
    pub replay: Artifact,
    pub trial: Option<Artifact>,
    pub admission: Artifact,
    pub manifest: Artifact,
}
impl Subject {
    pub fn from_closure(
        c: &trame_package::Closure,
        destination: &str,
        epoch: u32,
        revision: u32,
    ) -> Result<Self> {
        let m = c.manifest();
        let a = c.admission();
        require(m.profile == "um16", "wrong approval profile")?;
        let subject = Self {
            head: Head {
                run: m.run.clone(),
                destination: destination.into(),
                epoch,
                mode: a.mode,
                revision,
                objective: c.binding("objective")?.clone(),
                history: c.binding("history")?.clone(),
                contract: c.binding("contract")?.clone(),
                policy: m.policy.clone(),
                model: c.binding("model")?.clone(),
                tools: c.binding("tools")?.clone(),
                checker: c.binding("checker")?.clone(),
                environment: c.binding("environment")?.clone(),
            },
            request: m.request.clone(),
            verdict: m.verdict.clone(),
            subject: m.subject.clone(),
            provenance: a.provenance.clone(),
            replay: a.replay.clone(),
            trial: a.trial.clone(),
            admission: m.admission.clone(),
            manifest: c.reference().clone(),
        };
        subject.validate()?;
        Ok(subject)
    }
    fn validate(&self) -> Result<()> {
        self.head.validate()?;
        for (r, name) in [
            (&self.request, "request"),
            (&self.verdict, "verdict"),
            (&self.subject, "binary"),
            (&self.provenance, "provenance"),
            (&self.replay, "replay"),
            (&self.admission, "admission"),
            (&self.manifest, "manifest"),
        ] {
            port(r, name)?;
        }
        require(
            self.trial.is_some() == (self.head.mode == Mode::Trial),
            "trial mode mismatch",
        )?;
        if let Some(t) = &self.trial {
            port(t, "trial")?;
        }
        Ok(())
    }
    fn roles(&self) -> impl Iterator<Item = Role> {
        COMMON
            .into_iter()
            .chain(self.trial.is_some().then_some(Role::Scorer))
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Control {
    pub commitment: String,
    pub disposition: String,
    pub synthesized: bool,
    pub published: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Trial {
    pub format: String,
    pub run: String,
    pub request: Artifact,
    pub verdict: Artifact,
    pub subject: Artifact,
    pub isolated: bool,
    pub score_commitment: String,
    pub inputs: u32,
    pub agreed: bool,
    pub ambiguity: Control,
    pub contradiction: Control,
}
impl Trial {
    fn check(&self, s: &Subject) -> Result<()> {
        self.check_subject(&s.head.run, &s.request, &s.verdict, &s.subject)
    }

    /// Validate the redacted disposition before retaining it. Only a separate
    /// current authority check can issue a permit for this exact trial.
    pub fn check_subject(
        &self,
        run: &str,
        request: &Artifact,
        verdict: &Artifact,
        subject: &Artifact,
    ) -> Result<()> {
        require(
            self.format == "trame.trial/1"
                && self.run == run
                && &self.request == request
                && &self.verdict == verdict
                && &self.subject == subject
                && self.isolated
                && self.agreed
                && self.inputs == 65536,
            "private score or isolation",
        )?;
        let mut unique = BTreeSet::new();
        for commitment in [
            &self.score_commitment,
            &self.ambiguity.commitment,
            &self.contradiction.commitment,
        ] {
            require(
                digest(commitment) && unique.insert(commitment),
                "missing or repeated evaluator commitment",
            )?;
        }
        for (control, status) in [
            (&self.ambiguity, "ask_human"),
            (&self.contradiction, "stop"),
        ] {
            require(
                control.disposition == status && !control.synthesized && !control.published,
                "failed mandatory stop control",
            )?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signature {
    pub role: Role,
    pub actor: String,
    pub signature: Vec<u8>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Approvals {
    pub format: String,
    pub subject: Subject,
    pub signatures: Vec<Signature>,
}
#[derive(Serialize)]
struct Message<'a> {
    format: &'static str,
    domain: Domain,
    authorities: &'a Artifact,
    role: Role,
    actor: &'a str,
    subject: &'a Subject,
}
pub struct Installed {
    domain: Domain,
    identity: Artifact,
    roles: BTreeMap<Role, Principal>,
}
/// Exact scope and immutable binding only. This does not confer authority to
/// write files. The protected host must check again at the visibility point.
pub struct Permit<'a> {
    domain: Domain,
    subject: &'a Subject,
}
impl Permit<'_> {
    pub fn subject(&self) -> &Subject {
        self.subject
    }
    pub fn domain(&self) -> Domain {
        self.domain
    }
}
impl Installed {
    /// Use only the protected installation store. The host chooses the domain
    /// and exact configuration digest independently from a package or worker.
    pub fn new(domain: Domain, approved: &Artifact, raw: &[u8]) -> Result<Self> {
        port(approved, "authorities")?;
        approved.verify(raw)?;
        let c: Configuration = closed(raw)?;
        require(
            c.format == "trame.authorities/1" && c.domain == domain,
            "wrong authority domain",
        )?;
        let mut actors = BTreeSet::new();
        let mut keys = BTreeSet::new();
        let mut roles = BTreeMap::new();
        require(!c.workers.is_empty(), "no worker inventory")?;
        for worker in c.workers {
            require(
                valid_id(&worker) && actors.insert(worker),
                "duplicate worker identity",
            )?;
        }
        for p in c.principals {
            require(
                valid_id(&p.actor)
                    && actors.insert(p.actor.clone())
                    && keys.insert(p.public)
                    && p.public != [0; 32]
                    && roles.insert(p.role, p).is_none(),
                "overlapping principal or credential",
            )?;
        }
        if !COMMON.iter().all(|role| roles.contains_key(role)) {
            return Err(Error::Missing("authority roster"));
        }
        Ok(Self {
            domain,
            identity: approved.clone(),
            roles,
        })
    }
    /// The external signer independently derives the expected subject and
    /// prerequisites of its role. Never sign a submitted unchecked statement.
    pub fn message(&self, role: Role, s: &Subject) -> Result<Vec<u8>> {
        s.validate()?;
        require(s.roles().any(|r| r == role), "unexpected approval role")?;
        let p = self.roles.get(&role).ok_or(Error::Missing("authority"))?;
        Ok(trame_wire::compact::to_vec(&Message {
            format: "trame.approval/1",
            domain: self.domain,
            authorities: &self.identity,
            role,
            actor: &p.actor,
            subject: s,
        })?)
    }
    /// Pass None for absent live authority/state or withheld external evidence.
    /// A valid older signature may never stand in for the current trusted head.
    pub fn check<'a>(
        &self,
        current: Option<&Head>,
        expected: &'a Subject,
        records: Option<&[u8]>,
        trial: Option<&[u8]>,
    ) -> Result<Permit<'a>> {
        expected.validate()?;
        if current.ok_or(Error::Missing("current head"))? != &expected.head {
            return Err(Error::Stale("head or dependency changed"));
        }
        let approvals: Approvals =
            closed(records.ok_or(Error::Missing("external publication log"))?)?;
        require(
            approvals.format == "trame.approvals/1" && approvals.subject == *expected,
            "different approved package",
        )?;
        match (&expected.trial, trial) {
            (Some(reference), Some(bytes)) => {
                reference.verify(bytes)?;
                closed::<Trial>(bytes)?.check(expected)?;
            }
            (Some(_), None) => return Err(Error::Missing("redacted evaluator decision")),
            (None, Some(_)) => {
                return Err(Error::Invalid("trial attached to ordinary installation"));
            }
            (None, None) => (),
        }
        let mut pending: BTreeSet<_> = expected.roles().collect();
        for sig in approvals.signatures {
            require(pending.remove(&sig.role), "repeated or unauthorized role")?;
            let principal = self
                .roles
                .get(&sig.role)
                .ok_or(Error::Missing("uninstalled role"))?;
            require(sig.actor == principal.actor, "actor substitution")?;
            UnparsedPublicKey::new(&ED25519, principal.public)
                .verify(&self.message(sig.role, expected)?, &sig.signature)
                .map_err(|_| Error::Invalid("approval signature"))?;
        }
        if !pending.is_empty() {
            return Err(Error::Missing("independent approval"));
        }
        Ok(Permit {
            domain: self.domain,
            subject: expected,
        })
    }
}
