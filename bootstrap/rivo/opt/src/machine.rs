//! Installed scalar kernels. Every decision is made on the typed interpreter.
use crate::{Fault, Result};
use num_traits::ToPrimitive;
use std::collections::BTreeMap;
use ums::{
    Module, Type,
    ir::{Contract, Contracts, Decl},
    machine::{Data, Effects, Machine},
};

struct Kernel {
    module: Module,
    signatures: Contracts,
}

fn fault(e: ums::Error) -> Fault {
    Fault::unknown("ums", e.0)
}

impl Kernel {
    fn install(bytes: &[u8], name: &str, entry: &str, ins: &str, outs: &str) -> Result<Self> {
        let module = Module::decode(bytes).map_err(fault)?;
        let types = |s: &str| {
            s.split_ascii_whitespace()
                .map(|t| {
                    if t == "bool" {
                        Type::Bool
                    } else {
                        Type::integer(t)
                    }
                })
                .collect()
        };
        let key = format!("{entry}_contract");
        let signatures = Contracts::from([(
            key.clone(),
            Contract {
                inputs: types(ins),
                outputs: types(outs),
                ..Contract::default()
            },
        )]);
        if module.name != name
            || module.entry != entry
            || !matches!(module.decls.as_slice(), [Decl::Function(f)] if f.name==entry && f.contract==key)
        {
            return Err(Fault::unknown("ums.registry", entry));
        }
        module.validate(&signatures).map_err(fault)?;
        Ok(Self { module, signatures })
    }

    fn call<const N: usize>(&self, args: Vec<Data>) -> Result<[u64; N]> {
        let mut m = Machine::new(
            self.module.clone(),
            &self.signatures,
            args,
            BTreeMap::new(),
            Effects::default(),
        )
        .map_err(fault)?;
        m.run_isolated(128).map_err(fault)?;
        let result = m
            .result(0)
            .filter(|r| r.len() == N)
            .ok_or_else(|| Fault::unknown("ums.result", "arity"))?;
        let mut row = [0; N];
        for (out, v) in row.iter_mut().zip(result) {
            *out = match v {
                Data::Bool(b) => Some(u64::from(*b)),
                Data::Int(_, x) => x.to_u64(),
                _ => None,
            }
            .ok_or_else(|| Fault::unknown("ums.result", "type"))?;
        }
        Ok(row)
    }
}
type FlowKey = [u16; 5];
type RuleKey = (u8, Option<u16>, Option<u16>, bool);
pub struct Rules {
    reduce: Kernel,
    flow: Kernel,
    frontier: Kernel,
    decisions: BTreeMap<RuleKey, (u8, u16)>,
    live: BTreeMap<FlowKey, (u16, bool, bool)>,
}
fn word(n: u16) -> Data {
    Data::integer("u16", n).expect("u16")
}
fn byte(n: u8) -> Data {
    Data::integer("u8", n).expect("u8")
}

impl Rules {
    pub fn load() -> Result<Self> {
        Ok(Self {
            reduce: Kernel::install(
                include_bytes!("../modules/rewrite.trame"),
                "RivoRewrite",
                "reduce",
                "u8 u16 u16 bool bool bool u8",
                "u8 u16",
            )?,
            flow: Kernel::install(
                include_bytes!("../modules/flow.trame"),
                "RivoFlow",
                "flow",
                "u16 u16 u16 u16 u16",
                "u16 bool bool",
            )?,
            frontier: Kernel::install(
                include_bytes!("../modules/frontier.trame"),
                "RivoFrontier",
                "dominates",
                "u64 u64 u64 u64 u64 u64",
                "bool",
            )?,
            decisions: BTreeMap::new(),
            live: BTreeMap::new(),
        })
    }

    pub fn reduce(
        &mut self,
        op: u8,
        x: Option<u16>,
        y: Option<u16>,
        same: bool,
    ) -> Result<(u8, u16)> {
        let key = (op, x, y, same);
        if let Some(&v) = self.decisions.get(&key) {
            return Ok(v);
        }
        let shift = if matches!(op, 10 | 11) {
            y.filter(|n| *n < 16)
                .ok_or_else(|| Fault::bad("shift", "expected immediate"))? as u8
        } else {
            0
        };
        let [kind, value] = self.reduce.call(vec![
            byte(op),
            word(x.unwrap_or_default()),
            word(y.unwrap_or_default()),
            Data::Bool(x.is_some()),
            Data::Bool(y.is_some()),
            Data::Bool(same),
            byte(shift),
        ])?;
        let answer = (kind as u8, value as u16);
        self.decisions.insert(key, answer);
        Ok(answer)
    }

    pub fn flow(&mut self, key: FlowKey) -> Result<(u16, bool, bool)> {
        if let Some(&v) = self.live.get(&key) {
            return Ok(v);
        }
        let [live, dead, swap] = self.flow.call(key.into_iter().map(word).collect())?;
        let result = (live as u16, dead == 1, swap == 1);
        self.live.insert(key, result);
        Ok(result)
    }

    pub fn dominates(&self, a: [u64; 3], b: [u64; 3]) -> Result<bool> {
        let args = a
            .into_iter()
            .chain(b)
            .map(|x| Data::integer("u64", x).expect("u64"))
            .collect();
        Ok(self.frontier.call::<1>(args)? == [1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_and_fuel_are_closed() {
        let src = include_bytes!("../modules/flow.trame");
        assert!(Kernel::install(src, "RivoFlow", "flow", "u16", "u16 bool bool").is_err());
        let k = Rules::load().unwrap().flow;
        let mut m = Machine::new(
            k.module,
            &k.signatures,
            vec![word(0); 5],
            BTreeMap::new(),
            Effects::default(),
        )
        .unwrap();
        assert_eq!(m.run_isolated(0).unwrap_err().0, "unresolved.step-budget");
        for op in [
            "exec",
            "rename_noreplace",
            "sha256",
            "run_um16",
            "vec_push",
            "map_get",
        ] {
            let code = format!(
                "!s1 (name Gap entry g decls [[fn g [] [] c [[b [] [[s [] [{op}] []]] [e ret []]]]]])"
            );
            assert_eq!(
                Module::decode(code.as_bytes()).unwrap_err().0,
                "opcode.unknown"
            );
        }
    }

    #[test]
    fn scalar_parity() {
        let mut rules = Rules::load().unwrap();
        for (x, y) in [(0u16, 0u16), (1, 15), (65535, 1), (32768, 65535), (17, 2)] {
            for op in 3..=13 {
                let b = if matches!(op, 10 | 11) { y & 15 } else { y };
                let n = match op {
                    3 => x.wrapping_add(b),
                    4 => x.wrapping_sub(b),
                    5 => (x <= b) as u16,
                    6 => (x == b) as u16,
                    7 => x & b,
                    8 => x ^ b,
                    9 => x | b,
                    10 => x >> b,
                    11 => x << b,
                    12 => x.wrapping_mul(b),
                    13 => (x < b) as u16,
                    _ => unreachable!(),
                };
                assert_eq!(rules.reduce(op, Some(x), Some(b), false).unwrap(), (1, n));
            }
        }
        for r in [0, 1, 2, 65535] {
            for w in [0, 1, 2, 8] {
                for out in [0, 1, 2, 3, 65535] {
                    let dead = w != 0 && w & out == 0;
                    let expected = if dead { out } else { (out & !w) | r };
                    assert_eq!(
                        rules.flow([out, r, w, 1, 2]).unwrap(),
                        (expected, dead, w != 0 && w & 3 == 0 && r & 2 == 0)
                    );
                }
            }
        }
    }
}
