//! Public, unscored development exercise. No secrets or approval authority.
#![forbid(unsafe_code)]
use std::io::Write;
use trame_jobs::{
    Artifact, Binding, Budget, Job, ModelAdapter, Parsed, Proposal, Role, SealedContext, State,
};
use trame_platform::{Broker, Mode, Role as Owner};
use trame_wire::compact::value;
use trame_wire::{Kind, Record};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const WORDS: &str = "For every unsigned 16-bit integer k, return the ordered triple (k + 19, 172 - k, 0) if k is less than 173, and (0, 0, 2) otherwise. Use no external effects. Finish within 14 logical ticks.";
const SEMANTICS: &str = "UM16 compact transport 1. A Contract is a named record (format um.contract/1 profile UM16 objective ID revision N input u16 outputs [E E E] effects [] maxTicks T). Use the exact current objective ID, history length N and integer deadline T in 1..64. Each E is k, a literal 0..65535, [add E E], [sub E E], [mul E E] or [if P E E]. P is [lt E E], [le E E] or [eq E E]. Mathematical integers, no wrapping, lazy conditionals. Every final value fits u16 for all k=0..65535. No external effects. Ticks include return. Clause offsets are zero-based half-open UTF-8 byte ranges in the decoded text. Profile defaults apply only where the objective is silent.";
const POLICY: &[u8] =
    b"public-development-only, gpt-6.1-sol, separate high-effort sessions, no publication";
