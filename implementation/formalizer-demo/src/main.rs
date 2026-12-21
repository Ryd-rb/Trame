//! Public, unscored development exercise. No secrets or approval authority.
#![forbid(unsafe_code)]
use serde_json::json;
use std::io::Write;
use trame_jobs::{
    Artifact, Binding, Budget, Job, ModelAdapter, Parsed, Proposal, Role, SealedContext, State,
};
use trame_platform::{Broker, Mode, Role as Owner};
use trame_wire::{Kind, Record};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const WORDS: &str = "For every unsigned 16-bit integer k, return the ordered triple (k, 65535 - k, 1) if k is less than 37, and (0, k, 0) otherwise. Use no external effects. Finish within 14 logical ticks.";
const SEMANTICS: &str = r#"UM16. The exact Contract object has fields format="um.contract/1", profile="UM16", objective (current objective ID), revision (history length), input="u16", outputs (three ordered expressions), effects=[], maxTicks (integer 1..64). All inputs k=0..65535. Expressions are unsigned 0..65535 integer literals, string "k", arrays ["add"|"sub"|"mul",E,E], or ["if",P,E,E]. P is ["lt"|"le"|"eq",E,E]. Mathematical integer arithmetic with no wrapping, lazy conditionals. Every final value fits u16. No external effects. Logical ticks include the return. Report zero-based half-open UTF-8 clause offsets in the decoded objective text. The profile supplies only defaults left unspecified by that text."#;
const POLICY: &[u8] =
    b"public-development-only, gpt-6.1-sol, separate high-effort sessions, no publication";
struct Input {
    job: Parsed<Job>,
    ctx: SealedContext,
}
fn setup(role: Role) -> Result<Input> {
    let d = tempfile::tempdir()?;
    let b = Broker::create(d.path().join("example.db"), [39; 32])?;
    let run = b.reserve("dev-pair-1", "dev-only", Mode::Example, 1)?;
    let objective = serde_json::to_vec(
        &json!({"format":"um.objective/1","id":"dev-triple","parent":null,"origin":"example","text":WORDS}),
    )?;
    let history = serde_json::to_vec(&[Artifact::from_bytes("objective", &objective)?])?;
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
    let job = trame_jobs::parse_job(&trame_jobs::frame(&serde_json::to_vec(&j)?)?)?;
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
fn compare(dir: &std::path::Path) -> Result<serde_json::Value> {
    let mut proposals = vec![];
    for (name, role) in [("author", Role::Author), ("critic", Role::Critic)] {
        let i = setup(role)?;
        let p = invoke(
            &i,
            &std::fs::read(dir.join(name).join("prompt.json"))?,
            &std::fs::read(dir.join(name).join("completion.json"))?,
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
        let expected = if k < 37 { [k, 65535 - k, 1] } else { [0, k, 0] };
        if terms.evaluate(k)? != expected || a.max_ticks != 14 || !a.effects.is_empty() {
            return Err(format!("public control discrepancy at {k}").into());
        }
    }
    Ok(
        json!({"format":"trame.development-pair/1","author":ar,"critic":br,"inputs":65536,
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
        [mode, path] if mode == "compare" => serde_json::to_vec(&compare(path.as_ref())?)?,
        _ => return Err("usage: trame-formalizer-demo prompt author|critic OR compare DIR".into()),
    };
    std::io::stdout().write_all(&out)?;
    Ok(())
}
