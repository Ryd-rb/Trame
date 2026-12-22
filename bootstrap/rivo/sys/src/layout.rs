//! Optional compact disassembly index. The checked byte decoder runs
//! first. This walk only determines the instruction boundaries of forms
//! it has already validated, including monitor intercepts and wrappers.
use crate::{
    Image, Result,
    decode::{Action, Decoded},
    hash, invariant, type_code, unknown,
};
use std::collections::BTreeSet;
use trame_wire::compact::{self, value};

fn width(ins: &[u8]) -> Result<usize> {
    Ok(match ins {
        [0x48, 0xb8, ..] => 10,
        [0x48, 0x83, ..] => 5,
        [0x48, 0xff, ..] => 4,
        [0x48, 0xc7 | 0x8b | 0x89 | 0x23 | 0x0b | 0x33 | 0x3b, ..] | [0x80, 0xbf, ..] => 7,
        [0x0f, 0x84, ..] => 6,
        [0x0f, 0x92 | 0x94 | 0x96 | 0xb6, ..] => 3,
        [0x0f, 0x0b, ..] => 2,
        [0xe8 | 0xe9 | 0xb8 | 0xba, ..] => 5,
        [0xc3, ..] => 1,
        _ => return Err(invariant()),
    })
}

impl Image {
    /// Byte offsets are relative to the code base. Transition targets are
    /// site indices, with wrapper entry at zero. Every regular site also
    /// has a guard edge to fuel. Return uses the top continuation or exits.
    pub fn layout(&self) -> Result<Vec<u8>> {
        let d = Decoded::read(self)?;
        let mut offsets = Vec::new();
        let mut entries = Vec::new();
        let mut seen = BTreeSet::new();
        for (i, s) in self.sites.iter().enumerate() {
            let mut pc = s.start;
            while pc < s.end {
                offsets.push(pc);
                if offsets.len() > 250_000 {
                    return Err(unknown("sys.map", "too many instructions"));
                }
                pc += width(&self.code[pc..s.end])?;
            }
            if pc != s.end {
                return Err(invariant());
            }
            if i >= 1 && i <= d.lines.len() && seen.insert((&s.name[0], &s.name[1])) {
                entries.push(value!([s.name[0], s.name[1], i]));
            }
        }
        offsets.push(self.code.len());
        let mut transitions = vec![value!(["entry", d.entry + 1])];
        for (i, line) in d.lines.iter().enumerate() {
            transitions.push(match &line.action {
                Action::Scalar { op, dst, .. } => value!(["service", op, dst, i + 2]),
                Action::Inline { op, dst } => value!(["inline", op, dst, i + 2]),
                Action::Call { entry, count, dst } => {
                    value!(["call", entry + 1, count, dst, i + 2])
                }
                Action::Choose(t, f) => value!(["if", t.target + 1, f.target + 1]),
                Action::Go(t) => value!(["go", t + 1]),
                Action::Return => value!(["ret"]),
            });
        }
        transitions.push(value!(["fuel"]));
        let types = |row: &[crate::Type]| row.iter().map(type_code).collect::<Result<Vec<_>>>();
        let raw=compact::to_vec(&value!({"format":"rivo.sys-map/1","abi":"rivo.sys-x64/1",
            "image":hash(&self.manifest()?),"code":hash(&self.code),"entries":entries,
            "inputs":types(&self.inputs)?,"outputs":types(&self.outputs)?,"slots":[0,16,32,48,4096,16],
            "instructions":offsets,"fuel":self.sites.len()-1,"transitions":transitions}))
            .map_err(|e|unknown("sys.map",e.detail))?;
        super::budget::bounded(&raw)?;
        Ok(raw)
    }
}
