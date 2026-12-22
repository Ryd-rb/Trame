//! Stdin-only, non-scored development port. No provider or release authority.
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use trame_author::*;
use trame_jobs::*;
use trame_platform::{Broker, Mode, Role as StoreRole};
use trame_wire::compact::{Value, value};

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
    let request: Request = trame_wire::compact::from_value(value.clone())?;
    if trame_wire::compact::to_value(&request)? != value {
        return Err("request shape or missing nullable member".into());
    }
    let dir = tempfile::tempdir()?;
    let broker = Broker::create(dir.path().join("development.db"), [19; 32])?;
    let run = broker.reserve("synthetic-author", "non-scored", Mode::Example, 1)?;
    let objective = trame_wire::compact::to_vec(
        &value!({"format":"um.objective/1","id":"root","parent":null,"origin":"example","text":request.objective_text}),
    )?;
    trame_wire::parse_record(trame_wire::Kind::Objective, &objective)?;
    let history =
        trame_wire::compact::to_vec(&vec![Artifact::from_bytes("objective", &objective)?])?;
    let semantics = b"UM16 chapter 02. E is k, 0..65535, [add E E], [sub E E], [mul E E] or [if P E E]. P is [le E E], [lt E E] or [eq E E]. Lazy conditionals, integer arithmetic, up to 255 total nodes, 32-node depth. All results fit unsigned 16 bits. Root objective id root, revision 1.".to_vec();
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
        let raw_completion = match completion {
            Value::String(text) => text,
            v @ Value::Object(_) => trame_wire::compact::to_string(&v)?,
            _ => return Err("expected a completion record or its exact text".into()),
        };
        // The stdout result retains the supplied development response and prompt;
        // production calls use AuthorAdapter with a durable Retainer instead.
        match parse_completion(&job, &context, raw_completion.as_bytes()) {
            Ok(proposal) => {
                value!({"format":"trame.author-development/1","scored":false,"prompt":trame_wire::compact::from_slice::<Value>(&prompt)?,"rawCompletion":raw_completion,"proposal":proposal})
            }
            Err(error) => {
                value!({"format":"trame.author-development/1","scored":false,"prompt":trame_wire::compact::from_slice::<Value>(&prompt)?,"rawCompletion":raw_completion,"error":error.to_string()})
            }
        }
    } else {
        trame_wire::compact::from_slice(&prompt)?
    };
    std::io::stdout().write_all(&trame_wire::compact::to_vec(&output)?)?;
    Ok(())
}
