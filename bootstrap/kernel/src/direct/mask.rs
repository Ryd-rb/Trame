//! A set bit means the corresponding output bit *might* be one. Only
//! propagate facts within a block or from total scalar return summaries.
//! Unrecognized inputs (including all loads) have every bit set.
use super::*;

#[derive(Default)]
pub(super) struct Masks(BTreeMap<String, u32>);

impl Masks {
    pub fn bits(&self, v: &Value) -> u32 {
        match v {
            Value::Local(n) => self.0.get(n).copied().unwrap_or(u32::MAX),
            Value::Int(_, x) => i32::try_from(x).map_or(u32::MAX, |v| v as u32),
            Value::Bool(_) => u32::MAX,
        }
    }

    // Both the u8 cast and its following shift are total at these sites.
    // Do not infer this from a cast alone: counts 32..=255 can still trap.
    pub fn bounded(&self, s: &Step) -> bool {
        match &s.op {
            Op::Cast(t) if !t.signed && t.width == 8 => self.bits(&s.args[0]) < 32,
            Op::Simple(op) if matches!(op.as_str(), "shl" | "lsr" | "asr") => {
                self.bits(&s.args[1]) < 32
            }
            _ => false,
        }
    }

    pub fn record(&mut self, s: &Step, known: &scalar::Costs) {
        let [(n, _)] = s.out.as_slice() else { return };
        let bits = match (&s.op, s.args.as_slice()) {
            (Op::Call(f), _) => known.get(f).map_or(u32::MAX, |v| v.bits),
            (Op::Cast(t), [x]) if !t.signed && t.width == 8 => self.bits(x) & 255,
            (Op::Simple(op), [a, b]) if op == "and" => self.bits(a) & self.bits(b),
            (Op::Simple(op), [a, b]) if op == "or" || op == "xor" => self.bits(a) | self.bits(b),
            (Op::Simple(op), [_, a, b]) if op == "select" => self.bits(a) | self.bits(b),
            (Op::Simple(op), [a, Value::Int(_, count)]) if op == "shl" || op == "lsr" => {
                let Ok(k @ 0..=31) = u32::try_from(count) else {
                    return;
                };
                if op == "shl" {
                    self.bits(a) << k
                } else {
                    self.bits(a) >> k
                }
            }
            _ => u32::MAX,
        };
        if bits != u32::MAX {
            self.0.insert(n.clone(), bits);
        }
    }
}
