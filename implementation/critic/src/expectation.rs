//! Independently implemented mathematical interpretation, not the wire evaluator.
use super::*;
use num_bigint::BigInt;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
enum Expr {
    Literal(u16),
    Input,
    Binary(String, Box<Expr>, Box<Expr>),
    Select(Box<Pred>, Box<Expr>, Box<Expr>),
}
#[derive(Clone, Debug)]
struct Pred(String, Expr, Expr);
impl Expr {
    fn inventory(&self, path: &str, keys: &mut BTreeSet<String>) {
        match self {
            Self::Select(p, a, b) => {
                keys.insert(format!("{path}:true"));
                keys.insert(format!("{path}:false"));
                p.1.inventory(&format!("{path}.p0"), keys);
                p.2.inventory(&format!("{path}.p1"), keys);
                a.inventory(&format!("{path}.then"), keys);
                b.inventory(&format!("{path}.else"), keys);
            }
            Self::Binary(_, a, b) => {
                a.inventory(&format!("{path}.a"), keys);
                b.inventory(&format!("{path}.b"), keys);
            }
            _ => {}
        }
    }
    fn observe(&self, k: u16, path: &str, seen: &mut BTreeSet<String>) -> BigInt {
        match self {
            Self::Literal(n) => BigInt::from(*n),
            Self::Input => BigInt::from(k),
            Self::Binary(op, a, b) => {
                let a = a.observe(k, &format!("{path}.a"), seen);
                let b = b.observe(k, &format!("{path}.b"), seen);
                match op.as_str() {
                    "add" => a + b,
                    "sub" => a - b,
                    _ => a * b,
                }
            }
            Self::Select(p, a, b) => {
                let x = p.1.observe(k, &format!("{path}.p0"), seen);
                let y = p.2.observe(k, &format!("{path}.p1"), seen);
                let yes = match p.0.as_str() {
                    "le" => x <= y,
                    "lt" => x < y,
                    _ => x == y,
                };
                seen.insert(format!("{path}:{yes}"));
                if yes {
                    a.observe(k, &format!("{path}.then"), seen)
                } else {
                    b.observe(k, &format!("{path}.else"), seen)
                }
            }
        }
    }
    fn parse(value: &Value) -> Result<Self> {
        if value == "k" {
            return Ok(Self::Input);
        }
        if let Some(n) = value.as_u64().filter(|n| *n <= u16::MAX as u64) {
            return Ok(Self::Literal(n as u16));
        }
        let a = value
            .as_array()
            .ok_or(trame_jobs::Error::Invalid("expectation expression"))?;
        let op = a
            .first()
            .and_then(Value::as_str)
            .ok_or(trame_jobs::Error::Invalid("expectation operator"))?;
        if op == "if" && a.len() == 4 {
            let p = a[1]
                .as_array()
                .ok_or(trame_jobs::Error::Invalid("expectation predicate"))?;
            require(p.len() == 3, "predicate arity")?;
            let cmp = p[0]
                .as_str()
                .ok_or(trame_jobs::Error::Invalid("predicate operator"))?;
            require(["le", "lt", "eq"].contains(&cmp), "predicate operator")?;
            return Ok(Self::Select(
                Box::new(Pred(cmp.into(), Self::parse(&p[1])?, Self::parse(&p[2])?)),
                Box::new(Self::parse(&a[2])?),
                Box::new(Self::parse(&a[3])?),
            ));
        }
        require(
            a.len() == 3 && ["add", "sub", "mul"].contains(&op),
            "expression operator or arity",
        )?;
        Ok(Self::Binary(
            op.into(),
            Box::new(Self::parse(&a[1])?),
            Box::new(Self::parse(&a[2])?),
        ))
    }
    fn eval(&self, k: u16) -> BigInt {
        match self {
            Self::Literal(n) => BigInt::from(*n),
            Self::Input => BigInt::from(k),
            Self::Binary(op, a, b) => {
                let (a, b) = (a.eval(k), b.eval(k));
                match op.as_str() {
                    "add" => a + b,
                    "sub" => a - b,
                    _ => a * b,
                }
            }
            Self::Select(p, a, b) => {
                let (x, y) = (p.1.eval(k), p.2.eval(k));
                let condition = match p.0.as_str() {
                    "le" => x <= y,
                    "lt" => x < y,
                    _ => x == y,
                };
                if condition { a.eval(k) } else { b.eval(k) }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Expectation {
    outputs: [Expr; 3],
    max_ticks: u8,
}
impl Expectation {
    pub fn from_contract(contract: &Contract) -> Result<Self> {
        // Wire owns transport validation. Evaluation below does not call its semantics.
        trame_wire::parse_record(Kind::Contract, &serde_json::to_vec(contract)?)?;
        Ok(Self {
            outputs: [
                Expr::parse(&contract.outputs[0])?,
                Expr::parse(&contract.outputs[1])?,
                Expr::parse(&contract.outputs[2])?,
            ],
            max_ticks: contract.max_ticks,
        })
    }
    pub fn evaluate(&self, k: u16) -> Result<[u16; 3]> {
        let mut output = [0; 3];
        for (i, e) in self.outputs.iter().enumerate() {
            output[i] = u16::try_from(e.eval(k))
                .map_err(|_| trame_jobs::Error::Invalid("contract result outside u16"))?;
        }
        Ok(output)
    }
    pub fn max_ticks(&self) -> u8 {
        self.max_ticks
    }
}
pub fn validate_total(contract: &Contract) -> Result<()> {
    let e = Expectation::from_contract(contract)?;
    for k in 0..=u16::MAX {
        e.evaluate(k)?;
    }
    Ok(())
}

fn observed(e: &Expectation, k: u16) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for (i, output) in e.outputs.iter().enumerate() {
        output.observe(k, &i.to_string(), &mut keys);
    }
    keys
}
/// Canonical first witnesses for every declared piecewise arm. A dead arm stays unresolved.
pub fn challenge_inputs(contract: &Contract) -> Result<Vec<u16>> {
    let e = Expectation::from_contract(contract)?;
    let mut required = BTreeSet::new();
    for (i, o) in e.outputs.iter().enumerate() {
        o.inventory(&i.to_string(), &mut required);
    }
    let mut witnesses = BTreeMap::new();
    for k in 0..=u16::MAX {
        for key in observed(&e, k) {
            witnesses.entry(key).or_insert(k);
        }
        if witnesses.len() == required.len() {
            break;
        }
    }
    require(
        required.iter().all(|key| witnesses.contains_key(key)),
        "piecewise arm has no witness; purpose unresolved",
    )?;
    let mut inputs = BTreeSet::from([0, 1, u16::MAX]);
    inputs.extend(witnesses.values());
    Ok(inputs.into_iter().collect())
}
pub fn validate_challenge_set(contract: &Contract, challenges: &[Challenge]) -> Result<()> {
    require(!challenges.is_empty(), "challenge evidence missing")?;
    let e = Expectation::from_contract(contract)?;
    let mut required = BTreeSet::new();
    for (i, o) in e.outputs.iter().enumerate() {
        o.inventory(&i.to_string(), &mut required);
    }
    let mut seen = BTreeSet::new();
    for c in challenges {
        validate_challenge(contract, c)?;
        let w: ChallengeWitness =
            serde_json::from_value(trame_wire::parse_attachment(c.witness.as_bytes())?)?;
        seen.extend(observed(&e, w.k));
    }
    require(
        required.is_subset(&seen),
        "piecewise clause missing concrete challenge witness",
    )
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ChallengeWitness {
    pub k: u16,
    pub outputs: [u16; 3],
    pub max_ticks: u8,
}
pub fn validate_challenge(contract: &Contract, challenge: &Challenge) -> Result<()> {
    require(
        challenge.actor == "critic"
            && ["/outputs", "/maxTicks"].contains(&challenge.claim.as_str())
            && challenge.method == "expectation"
            && !challenge.finding.trim().is_empty(),
        "challenge method or evidence",
    )?;
    let value = trame_wire::parse_attachment(challenge.witness.as_bytes())?;
    let w: ChallengeWitness = serde_json::from_value(value.clone())?;
    require(
        serde_json::to_value(&w)? == value,
        "challenge witness object shape",
    )?;
    let e = Expectation::from_contract(contract)?;
    require(
        w.outputs == e.evaluate(w.k)? && w.max_ticks == e.max_ticks(),
        "challenge expectation mismatch",
    )
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Disagreement {
    Outputs {
        k: u16,
        expected: [u16; 3],
        observed: [u16; 3],
    },
    Ticks {
        expected: u8,
        observed: u8,
    },
}
/// Alignment calls this only after both blinded replies are durably sealed.
/// Exact bound equality is intentional: a relaxed promise must be detected.
pub fn compare_contracts(independent: &Contract, other: &Contract) -> Result<Option<Disagreement>> {
    let a = Expectation::from_contract(independent)?;
    let b = Expectation::from_contract(other)?;
    if a.max_ticks() != b.max_ticks() {
        return Ok(Some(Disagreement::Ticks {
            expected: a.max_ticks(),
            observed: b.max_ticks(),
        }));
    }
    for k in 0..=u16::MAX {
        let (expected, observed) = (a.evaluate(k)?, b.evaluate(k)?);
        if expected != observed {
            return Ok(Some(Disagreement::Outputs {
                k,
                expected,
                observed,
            }));
        }
    }
    Ok(None)
}
