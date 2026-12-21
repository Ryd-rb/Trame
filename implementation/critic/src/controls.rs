//! Restricted-language deterministic development control. No model authorship claim.
use super::*;
use serde_json::{Value, json};

/// Exact grammar is documented in INTERFACE.md; constants are parsed, never matched to fixtures.
#[derive(Default)]
pub struct RestrictedControl;
impl ModelAdapter for RestrictedControl {
    fn generate(&mut self, job: &Parsed<Job>, context: &SealedContext) -> Result<Proposal> {
        let h = history(context)?;
        require(job.record().role == Role::Critic, "critic role required")?;
        let head = &h
            .last()
            .ok_or(trame_jobs::Error::Invalid("empty history"))?
            .1;
        let completion = if h.len() != 1 {
            finding(
                State::Unsupported,
                "history.requires-model",
                "Restricted control cannot reinterpret clarification history; prior restrictions remain unresolved.",
            )
        } else {
            derive(head)?
        };
        let mut completion = completion;
        if let Some(contract) = &completion.contract {
            completion.clauses = h
                .iter()
                .map(|(r, o)| ClauseHistory {
                    objective: r.clone(),
                    clauses: vec![Clause {
                        start: 0,
                        end: o.text.len() as u32,
                        claims: vec![
                            "/input".into(),
                            "/outputs".into(),
                            "/maxTicks".into(),
                            "/effects".into(),
                        ],
                    }],
                })
                .collect();
            let e = Expectation::from_contract(contract)?;
            let inputs = match challenge_inputs(contract) {
                Ok(inputs) => inputs,
                Err(_) => {
                    return parse_completion(
                        job,
                        context,
                        &serde_json::to_vec(&finding(
                            State::Unsupported,
                            "piecewise.unresolved",
                            "A declared piecewise arm lacks a concrete witness. Its purpose remains unresolved; terms and objective are preserved.",
                        ))?,
                    );
                }
            };
            for k in inputs {
                completion.challenges.push(Challenge {
                    actor: "critic".into(),
                    claim: "/outputs".into(),
                    method: "expectation".into(),
                    witness: serde_json::to_string(&ChallengeWitness {
                        k,
                        outputs: e.evaluate(k)?,
                        max_ticks: e.max_ticks(),
                    })?,
                    finding: "Independently derived mathematical boundary expectation.".into(),
                });
            }
        }
        parse_completion(job, context, &serde_json::to_vec(&completion)?)
    }
}
fn finding(state: State, code: &str, detail: &str) -> Completion {
    Completion {
        format: "trame.critic-response/1".into(),
        state,
        contract: None,
        clauses: vec![],
        challenges: vec![],
        diagnostics: vec![Finding {
            code: code.into(),
            detail: detail.into(),
            input: None,
            witness: None,
        }],
    }
}

fn derive(objective: &Objective) -> Result<Completion> {
    let text = &objective.text;
    if let Some(rest) = text
        .strip_prefix("Sort records by unspecified key (")
        .and_then(|s| s.strip_suffix(")."))
        && let Some((a, b)) = rest
            .split_once(" or ")
            .filter(|(a, b)| !a.is_empty() && !b.is_empty() && a != b)
    {
        return Ok(finding(
            State::Question,
            "intent.ambiguous",
            &format!(
                "Which key is intended: {a} or {b}? Two equal preferences cannot resolve this choice."
            ),
        ));
    }
    if let Some(rest) = text
        .strip_prefix("Require integer x > ")
        .and_then(|s| s.strip_suffix('.'))
        && let Some((a, b)) = rest.split_once(" and x <= ")
        && let (Ok(a), Ok(b)) = (a.parse::<u16>(), b.parse::<u16>())
    {
        return Ok(if a >= b {
            finding(
                State::Conflict,
                "intent.contradiction",
                &format!(
                    "Checked integer interval: x > {a} implies x > {b}, contradicting x <= {b}."
                ),
            )
        } else {
            finding(
                State::Unsupported,
                "translation.unsupported",
                "Interval is satisfiable; no total triple is specified.",
            )
        });
    }
    match parse_objective(text) {
        Ok((outputs, ticks)) => Ok(Completion {
            format: "trame.critic-response/1".into(),
            state: State::Proposed,
            contract: Some(Contract {
                format: "um.contract/1".into(),
                profile: "UM16".into(),
                revision: 1,
                objective: objective.id.clone(),
                input: "u16".into(),
                outputs,
                max_ticks: ticks,
                effects: vec![],
            }),
            clauses: vec![],
            challenges: vec![],
            diagnostics: vec![],
        }),
        Err(_) => Ok(finding(
            State::Unsupported,
            "translation.unsupported",
            "Outside the explicitly supported restricted-language grammar; no impossibility established.",
        )),
    }
}

