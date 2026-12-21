//! Deterministic development control, explicitly attributed to rules, not AI.
use super::*;
use serde_json::Value;

/// A separate proposal path for a deliberately restricted language. It does not
/// match fixtures or infer meanings outside its complete documented grammar.
pub struct Restricted;
impl Restricted {
    pub fn completion(context: &SealedContext) -> Result<Vec<u8>> {
        let objectives = history(context)?;
        let (reference, head) = objectives
            .last()
            .ok_or(trame_jobs::Error::Invalid("empty history"))?;
        let mut c = Completion {
            format: "trame.author-completion/1".into(),
            state: State::Unsupported,
            contract: None,
            clauses: vec![],
            diagnostics: vec![Finding {
                code: "language.unsupported".into(),
                detail: "Outside the restricted development grammar; meaning remains unresolved."
                    .into(),
                input: None,
                witness: None,
            }],
            ambiguity: None,
            conflict: None,
        };
        // Clarifications cannot discard earlier restrictions. This small control
        // deliberately declines history rather than inventing merge semantics.
        if objectives.len() == 1 {
            if let Some(rest) = head.text.strip_prefix("Require integer x > ") {
                if let Some((a, b)) = rest
                    .strip_suffix('.')
                    .and_then(|s| s.split_once(" and x <= "))
                {
                    if let (Ok(a), Ok(b)) = (a.parse::<i64>(), b.parse::<i64>()) {
                        if a >= b && head.text == format!("Require integer x > {a} and x <= {b}.") {
                            c.state = State::Conflict;
                            c.conflict = Some(IntervalConflict {
                                exclusive_lower: a,
                                inclusive_upper: b,
                            });
                            c.diagnostics[0].code = "conflict.interval".into();
                            c.diagnostics[0].detail =
                                "The lower and upper integer constraints are inconsistent.".into();
                        }
                    }
                }
            } else if let Some(rest) = head.text.strip_prefix("Sort records by unspecified key: ") {
                if let Some((a, b)) = rest.strip_suffix('.').and_then(|s| s.split_once(" or ")) {
                    if valid_field(a) && valid_field(b) && a != b {
                        c.state = State::Question;
                        c.ambiguity = Some(Ambiguity {
                            question: "Which field is the sort key?".into(),
                            readings: [format!("Sort by {a}"), format!("Sort by {b}")],
                        });
                        c.diagnostics[0].code = "intent.key".into();
                        c.diagnostics[0].detail =
                            "Two fields are explicitly possible; no key is selected.".into();
                    }
                }
            } else if let Some((outputs, ticks)) = translate(&head.text) {
                c.state = State::Proposed;
                c.diagnostics.clear();
                c.contract = Some(Contract {
                    format: "um.contract/1".into(),
                    profile: "UM16".into(),
                    revision: 1,
                    objective: head.id.clone(),
                    input: "u16".into(),
                    outputs,
                    max_ticks: ticks,
                    effects: vec![],
                });
                c.clauses = vec![ObjectiveClauses {
                    objective: reference.clone(),
                    clauses: vec![Clause {
                        start: 0,
                        end: head.text.len() as u32,
                        claims: vec![
                            "domain".into(),
                            "outputs.0".into(),
                            "outputs.1".into(),
                            "outputs.2".into(),
                            "ticks".into(),
                            "effects".into(),
                        ],
                    }],
                }];
            }
        }
        Ok(serde_json::to_vec(&c)?)
    }
}
fn valid_field(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
}

fn translate(text: &str) -> Option<([Value; 3], u8)> {
    let rest = text.strip_prefix("For every u16 k, return (")?;
    let (tuple, bound) = rest.split_once(") within ")?;
    let bound = bound.strip_suffix(" logical ticks.")?;
    let ticks: u8 = bound.parse().ok()?;
    if !(1..=64).contains(&ticks) || bound != ticks.to_string() {
        return None;
    }
    let parts: Vec<_> = tuple.split(", ").collect();
    if parts.len() != 3 {
        return None;
    }
    let mut result = Vec::new();
    for part in parts {
        let mut parser = ExprParser {
            bytes: part.as_bytes(),
            at: 0,
            nodes: 0,
        };
        let term = parser.expr(0)?;
        if parser.at != parser.bytes.len() {
            return None;
        }
        result.push(term);
    }
    Some((result.try_into().ok()?, ticks))
}
// Prefix arithmetic avoids precedence assumptions. E := k | u16 | add(E;E)
// | sub(E;E) | mul(E;E). Limits are checked before recursive descent.
struct ExprParser<'a> {
    bytes: &'a [u8],
    at: usize,
    nodes: usize,
}
impl ExprParser<'_> {
    fn expr(&mut self, depth: usize) -> Option<Value> {
        self.nodes += 1;
        if depth >= 32 || self.nodes > 255 {
            return None;
        }
        if self.bytes.get(self.at) == Some(&b'k') {
            self.at += 1;
            return Some(json!("k"));
        }
        for op in ["add", "sub", "mul"] {
            if self.bytes[self.at..].starts_with(format!("{op}(").as_bytes()) {
                self.at += 4;
                let a = self.expr(depth + 1)?;
                if self.bytes.get(self.at) != Some(&b';') {
                    return None;
                }
                self.at += 1;
                let b = self.expr(depth + 1)?;
                if self.bytes.get(self.at) != Some(&b')') {
                    return None;
                }
                self.at += 1;
                return Some(json!([op, a, b]));
            }
        }
        let start = self.at;
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_digit) {
            self.at += 1;
        }
        let s = std::str::from_utf8(&self.bytes[start..self.at]).ok()?;
        let value: u16 = s.parse().ok()?;
        if s != value.to_string() {
            return None;
        }
        Some(json!(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grammar_is_parameterized_and_exact() {
        for n in [0, 1, 39, 65535] {
            let text =
                format!("For every u16 k, return (k, {n}, sub(65535;k)) within 61 logical ticks.");
            let (terms, ticks) = translate(&text).unwrap();
            assert_eq!(ticks, 61);
            assert_eq!(terms[1], json!(n));
        }
        for text in [
            "Return k",
            "For every u16 k, return (k, 0, 0) within 65 logical ticks.",
            "For every u16 k, return (k, 00, 0) within 1 logical ticks.",
        ] {
            assert!(translate(text).is_none());
        }
    }
}
