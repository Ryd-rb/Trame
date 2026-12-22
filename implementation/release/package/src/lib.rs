//! Chapter 18. Private, immutable copies. A valid closure has no authority.
//! Every consumer must separately check active trust, reverify and execute the
//! verified copy only. Model jobs have no directory or approval capabilities.
#![forbid(unsafe_code)]

mod directory;
pub mod invocation;
pub mod result;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
pub use trame_wire::Artifact;
use trame_wire::{parse_attachment, valid_id};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("package check failed: {0}")]
    Invalid(&'static str),
    #[error("profile or resource limit unsupported: {0}")]
    Unresolved(&'static str),
    #[error(transparent)]
    Transport(#[from] trame_wire::Diagnostic),
    #[error(transparent)]
    Compact(#[from] trame_wire::compact::Error),
    #[error(transparent)]
    Storage(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

fn require(ok: bool, message: &'static str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Error::Invalid(message))
    }
}

/// No missing nullable members, unknown keys, duplicate members or lossy conversion.
pub fn closed<T: DeserializeOwned + Serialize>(raw: &[u8]) -> Result<T> {
    if raw.len() > trame_wire::compact::LIMIT {
        return Err(Error::Unresolved("record exceeds reader capacity"));
    }
    let value = parse_attachment(raw)?;
    let parsed: T = trame_wire::compact::from_value(value.clone())?;
    require(
        trame_wire::compact::to_value(&parsed)? == value,
        "missing or non-roundtripping mandatory field",
    )?;
    Ok(parsed)
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub format: String,
    pub run: String,
    pub profile: String,
    pub request: Artifact,
    pub verdict: Artifact,
    pub subject: Artifact,
    pub policy: Artifact,
    pub admission: Artifact,
    pub objects: Vec<(String, u32)>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Ordinary,
    Trial,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Admission {
    pub format: String,
    pub run: String,
    pub profile: String,
    pub request: Artifact,
    pub verdict: Artifact,
    pub subject: Artifact,
    pub policy: Artifact,
    pub provenance: Artifact,
    pub replay: Artifact,
    pub mode: Mode,
    pub trial: Option<Artifact>,
}

fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn check_artifact(r: &Artifact) -> Result<()> {
    require(
        valid_id(&r.name) && r.bytes <= i32::MAX as u32 && digest(&r.sha256),
        "invalid artifact",
    )?;
    require(r.name != "manifest", "back reference to manifest")
}
fn um16(run: &str, profile: &str) -> Result<()> {
    require(valid_id(run), "invalid run")?;
    match profile {
        "um16" => Ok(()),
        "target" | "web-um16" | "web-app" | "specialized" => {
            Err(Error::Unresolved("profile requires its own verifier"))
        }
        _ => Err(Error::Invalid("unrecognized package profile")),
    }
}
fn ports(
    request: &Artifact,
    verdict: &Artifact,
    subject: &Artifact,
    policy: &Artifact,
) -> Result<()> {
    for (r, role) in [
        (request, "request"),
        (verdict, "verdict"),
        (subject, "binary"),
        (policy, "policy"),
    ] {
        check_artifact(r)?;
        require(r.name == role, "wrong role in outer package")?;
    }
    Ok(())
}
impl Manifest {
    pub fn parse(raw: &[u8]) -> Result<Self> {
        let m: Self = closed(raw)?;
        require(m.format == "trame.package/1", "manifest version")?;
        um16(&m.run, &m.profile)?;
        ports(&m.request, &m.verdict, &m.subject, &m.policy)?;
        check_artifact(&m.admission)?;
        require(m.admission.name == "admission", "admission role")?;
        require(
            !m.objects.is_empty()
                && m.objects
                    .iter()
                    .all(|(sha, n)| digest(sha) && *n <= i32::MAX as u32)
                && m.objects.windows(2).all(|p| p[0].0 < p[1].0),
            "object order or lengths",
        )?;
        Ok(m)
    }
}
impl Admission {
    pub fn parse(raw: &[u8]) -> Result<Self> {
        let a: Self = closed(raw)?;
        require(a.format == "trame.admission/1", "admission version")?;
        um16(&a.run, &a.profile)?;
        ports(&a.request, &a.verdict, &a.subject, &a.policy)?;
        check_artifact(&a.provenance)?;
        check_artifact(&a.replay)?;
        require(
            a.provenance.name == "provenance" && a.replay.name == "replay",
            "approval role",
        )?;
        require(
            (a.mode == Mode::Trial) == a.trial.is_some(),
            "trial evidence disposition",
        )?;
        if let Some(t) = &a.trial {
            check_artifact(t)?;
            require(t.name == "trial", "trial role")?;
        }
        Ok(a)
    }
    fn matches(&self, m: &Manifest) -> Result<()> {
        require(
            self.run == m.run
                && self.profile == m.profile
                && self.request == m.request
                && self.verdict == m.verdict
                && self.subject == m.subject
                && self.policy == m.policy,
            "admission does not bind outer package",
        )
    }
    fn children(&self) -> Vec<Artifact> {
        let mut refs = vec![
            self.request.clone(),
            self.verdict.clone(),
            self.subject.clone(),
            self.policy.clone(),
            self.provenance.clone(),
            self.replay.clone(),
        ];
        refs.extend(self.trial.clone());
        refs
    }
}

/// A host-installed decoder, selected independently of the package. Decode
/// exactly the role's closed schema or return an error, even for terminal roles.
/// This port grants no publication authority. Reuse across profiles requires a
/// new dispatcher and separate tests.
pub trait Dependencies {
    fn children(&self, parent: &Artifact, bytes: &[u8]) -> Result<Vec<Artifact>>;
}

/// Immutable approved-format graph, prior to checking credentials, model,
/// verdict, policy epoch, legal observations, and exact final-byte semantics.
#[derive(Clone)]
pub struct Closure {
    manifest: Manifest,
    admission: Admission,
    raw: Arc<[u8]>,
    reference: Artifact,
    by_role: BTreeMap<String, Artifact>,
    objects: BTreeMap<String, Arc<[u8]>>,
}
impl Closure {
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }
    pub fn admission(&self) -> &Admission {
        &self.admission
    }
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }
    pub fn reference(&self) -> &Artifact {
        &self.reference
    }
    pub fn binding(&self, role: &str) -> Result<&Artifact> {
        self.by_role.get(role).ok_or(Error::Invalid("unbound role"))
    }
    pub fn roles(&self) -> impl Iterator<Item = &Artifact> {
        self.by_role.values()
    }
    pub fn get(&self, role: &str) -> Result<&[u8]> {
        let r = self.binding(role)?;
        let b = self
            .objects
            .get(&r.sha256)
            .ok_or(Error::Invalid("absent object"))?;
        r.verify(b)?;
        Ok(b)
    }
    pub fn values(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.objects.iter().map(|(k, v)| (k.as_str(), v.as_ref()))
    }

    /// Build a manifest privately from an exact role map. Extra aliases are
    /// rejected, even when they happen to have identical backing data.
    pub fn assemble(
        mut by_name: BTreeMap<String, Vec<u8>>,
        schema: &dyn Dependencies,
    ) -> Result<Self> {
        let bytes = by_name
            .get("admission")
            .ok_or(Error::Invalid("missing admission"))?;
        let a = Admission::parse(bytes)?;
        let ar = Artifact::from_bytes("admission", bytes)?;
        let names = by_name.keys().cloned().collect::<BTreeSet<_>>();
        let mut objects = BTreeMap::new();
        let mut refs = BTreeMap::new();
        while let Some((name, b)) = by_name.pop_first() {
            let r = Artifact::from_bytes(&name, &b)?;
            if let Some(old) = objects.get(&r.sha256) {
                require(old == &b, "conflicting identical object IDs")?;
            } else {
                objects.insert(r.sha256.clone(), b);
            }
            refs.insert(name, r);
        }
        let m = Manifest {
            format: "trame.package/1".into(),
            run: a.run,
            profile: a.profile,
            request: a.request,
            verdict: a.verdict,
            subject: a.subject,
            policy: a.policy,
            admission: ar,
            objects: objects
                .iter()
                .map(|(s, b)| (s.clone(), b.len() as u32))
                .collect(),
        };
        let result = Self::check(trame_wire::compact::to_vec(&m)?, objects, schema)?;
        require(
            names.len() == result.by_role.len() && refs == result.by_role,
            "surplus or mismatched role",
        )?;
        Ok(result)
    }

    /// Verify the supplied manifest's exact bytes, all bytes indexed under it,
    /// and the separately reconstructed role graph. Iterative DFS avoids stack
    /// recursion on hostile graphs. Cycles are checked by role, not digest.
    pub fn check(
        raw: Vec<u8>,
        objects: BTreeMap<String, Vec<u8>>,
        schema: &dyn Dependencies,
    ) -> Result<Self> {
        let manifest = Manifest::parse(&raw)?;
        let reference = Artifact::from_bytes("manifest", &raw)?;
        require(manifest.objects.len() == objects.len(), "object count")?;
        let mut blobs = BTreeMap::new();
        for ((key, n), (name, bytes)) in manifest.objects.iter().zip(objects) {
            require(
                key == &name && bytes.len() == *n as usize,
                "unlisted object or byte count",
            )?;
            require(key != &reference.sha256, "manifest as object")?;
            require(
                Artifact::from_bytes("object", &bytes)?.sha256 == name,
                "object digest mismatch",
            )?;
            blobs.insert(name, Arc::<[u8]>::from(bytes));
        }
        let bytes = blobs
            .get(&manifest.admission.sha256)
            .ok_or(Error::Invalid("absent admission"))?;
        manifest.admission.verify(bytes)?;
        let admission = Admission::parse(bytes)?;
        admission.matches(&manifest)?;

        enum Visit {
            Enter(Artifact),
            Exit(String),
        }
        let mut stack = vec![Visit::Enter(manifest.admission.clone())];
        let mut by_role = BTreeMap::new();
        let mut active = BTreeSet::new();
        let mut found = BTreeSet::new();
        while let Some(visit) = stack.pop() {
            let r = match visit {
                Visit::Exit(name) => {
                    active.remove(&name);
                    continue;
                }
                Visit::Enter(r) => r,
            };
            check_artifact(&r)?;
            require(!active.contains(&r.name), "dependency cycle")?;
            if let Some(prev) = by_role.get(&r.name) {
                require(prev == &r, "inconsistent references to one role")?;
                continue;
            }
            let bytes = blobs
                .get(&r.sha256)
                .ok_or(Error::Invalid("missing dependency"))?;
            r.verify(bytes)?;
            found.insert(r.sha256.clone());
            let children = if r.name == "admission" {
                admission.children()
            } else {
                schema.children(&r, bytes)?
            };
            active.insert(r.name.clone());
            stack.push(Visit::Exit(r.name.clone()));
            stack.extend(children.into_iter().rev().map(Visit::Enter));
            by_role.insert(r.name.clone(), r);
        }
        require(found.len() == blobs.len(), "surplus object")?;
        Ok(Self {
            manifest,
            admission,
            raw: raw.into(),
            reference,
            by_role,
            objects: blobs,
        })
    }
}