fn parse_objective(text: &str) -> Result<([Value; 3], u8)> {
    let rest = text
        .strip_prefix("For every u16 k, ")
        .ok_or(trame_jobs::Error::Invalid("restricted prefix"))?;
    if let Some((body, timing)) = rest
        .strip_prefix("return ")
        .filter(|s| !s.contains(". Finish within "))
        .and_then(|s| s.rsplit_once(" within "))
    {
        let ticks = timing
            .strip_suffix(" logical ticks.")
            .and_then(|s| s.parse::<u8>().ok())
            .filter(|t| (1..=64).contains(t))
            .ok_or(trame_jobs::Error::Invalid("restricted ticks"))?;
        let parts = triple(body)?;
        require(
            parts.iter().all(|v| v == "k" || v.as_u64().is_some()),
            "common overlap atom",
        )?;
        return Ok((parts, ticks));
    }
    let (body, ticks) = rest
        .rsplit_once(" Finish within ")
        .ok_or(trame_jobs::Error::Invalid("restricted timing"))?;
    let ticks = ticks
        .strip_suffix(" logical ticks.")
        .and_then(|s| s.parse::<u8>().ok())
        .filter(|t| (1..=64).contains(t))
        .ok_or(trame_jobs::Error::Invalid("restricted ticks"))?;
    if let Some(rest) = body.strip_prefix("if k ") {
        let (pred, rest) = rest
            .split_once(" return ")
            .ok_or(trame_jobs::Error::Invalid("restricted if"))?;
        let (op, n) = pred
            .split_once(' ')
            .ok_or(trame_jobs::Error::Invalid("restricted comparison"))?;
        let op = match op {
            "<" => "lt",
            "<=" => "le",
            "==" => "eq",
            _ => return Err(trame_jobs::Error::Invalid("restricted comparison")),
        };
        let n = n
            .parse::<u16>()
            .map_err(|_| trame_jobs::Error::Invalid("restricted boundary"))?;
        let (a, b) = rest
            .split_once("; otherwise return ")
            .ok_or(trame_jobs::Error::Invalid("restricted else"))?;
        let a = triple(a)?;
        let b = triple(
            b.strip_suffix('.')
                .ok_or(trame_jobs::Error::Invalid("restricted punctuation"))?,
        )?;
        Ok((
            std::array::from_fn(|i| json!(["if", [op, "k", n], a[i], b[i]])),
            ticks,
        ))
    } else {
        let t = body
            .strip_prefix("return ")
            .and_then(|s| s.strip_suffix('.'))
            .ok_or(trame_jobs::Error::Invalid("restricted return"))?;
        Ok((triple(t)?, ticks))
    }
}
fn triple(text: &str) -> Result<[Value; 3]> {
    let parts = text
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .ok_or(trame_jobs::Error::Invalid("restricted triple"))?
        .split(',')
        .map(str::trim)
        .collect::<Vec<_>>();
    require(parts.len() == 3, "restricted triple arity")?;
    Ok([
        expression(parts[0])?,
        expression(parts[1])?,
        expression(parts[2])?,
    ])
}
fn expression(text: &str) -> Result<Value> {
    if text == "k" {
        return Ok(json!("k"));
    }
    if let Ok(n) = text.parse::<u16>() {
        return Ok(json!(n));
    }
    for (symbol, op) in [('+', "add"), ('-', "sub"), ('*', "mul")] {
        if let Some((a, b)) = text.split_once(symbol) {
            // Atom-only operands avoid undocumented precedence or associativity.
            let atom = |s: &str| -> Result<Value> {
                if s == "k" {
                    Ok(json!("k"))
                } else {
                    Ok(json!(s.parse::<u16>().map_err(|_| {
                        trame_jobs::Error::Invalid("restricted atom")
                    })?))
                }
            };
            return Ok(json!([op, atom(a)?, atom(b)?]));
        }
    }
    Err(trame_jobs::Error::Invalid("restricted expression"))
}
