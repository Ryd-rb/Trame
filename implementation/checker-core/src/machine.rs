use crate::{Result, compact, frame, invalid};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instruction {
    pub(crate) op: u8,
    pub(crate) a: u8,
    pub(crate) b: u8,
    pub(crate) c: u8,
}
impl Instruction {
    pub fn fields(&self) -> [u8; 4] {
        [self.op, self.a, self.b, self.c]
    }
    pub fn target(&self) -> u16 {
        u16::from_le_bytes([self.b, self.c])
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedCode {
    words: Vec<Instruction>,
    raw: Vec<u8>,
}
impl CheckedCode {
    pub fn instructions(&self) -> &[Instruction] {
        &self.words
    }
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Outcome {
    Next = 0,
    Zero = 1,
    Nonzero = 2,
    Jump = 3,
    Ret = 4,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Step {
    pub pc: u8,
    pub outcome: Outcome,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    pub result: [u16; 3],
    pub steps: Vec<Step>,
}
impl Trace {
    pub fn ticks(&self) -> u8 {
        self.steps.len() as u8
    }
    pub fn record(&self, k: u16) -> Vec<u8> {
        let mut out = Vec::with_capacity(9 + 2 * self.steps.len());
        out.extend(k.to_le_bytes());
        for x in self.result {
            out.extend(x.to_le_bytes())
        }
        out.push(self.ticks());
        for s in &self.steps {
            out.extend([s.pc, s.outcome as u8])
        }
        out
    }
}
fn validate(words: Vec<Instruction>, raw: &[u8]) -> Result<CheckedCode> {
    let n = words.len();
    if !(1..=64).contains(&n) {
        return Err(invalid("code.count", "instruction count outside 1..64"));
    }
    for (pc, i) in words.iter().enumerate() {
        let reg = |r: u8| -> Result<()> {
            if r < 16 {
                Ok(())
            } else {
                Err(invalid("code.register", format!("register {r} at PC {pc}")))
            }
        };
        let edge = |to: usize| -> Result<()> {
            if pc < to && to < n {
                Ok(())
            } else {
                Err(invalid(
                    "code.successor",
                    format!("invalid successor {to} at PC {pc}"),
                ))
            }
        };
        match i.op {
            1 => reg(i.a)?,
            2 => {
                reg(i.a)?;
                reg(i.b)?;
                if i.c != 0 {
                    return Err(invalid(
                        "code.reserved",
                        format!("mov reserved field at PC {pc}"),
                    ));
                }
            }
            3..=9 | 12 | 13 | 18 => {
                reg(i.a)?;
                reg(i.b)?;
                reg(i.c)?
            }
            10 | 11 => {
                reg(i.a)?;
                reg(i.b)?;
                if i.c > 15 {
                    return Err(invalid(
                        "code.shift",
                        format!("shift outside 0..15 at PC {pc}"),
                    ));
                }
            }
            16 => {
                reg(i.a)?;
                edge(usize::from(i.target()))?
            }
            17 => {
                if i.a != 0 {
                    return Err(invalid(
                        "code.reserved",
                        format!("jmp reserved field at PC {pc}"),
                    ));
                }
                edge(usize::from(i.target()))?
            }
            _ => {
                return Err(invalid(
                    "code.opcode",
                    format!("unknown opcode {} at PC {pc}", i.op),
                ));
            }
        }
        if !matches!(i.op, 17 | 18) {
            edge(pc + 1)?
        }
    }
    Ok(CheckedCode {
        words,
        raw: raw.to_vec(),
    })
}
pub fn decode(image: &[u8]) -> Result<CheckedCode> {
    let chunks = frame(image).map_err(|e| invalid("code.frame", format!("{e:?}")))?;
    let words = chunks
        .map(|w| Instruction {
            op: w[0],
            a: w[1],
            b: w[2],
            c: w[3],
        })
        .collect();
    validate(words, image)
}
pub fn parse_program(raw: &[u8]) -> Result<CheckedCode> {
    if raw.len() > compact::MAX_BYTES {
        return Err(crate::unresolved("transport.size", "program exceeds 4 MiB"));
    }
    let text = std::str::from_utf8(raw).map_err(|_| invalid("transport.utf8", "invalid UTF-8"))?;
    // Strip only paired CRLF. A remaining CR is always invalid.
    let normalized = text.replace("\r\n", "\n");
    if normalized.contains('\r') {
        return Err(invalid("program.lines", "bare CR"));
    }
    let body = normalized
        .strip_prefix("!u1\n")
        .ok_or_else(|| invalid("program.header", "expected !u1 first line"))?;
    let body = body.strip_suffix('\n').unwrap_or(body);
    let mut words = Vec::new();
    for line in body.split('\n') {
        if line.is_empty()
            || line
                .bytes()
                .any(|b| !(b.is_ascii_alphanumeric() || b == b' ' || b == b'\t'))
        {
            return Err(invalid("program.line", "invalid instruction line"));
        }
        let fields = line
            .split([' ', '\t'])
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>();
        let Some(name) = fields.first() else {
            return Err(invalid("program.line", "blank instruction line"));
        };
        let mut row = vec![compact::Value::String((*name).into())];
        for operand in &fields[1..] {
            // Ordinary unsigned grammar with no signs, prefixes or leading zeroes.
            if operand.is_empty()
                || !operand.bytes().all(|b| b.is_ascii_digit())
                || (operand.len() > 1 && operand.starts_with('0'))
                || operand.parse::<u64>().is_err()
            {
                return Err(invalid("program.number", "invalid unsigned operand"));
            }
            row.push(compact::Value::Number((*operand).into()));
        }
        let tuple = compact::Value::Array(row);
        let a = tuple.array()?;
        let name = a
            .first()
            .ok_or_else(|| invalid("program.instruction", "empty tuple"))?
            .string()?;
        let op = match name {
            "const" => 1,
            "mov" => 2,
            "addw" => 3,
            "subw" => 4,
            "ule" => 5,
            "eq" => 6,
            "and" => 7,
            "xor" => 8,
            "or" => 9,
            "shr" => 10,
            "shl" => 11,
            "mulw" => 12,
            "ult" => 13,
            "br0" => 16,
            "jmp" => 17,
            "ret" => 18,
            _ => return Err(invalid("program.opcode", "unknown mnemonic")),
        };
        let size = match op {
            17 => 2,
            1 | 2 | 16 => 3,
            _ => 4,
        };
        if a.len() != size {
            return Err(invalid("program.arity", "wrong operand count"));
        }
        let number = |index: usize, max| -> Result<u16> { Ok(a[index].uint(max)? as u16) };
        let (r, b, c) = match op {
            1 | 16 => {
                let [b, c] = number(2, 65535)?.to_le_bytes();
                (number(1, 15)? as u8, b, c)
            }
            17 => {
                let [b, c] = number(1, 65535)?.to_le_bytes();
                (0, b, c)
            }
            2 => (number(1, 15)? as u8, number(2, 15)? as u8, 0),
            _ => (
                number(1, 15)? as u8,
                number(2, 15)? as u8,
                number(3, 15)? as u8,
            ),
        };
        words.push(Instruction { op, a: r, b, c });
        if words.len() > 64 {
            return Err(invalid("code.count", "instruction count outside 1..64"));
        }
    }
    validate(words, raw)
}
/// Read all operands from the incoming register file. Structural validation gives
/// a decreasing instruction count, including for words that no input reaches.
pub fn trace(code: &CheckedCode, k: u16) -> Trace {
    let mut r = [0u16; 16];
    r[0] = k;
    let mut pc = 0usize;
    let mut steps = Vec::new();
    loop {
        let i = code.words[pc];
        let a = usize::from(i.a);
        let b = usize::from(i.b);
        let c = usize::from(i.c);
        let mut outcome = Outcome::Next;
        let mut next = pc + 1;
        match i.op {
            1 => r[a] = i.target(),
            2 => r[a] = r[b],
            3 => r[a] = r[b].wrapping_add(r[c]),
            4 => r[a] = r[b].wrapping_sub(r[c]),
            5 => r[a] = u16::from(r[b] <= r[c]),
            6 => r[a] = u16::from(r[b] == r[c]),
            7 => r[a] = r[b] & r[c],
            8 => r[a] = r[b] ^ r[c],
            9 => r[a] = r[b] | r[c],
            10 => r[a] = r[b] >> i.c,
            11 => r[a] = r[b] << i.c,
            12 => r[a] = r[b].wrapping_mul(r[c]),
            13 => r[a] = u16::from(r[b] < r[c]),
            16 => {
                outcome = if r[a] == 0 {
                    next = usize::from(i.target());
                    Outcome::Zero
                } else {
                    Outcome::Nonzero
                }
            }
            17 => {
                outcome = Outcome::Jump;
                next = usize::from(i.target())
            }
            18 => {
                steps.push(Step {
                    pc: pc as u8,
                    outcome: Outcome::Ret,
                });
                return Trace {
                    result: [r[a], r[b], r[c]],
                    steps,
                };
            }
            _ => unreachable!("checked opcode"),
        }
        steps.push(Step {
            pc: pc as u8,
            outcome,
        });
        pc = next;
    }
}

/// Checker-side deterministic source writer for already validated UM16 code.
pub fn encode_program(code: &CheckedCode) -> Vec<u8> {
    use std::fmt::Write;
    let mut out = String::from("!u1\n");
    for i in code.instructions() {
        let name = match i.op {
            1 => "const",
            2 => "mov",
            3 => "addw",
            4 => "subw",
            5 => "ule",
            6 => "eq",
            7 => "and",
            8 => "xor",
            9 => "or",
            10 => "shr",
            11 => "shl",
            12 => "mulw",
            13 => "ult",
            16 => "br0",
            17 => "jmp",
            18 => "ret",
            _ => unreachable!("checked opcode"),
        };
        match i.op {
            1 | 16 => writeln!(out, "{name} {} {}", i.a, i.target()),
            17 => writeln!(out, "{name} {}", i.target()),
            2 => writeln!(out, "{name} {} {}", i.a, i.b),
            _ => writeln!(out, "{name} {} {} {}", i.a, i.b, i.c),
        }
        .expect("String write");
    }
    out.into_bytes()
}
