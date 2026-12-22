use super::*;
use trame_wire::{Clause, Contract, Objective};

const FIELDS: [&str; 6] = [
    "/input",
    "/effects",
    "/maxTicks",
    "/outputs/0",
    "/outputs/1",
    "/outputs/2",
];
const RESULTS: u8 = 0b111000;
fn mask(c: &Clause) -> Result<u8> {
    let mut m = 0;
    for claim in &c.claims {
        m |= match claim.as_str() {
            "domain" | "/input" => 1,
            "effects" | "/effects" => 2,
            "ticks" | "/maxTicks" => 4,
            "outputs.0" | "/outputs/0" => 8,
            "outputs.1" | "/outputs/1" => 16,
            "outputs.2" | "/outputs/2" => 32,
            "/outputs" => RESULTS,
            "profile.um16" => 0,
            _ => {
                return Err(Issue::reject(
                    "intent.pointer",
                    "An assertion does not resolve in the closed contract.",
                ));
            }
        };
    }
    Ok(m)
}

/// Both adapters have already checked span order, nonempty intervals,
/// character boundaries, whitespace-only gaps and exact history identity.
/// Sweep all overlapping pairs once. Repeating unrelated words in two
/// different clauses cannot be used to corroborate a claim.
fn cross_map(text: &str, a: &[Clause], b: &[Clause]) -> Result<u8> {
    let mut seen_a = vec![0u8; a.len()];
    let mut seen_b = vec![0u8; b.len()];
    let mut seen = 0;
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        let x = &a[i];
        let y = &b[j];
        let start = x.start.max(y.start) as usize;
        let end = x.end.min(y.end) as usize;
        if start < end && text.get(start..end).is_some_and(|s| !s.trim().is_empty()) {
            let common = mask(x)? & mask(y)?;
            seen_a[i] |= common;
            seen_b[j] |= common;
            seen |= common;
        }
        if x.end <= y.end {
            i += 1;
        }
        if y.end <= x.end {
            j += 1;
        }
    }
    for (clauses, found) in [(a, seen_a), (b, seen_b)] {
        for (c, m) in clauses.iter().zip(found) {
            let required = mask(c)?;
            if required != m {
                return Err(Issue::open(
                    "intent.grounding",
                    format!(
                        "The readings lack matching source support at bytes {}..{} for {:?}.",
                        c.start,
                        c.end,
                        pointers(required & !m)
                    ),
                ));
            }
        }
    }
    Ok(seen)
}
fn pointers(m: u8) -> Vec<String> {
    FIELDS
        .iter()
        .enumerate()
        .filter(|(i, _)| m & (1 << i) != 0)
        .map(|(_, s)| s.to_string())
        .collect()
}
fn human(p: &ParsedRecord) -> Result<&Objective> {
    match p.record() {
        Record::Objective(o) => Ok(o),
        _ => Err(Issue::reject("intent.objective", "Wrong history role.")),
    }
}
fn contract(p: &ParsedRecord) -> Result<&Contract> {
    match p.record() {
        Record::Contract(c) => Ok(c),
        _ => Err(Issue::reject("intent.contract", "Wrong proposal role.")),
    }
}

/// This grammar only extracts explicit, complete timing suffixes. Other timing
/// language still requires the separate signed meaning judgment.
fn explicit_ticks(text: &str) -> Option<u8> {
    let s = text.trim().trim_end_matches('.').to_ascii_lowercase();
    let prefix = s
        .strip_suffix(" logical ticks")
        .or_else(|| s.strip_suffix(" logical tick"))?;
    let (pre, n) = prefix.rsplit_once(" within ")?;
    if !(pre.ends_with("finish") || pre.contains("return")) {
        return None;
    }
    n.parse::<u8>()
        .ok()
        .filter(|ticks| ticks.to_string() == n && *ticks <= 64)
}
pub(super) fn review(
    frozen: &Frozen,
    snap: &Snapshot,
    author: &ParsedRecord,
    critic: &ParsedRecord,
    reviewer: &str,
) -> Result<ParsedRecord> {
    let a: Vec<trame_author::ObjectiveClauses> = closed(snap.get("author-clauses")?)?;
    let b: Vec<trame_critic::ClauseHistory> = closed(snap.get("critic-clauses")?)?;
    if a.len() != frozen.revision() as usize || a.len() != b.len() {
        return Err(Issue::reject("intent.history", "Incomplete history map."));
    }
    let mut seen = 0;
    let mut ceiling = None;
    for ((record, q), (x, y)) in frozen.context().zip(a.iter().zip(&b)) {
        let text = &human(record)?.text;
        if x.objective != y.objective {
            return Err(Issue::reject(
                "intent.ancestry",
                "Mismatched objective bindings.",
            ));
        }
        x.objective.verify(record.raw_bytes())?;
        if q.is_none() {
            seen = 0;
            ceiling = None;
        }
        seen |= cross_map(text, &x.clauses, &y.clauses)?;
        if let Some(t) = explicit_ticks(text) {
            ceiling = Some(ceiling.map_or(t, |previous: u8| previous.min(t)));
        }
    }
    let chosen = contract(author)?;
    if seen & RESULTS != RESULTS || (chosen.max_ticks != 64 && seen & 4 == 0) {
        return Err(Issue::open(
            "intent.grounding",
            "All three results and any stricter time bound need matching human clauses.",
        ));
    }
    if let Some(t) = ceiling
        && chosen.max_ticks != t
    {
        return Err(Issue::reject(
            "intent.deadline",
            format!(
                "Human bound is {t} logical ticks. Both readings must preserve that exact bound."
            ),
        ));
    }
    // Both mathematical terms may have different clause decompositions.
    // Concrete support for one does not excuse a vacuous arm in the other.
    trame_critic::challenge_inputs(chosen)?;
    trame_critic::validate_challenge_set(
        contract(critic)?,
        &trame_wire::parse_challenges(snap.get("challenge-log")?)?,
    )?;
    let clause_map = a
        .last()
        .ok_or_else(|| Issue::reject("intent.history", "Empty history."))?
        .clauses
        .iter()
        .map(|c| {
            Ok(Clause {
                start: c.start,
                end: c.end,
                claims: pointers(mask(c)?),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let review = Review {
        format: "um.review/1".into(),
        objective: frozen.reference().clone(),
        contract: author.artifact("contract")?,
        independent: critic.artifact("independent")?,
        clause_map,
        identity: reviewer.into(),
        challenge_log: Artifact::from_bytes("challenge-log", snap.get("challenge-log")?)?,
        outcome: Status::Aligned,
    };
    let objective = parse_record(Kind::Objective, frozen.raw())?;
    review.bind_subjects(&objective, author, critic)?;
    Ok(parse_record(
        Kind::Review,
        &trame_wire::compact::to_vec(&review)?,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clause(start: u32, end: u32, claim: &str) -> Clause {
        Clause {
            start,
            end,
            claims: vec![claim.into()],
        }
    }
    #[test]
    fn disjoint_and_whitespace_support_do_not_ground_claims() {
        let left = [clause(0, 4, "domain"), clause(4, 7, "ticks")];
        let swapped = [clause(0, 3, "/maxTicks"), clause(3, 7, "/input")];
        assert!(cross_map("abc def", &left, &swapped).is_err());
        let right = [clause(0, 3, "/input"), clause(4, 7, "/maxTicks")];
        assert_eq!(cross_map("abc def", &left, &right).unwrap(), 5);
        assert!(mask(&clause(1, 2, "/narrow/domain")).is_err());
    }
}