struct Input {
    job: Parsed<Job>,
    ctx: SealedContext,
}
fn setup(role: Role) -> Result<Input> {
    let d = tempfile::tempdir()?;
    let b = Broker::create(d.path().join("example.db"), [39; 32])?;
    let run = b.reserve("dev-pair-compact-1", "dev-only", Mode::Example, 1)?;
    let objective = trame_wire::compact::to_vec(
        &value!({"format":"um.objective/1","id":"dev-triple-compact","parent":null,"origin":"example","text":WORDS}),
    )?;
    let history = trame_wire::compact::to_vec(&[Artifact::from_bytes("objective", &objective)?])?;
    let mut refs = vec![];
    let mut inputs = vec![];
    for (name, bytes, producer) in [
        ("objective", objective.as_slice(), Owner::Example),
        ("history", &history, Owner::Example),
        ("semantics", SEMANTICS.as_bytes(), Owner::Coordinator),
    ] {
        let r = run
            .workspace(producer, &[], &[name])?
            .put_once(name, bytes)?;
        refs.push(r);
        inputs.push(Binding {
            port: name.into(),
            value: Artifact::from_bytes(name, bytes)?,
        });
    }
    let (actor, id) = match role {
        Role::Author => (Owner::Author, "dev-author"),
        Role::Critic => (Owner::Critic, "dev-critic"),
        _ => return Err("unexpected role".into()),
    };
    let j = Job {
        format: "trame.job/1".into(),
        run: run.id().into(),
        job: id.into(),
        role,
        attempt: 1,
        profile: "um16".into(),
        policy: Artifact::from_bytes("policy", POLICY)?,
        inputs,
        limit: Budget {
            input_tokens: 32768,
            output_tokens: 8192,
            tool_calls: 2,
            wall_ms: 180000,
            memory_mi_b: 4096,
        },
    };
    let job = trame_jobs::parse_job(&trame_jobs::frame(&trame_wire::compact::to_vec(&j)?)?)?;
    let ctx = SealedContext::new(
        job.record(),
        run.workspace(actor, &refs, &[])?.snapshot()?,
        &[],
    )?;
    Ok(Input { job, ctx })
}
fn author() -> trame_author::ModelEvidence {
    trame_author::ModelEvidence {
        model: "gpt-6.1-sol".into(),
        version: "gpt-6.1-sol".into(),
        sampling: "high effort, host defaults".into(),
        lineage: "shared Codex family, separate development contexts".into(),
    }
}
fn critic() -> trame_critic::ModelProfile {
    trame_critic::ModelProfile {
        model: "gpt-6.1-sol".into(),
        family: "shared Codex family, separate development contexts".into(),
        sampling: "high effort, host defaults".into(),
        prompt_revision: "critic-prompt-1".into(),
    }
}
fn prompt(i: &Input) -> Result<Vec<u8>> {
    Ok(match i.job.record().role {
        Role::Author => trame_author::prompt(i.job.record(), &i.ctx, &author())?,
        Role::Critic => trame_critic::prompt_bytes(&i.job, &i.ctx, &critic())?,
        _ => return Err("unknown role".into()),
    })
}
struct Completion<'a> {
    prompt: &'a [u8],
    response: &'a [u8],
}
impl Completion<'_> {
    fn replay(&self, bytes: &[u8]) -> trame_jobs::Result<Vec<u8>> {
        if self.prompt != bytes {
            return Err(trame_jobs::Error::Invalid("stale prompt"));
        }
        Ok(self.response.to_vec())
    }
}
impl trame_author::CompletionPort for Completion<'_> {
    fn complete(&mut self, bytes: &[u8]) -> trame_jobs::Result<Vec<u8>> {
        self.replay(bytes)
    }
}
#[derive(Default)]
struct Log(Vec<(trame_author::RecordKind, Vec<u8>)>);
impl trame_author::Retainer for Log {
    fn retain(&mut self, kind: trame_author::RecordKind, bytes: &[u8]) -> trame_jobs::Result<()> {
        self.0.push((kind, bytes.to_vec()));
        Ok(())
    }
}
fn invoke(i: &Input, submitted: &[u8], response: &[u8]) -> Result<Proposal> {
    if prompt(i)? != submitted {
        return Err("development prompt no longer matches".into());
    }
    let port = Completion {
        prompt: submitted,
        response,
    };
    let p = match i.job.record().role {
        Role::Author => {
            let mut adapter = trame_author::AuthorAdapter::new(port, Log::default(), author())?;
            let result = adapter.generate(&i.job, &i.ctx)?;
            let (_, log) = adapter.into_parts();
            if log.0.len() != 3 || log.0[0].1 != submitted || log.0[1].1 != response {
                return Err("author retention failed".into());
            }
            result
        }
        Role::Critic => {
            let mut adapter =
                trame_critic::CriticAdapter::new(critic(), |bytes: &[u8]| port.replay(bytes));
            let result = adapter.generate(&i.job, &i.ctx)?;
            let log = &adapter.attempts()[0];
            if log.prompt != submitted
                || log.raw_completion.as_deref() != Some(response)
                || log.proposal.is_none()
            {
                return Err("critic retention failed".into());
            }
            result
        }
        _ => return Err("unsupported role".into()),
    };
    let reply = trame_jobs::parse_reply(&p.reply_frame, i.job.record())?;
    if reply.record().state != State::Proposed || reply.record().outputs.len() != p.artifacts.len()
    {
        return Err("this exercise requires two complete proposals".into());
    }
    for b in &reply.record().outputs {
        let mut matches = p.artifacts.iter().filter(|o| o.port == b.port);
        b.value
            .verify(&matches.next().ok_or("missing output")?.bytes)?;
        if matches.next().is_some()
            || trame_jobs::output_name(i.job.record().role, &b.port)? != b.value.name
        {
            return Err("wrong role binding".into());
        }
    }
    Ok(p)
}
fn compare(dir: &std::path::Path) -> Result<trame_wire::compact::Value> {
    let mut proposals = vec![];
    for (name, role) in [("author", Role::Author), ("critic", Role::Critic)] {
        let i = setup(role)?;
        let p = invoke(
            &i,
            &std::fs::read(dir.join(name).join("prompt.trc"))?,
            &std::fs::read(dir.join(name).join("completion.trc"))?,
        )?;
        let raw = &p
            .artifacts
            .iter()
            .find(|o| o.port == "contract")
            .ok_or("contract")?
            .bytes;
        let record = trame_wire::parse_record(Kind::Contract, raw)?;
        let Record::Contract(c) = record.record() else {
            return Err("wrong contract type".into());
        };
        proposals.push((c.clone(), Artifact::from_bytes(name, raw)?));
    }
    let [(a, ar), (b, br)] = proposals.as_slice() else {
        return Err("pair missing".into());
    };
    if a.objective != b.objective
        || a.revision != b.revision
        || a.input != b.input
        || a.effects != b.effects
        || a.max_ticks != b.max_ticks
        || trame_critic::compare_contracts(b, a)?.is_some()
    {
        return Err("independent proposals differ".into());
    }
    let terms = a.terms()?;
    for k in 0..=u16::MAX {
        let expected = if k < 173 {
            [k + 19, 172 - k, 0]
        } else {
            [0, 0, 2]
        };
        if terms.evaluate(k)? != expected || a.max_ticks != 14 || !a.effects.is_empty() {
            return Err(format!("public control discrepancy at {k}").into());
        }
    }
    Ok(
        value!({"format":"trame.development-pair/1","author":ar,"critic":br,"inputs":65536,
        "maxTicks":a.max_ticks,"agreement":true,"sharedModelLineage":true,"trial":false,"released":null}),
    )
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let out = match args.as_slice() {
        [mode, role] if mode == "prompt" => prompt(&setup(match role.as_str() {
            "author" => Role::Author,
            "critic" => Role::Critic,
            _ => return Err("role".into()),
        })?)?,
        [mode, path] if mode == "compare" => trame_wire::compact::to_vec(&compare(path.as_ref())?)?,
        _ => return Err("usage: trame-formalizer-demo prompt author|critic OR compare DIR".into()),
    };
    std::io::stdout().write_all(&out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("development")
    }

    #[test]
    fn both_live_development_responses_replay_without_publication() {
        let report = compare(&data()).unwrap();
        assert_eq!(report["inputs"], 65536);
        assert_eq!(report["maxTicks"], 14);
        assert_eq!(report["agreement"], true);
        assert_eq!(report["trial"], false);
        assert!(report["released"].is_null());
    }

    #[test]
    fn equal_inputs_do_not_make_replies_interchangeable() {
        let a = setup(Role::Author).unwrap();
        let b = setup(Role::Critic).unwrap();
        assert_eq!(a.job.record().inputs, b.job.record().inputs);
        assert_ne!(a.job.record().job, b.job.record().job);
        let author = std::fs::read(data().join("author/completion.trc")).unwrap();
        let critic = std::fs::read(data().join("critic/completion.trc")).unwrap();
        assert!(invoke(&a, &prompt(&a).unwrap(), &critic).is_err());
        assert!(invoke(&b, &prompt(&b).unwrap(), &author).is_err());
        assert!(invoke(&a, &prompt(&b).unwrap(), &author).is_err());
        let mut stale = prompt(&b).unwrap();
        stale.push(b' ');
        assert!(invoke(&b, &stale, &critic).is_err());
    }

    #[test]
    fn changed_time_and_omitted_cases_do_not_pass() {
        let root = data();
        let dir = tempfile::tempdir().unwrap();
        for actor in ["author", "critic"] {
            let d = dir.path().join(actor);
            std::fs::create_dir(&d).unwrap();
            for name in ["prompt.trc", "completion.trc"] {
                std::fs::copy(root.join(actor).join(name), d.join(name)).unwrap();
            }
        }
        let a = dir.path().join("author/completion.trc");
        let b = dir.path().join("critic/completion.trc");
        let original = std::fs::read(&a).unwrap();
        let mut value = trame_wire::parse_attachment(&original).unwrap();
        value["contract"]["maxTicks"] = value!(15);
        std::fs::write(&a, trame_wire::compact::to_vec(&value).unwrap()).unwrap();
        assert!(compare(dir.path()).is_err());
        std::fs::write(&a, original).unwrap();
        let mut value = trame_wire::parse_attachment(&std::fs::read(&b).unwrap()).unwrap();
        value["challenges"] = value!([]);
        std::fs::write(&b, trame_wire::compact::to_vec(&value).unwrap()).unwrap();
        assert!(compare(dir.path()).is_err());
    }
}
