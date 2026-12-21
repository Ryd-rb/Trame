//! Stdin-only, non-scored development port. No provider or release authority.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{Read, Write};
use trame_author::*;
use trame_jobs::*;
use trame_platform::{Broker, Mode, Role as StoreRole};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Request {
    objective_text: String,
    completion: Option<Value>,
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut raw = Vec::new();
    std::io::stdin()
        .take((MAX_RECORD + 1) as u64)
        .read_to_end(&mut raw)?;
    if raw.len() > MAX_RECORD {
        return Err("oversized request".into());
    }
    let value = trame_wire::parse_attachment(&raw)?;
    let request: Request = serde_json::from_value(value.clone())?;
    if serde_json::to_value(&request)? != value {
        return Err("request shape or missing nullable member".into());
    }
    let dir = tempfile::tempdir()?;
    let broker = Broker::create(dir.path().join("development.db"), [19; 32])?;
    let run = broker.reserve("synthetic-author", "non-scored", Mode::Example, 1)?;
    let objective = serde_json::to_vec(
        &json!({"format":"um.objective/1","id":"root","parent":null,"origin":"example","text":request.objective_text}),
    )?;
    trame_wire::parse_record(trame_wire::Kind::Objective, &objective)?;
    let history = serde_json::to_vec(&vec![Artifact::from_bytes("objective", &objective)?])?;
    let semantics = b"UM16 chapter 02: input all integers k=0..65535; ordered three u16 results; exact integer arithmetic add/sub/mul, conditionals if with le/lt/eq; no implicit wrapping; effects empty; default 64 logical ticks, stricter explicit bound preserved; 255 total nodes, 32-node depth. Contract fields format=um.contract/1 profile=UM16 revision=1 objective=root input=u16 outputs=[E,E,E] maxTicks=1..64 effects=[]. E is unsigned literal 0..65535, string k, or [add|sub|mul,E,E], or [if,P,E,E]; P=[le|lt|eq,E,E].".to_vec();
    let mut refs = vec![];
    for (name, bytes, role) in [
        ("objective", objective, StoreRole::Example),
        ("history", history, StoreRole::Example),
        ("semantics", semantics, StoreRole::Coordinator),
    ] {
        refs.push(run.workspace(role, &[], &[name])?.put_once(name, &bytes)?);
    }
    let job = Job {
        format: "trame.job/1".into(),
        run: run.id().into(),
        job: "author-development".into(),
        role: Role::Author,
        attempt: 1,
        profile: "um16".into(),
        policy: Artifact::from_bytes(
            "policy",
            b"synthetic-only; no certification or release authority",
        )?,
        inputs: refs
            .iter()
            .map(|r| Binding {
                port: r.name.clone(),
                value: Artifact {
                    name: r.name.clone(),
                    bytes: r.bytes,
                    sha256: r.sha256.clone(),
                },
            })
            .collect(),
        limit: Budget {
            input_tokens: 16000,
            output_tokens: 8000,
            tool_calls: 0,
            wall_ms: 60000,
            memory_mi_b: 256,
        },
    };
    let context = SealedContext::new(&job, run.snapshot(&refs)?, &[])?;
    let evidence = ModelEvidence {
        model: "external-development-service".into(),
        version: "host-supplied-separately".into(),
        sampling: "host-recorded-separately".into(),
        lineage: "separate-author-session; no blind-trial claim".into(),
    };
    let prompt = prompt(&job, &context, &evidence)?;
    let output = if let Some(completion) = request.completion {
        let raw_completion = if let Value::String(text) = completion {
            text.into_bytes()
        } else {
            serde_json::to_vec(&completion)?
        };
        // The stdout result retains the supplied development response and prompt;
        // production calls use AuthorAdapter with a durable Retainer instead.
        match parse_completion(&job, &context, &raw_completion) {
            Ok(proposal) => {
                json!({"format":"trame.author-development/1","scored":false,"prompt":serde_json::from_slice::<Value>(&prompt)?,"rawCompletion":raw_completion,"proposal":proposal})
            }
            Err(error) => {
                json!({"format":"trame.author-development/1","scored":false,"prompt":serde_json::from_slice::<Value>(&prompt)?,"rawCompletion":raw_completion,"error":error.to_string()})
            }
        }
    } else {
        serde_json::from_slice(&prompt)?
    };
    std::io::stdout().write_all(&serde_json::to_vec(&output)?)?;
    Ok(())
}
