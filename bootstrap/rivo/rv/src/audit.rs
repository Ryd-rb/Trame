//! Finite producer evidence. Native steps and original logical steps use separate clocks.
use super::{CLOBBERS, Inst, Result, Sealed, bad, decode, limit};
use serde::Serialize;
use std::collections::BTreeMap;
use trame_vm::{Instruction, Program, State};

type Logical = Vec<(u8, u8)>;
type Step = (&'static str, usize, &'static str);
type Path = Vec<Step>;
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Cut(
    pub u16,
    pub u16,
    pub Logical,
    pub Path,
    pub [&'static str; 3],
);
#[derive(Debug, Serialize)]
pub struct Evidence {
    pub format: &'static str,
    pub inputs: u32,
    pub cuts: Vec<Cut>,
    pub logical_witnesses: Vec<(u8, u8, u16)>,
    pub native_witnesses: Vec<(usize, &'static str, u16)>,
    pub unexecuted_source: Vec<usize>,
    pub unexecuted_native: Vec<usize>,
    pub missing_source_outcomes: Vec<(u8, u8)>,
    pub missing_native_outcomes: Vec<(usize, &'static str)>,
    #[serde(skip)]
    pub original: Vec<(u16, u16, Logical, Logical)>,
    #[serde(skip)]
    pub original_witnesses: Vec<(u8, u8, u16)>,
    #[serde(skip)]
    pub original_missing: Vec<(u8, u8)>,
}
impl Evidence {
    pub fn require_complete(&self) -> Result<()> {
        if !self.original_missing.is_empty()
            || !self.missing_source_outcomes.is_empty()
            || !self.missing_native_outcomes.is_empty()
        {
            return Err(super::Error {
                status: "unresolved",
                ..bad(
                    "coverage",
                    format!(
                        "missing original {:?} post {:?} native {:?}",
                        self.original_missing.first(),
                        self.missing_source_outcomes.first(),
                        self.missing_native_outcomes.first()
                    ),
                )
            });
        }
        Ok(())
    }
}
/// Check a proposed finite partition. Cut equality is semantic, so a correct
/// subdivision is allowed. Call with freshly replayed actual rows.
pub fn check_paths(actual: &[Cut], claimed: &[Cut]) -> Result<()> {
    let mut index = 0;
    let mut next = 0u32;
    for row in claimed {
        if u32::from(row.0) != next || row.1 < row.0 {
            return Err(bad("partition", next));
        }
        while next <= u32::from(row.1) {
            while actual.get(index).is_some_and(|r| u32::from(r.1) < next) {
                index += 1
            }
            let a = actual
                .get(index)
                .filter(|r| u32::from(r.0) <= next)
                .ok_or_else(|| bad("partition", next))?;
            if a.2.len() != row.2.len() {
                return Err(bad("ticks", next));
            }
            if a.2 != row.2 {
                return Err(bad("history", next));
            }
            if a.3 != row.3 || a.4 != row.4 {
                return Err(bad("path", next));
            }
            next = 1 + u32::from(a.1.min(row.1));
        }
    }
    if next != 65536 {
        return Err(bad("partition", next));
    }
    Ok(())
}

fn execute(
    code: &[Inst],
    k: u16,
    seed: u64,
    path: &mut Path,
    mut observe: impl FnMut(usize, &[u64; 32]) -> Result<()>,
) -> Result<[u64; 3]> {
    use Inst::*;
    let mut reg: [u64; 32] = std::array::from_fn(|r| seed.wrapping_add(r as u64));
    reg[0] = 0;
    reg[10] = u64::from(k);
    let saved = reg;
    path.clear();
    let mut i = 0;
    while i < code.len() {
        let op = code[i];
        observe(i * 4, &reg)?;
        let (_, d, a, z) = op.fields();
        let x = reg[a as usize];
        let y = reg[(z & 31) as usize];
        let mut next = i + 1;
        let mut edge = if next == code.len() { "end" } else { "next" };
        let value = match op {
            Lui(_, hi) => (hi << 12) as i32 as u64,
            Addi(_, _, n) => x.wrapping_add(n as u64),
            Andi(_, _, n) => x & n as u64,
            Xori(_, _, n) => x ^ n as u64,
            Sltiu(_, _, n) => u64::from(x < n as u64),
            Slli(_, _, s) => x << s,
            Srli(_, _, s) => x >> s,
            Add(..) => x.wrapping_add(y),
            Sub(..) => x.wrapping_sub(y),
            And(..) => x & y,
            Or(..) => x | y,
            Xor(..) => x ^ y,
            Sltu(..) => u64::from(x < y),
            Jal(n) => {
                next = i + n as usize / 4;
                edge = "jump";
                0
            }
            Beq(_, _, n) | Bne(_, _, n) | Bltu(_, _, n) => {
                let first = reg[d as usize];
                let take = match op {
                    Beq(..) => first == x,
                    Bne(..) => first != x,
                    _ => first < x,
                };
                if take {
                    next = i + n as usize / 4;
                    edge = "taken"
                } else {
                    edge = "fallthrough"
                }
                0
            }
        };
        if let Some(dst) = op.destination() {
            reg[dst as usize] = value
        }
        path.push(("code", i * 4, edge));
        i = next;
    }
    for (r, (&before, &after)) in saved.iter().zip(&reg).enumerate() {
        if !CLOBBERS.contains(&(r as u8)) && before != after {
            return Err(bad("preservation", format!("input {k} x{r}")));
        }
    }
    Ok([reg[10], reg[11], reg[12]])
}
pub fn replay(image: &[u8], k: u16) -> Result<([u64; 3], Path)> {
    let mut path = vec![];
    let result = execute(&decode(image)?, k, u64::MAX / 3, &mut path, |_, _| Ok(()))?;
    Ok((result, path))
}

type Hits = BTreeMap<(u8, u8), u16>;
fn missing(p: &Program, hits: &Hits) -> Vec<(u8, u8)> {
    let mut absent = vec![];
    for (pc, op) in p.instructions().iter().enumerate() {
        let tags: &[u8] = match op {
            Instruction::Br0(..) => &[1, 2],
            Instruction::Jmp(..) => &[3],
            Instruction::Ret(..) => &[4],
            _ => &[0],
        };
        for &tag in tags {
            let key = (pc as u8, tag);
            if !hits.contains_key(&key) {
                absent.push(key)
            }
        }
    }
    absent
}
fn steps(t: &trame_vm::Trace) -> Logical {
    t.steps.iter().map(|s| (s.pc, s.outcome as u8)).collect()
}
fn triples(hits: Hits) -> Vec<(u8, u8, u16)> {
    hits.into_iter().map(|((p, t), k)| (p, t, k)).collect()
}
pub(super) fn check(s: &Sealed, source: &Program) -> Result<Evidence> {
    check_all(s, source, source)
}
pub(super) fn check_all(s: &Sealed, source: &Program, pre: &Program) -> Result<Evidence> {
    let post = s.source.as_ref().unwrap_or(source);
    let binary = decode(s.image())?;
    let mut boundary = vec![None; binary.len()];
    for (pc, &at) in s.labels.iter().take(post.instructions().len()).enumerate() {
        boundary[at / 4] = Some(pc)
    }
    let mut cuts: Vec<Cut> = vec![];
    let mut original: Vec<(u16, u16, Logical, Logical)> = vec![];
    let (mut original_hits, mut logical, mut physical) =
        (Hits::new(), Hits::new(), BTreeMap::new());
    let (mut target_path, mut path) = (vec![], vec![]);
    let mut retained = 0;
    for k in 0..=u16::MAX {
        let before = source.run(k);
        let decoded = pre.run(k);
        if decoded.result != before.result
            || decoded.ticks != before.ticks
            || decoded.steps != before.steps
        {
            return Err(bad("preopt", k));
        }
        let after = post.run(k);
        if before.result != after.result {
            return Err(bad(
                "post.result",
                format!(
                    "input {k} original {:?} post {:?}",
                    before.result, after.result
                ),
            ));
        }
        let prior = steps(&before);
        let history = steps(&after);
        if prior.len() != before.ticks as usize || history.len() != after.ticks as usize {
            return Err(bad("ticks", k));
        }
        let mut state = State::new(k);
        let mut pos = 0;
        let result = execute(
            &s.code,
            k,
            0xa55a_0000_0000_0000,
            &mut target_path,
            |offset, regs| {
                if let Some(pc) = boundary[offset / 4] {
                    if state.result().is_some() || usize::from(state.pc()) != pc {
                        return Err(bad("path", format!("input {k} byte {offset} PC {pc}")));
                    }
                    for (cell, &expected) in state.registers().iter().enumerate() {
                        if (regs[13 + cell / 4] >> (16 * (cell % 4))) & 65535 != u64::from(expected)
                        {
                            return Err(bad(
                                "lane",
                                format!("input {k} byte {offset} cell {cell}"),
                            ));
                        }
                    }
                    let event = post.step(&mut state).map_err(|e| bad("step", e))?.step;
                    if after.steps.get(pos) != Some(&event) {
                        return Err(bad(
                            "history",
                            format!("input {k} event {pos} byte {offset}"),
                        ));
                    }
                    pos += 1;
                }
                Ok(())
            },
        )?;
        if !s.labels.is_empty()
            && (state.result() != Some(after.result)
                || state.ticks() != after.ticks
                || pos != history.len())
        {
            return Err(bad("history", k));
        }
        let loaded = execute(&binary, k, 0x5aa5_ffff_ffff_0000, &mut path, |_, _| Ok(()))?;
        if result != before.result.map(u64::from) || loaded != result {
            return Err(bad(
                "result",
                format!(
                    "input {k} source {:?} target {result:?} binary {loaded:?}",
                    before.result
                ),
            ));
        }
        if target_path != path {
            return Err(bad("path", k));
        }
        if let Some(last) = original
            .last_mut()
            .filter(|row| row.2 == prior && row.3 == history)
        {
            last.1 = k;
        } else {
            for &step in &prior {
                original_hits.entry(step).or_insert(k);
            }
            for &step in &history {
                logical.entry(step).or_insert(k);
            }
            retained += prior.len() + history.len();
            original.push((k, k, prior, history.clone()));
        }
        if let Some(last) = cuts
            .last_mut()
            .filter(|row| row.2 == history && row.3 == path)
        {
            last.1 = k
        } else {
            retained += path.len() + history.len();
            for &(_, pc, edge) in &path {
                physical.entry((pc, edge)).or_insert(k);
            }
            cuts.push(Cut(k, k, history, path.clone(), ["x10", "x11", "x12"]));
        }
        if retained > 262_144 {
            return Err(limit(format!("cut storage at input {k}")));
        }
    }
    let mut missing_native_outcomes = vec![];
    let mut unexecuted_native = vec![];
    for (i, &op) in binary.iter().enumerate() {
        let edges: &[&str] = match op {
            Inst::Jal(_) => &["jump"],
            _ if op.edge().is_some() => &["taken", "fallthrough"],
            _ if i + 1 == binary.len() => &["end"],
            _ => &["next"],
        };
        let mut seen = false;
        for &edge in edges {
            if physical.contains_key(&(4 * i, edge)) {
                seen = true
            } else {
                missing_native_outcomes.push((4 * i, edge))
            }
        }
        if !seen {
            unexecuted_native.push(4 * i)
        }
    }
    let unexecuted_source = (0..post.instructions().len())
        .filter(|&pc| !logical.keys().any(|&(p, _)| usize::from(p) == pc))
        .collect();
    Ok(Evidence {
        format: "trame.rv64i-producer-replay/1",
        inputs: 65536,
        cuts,
        original,
        original_missing: missing(source, &original_hits),
        missing_source_outcomes: missing(post, &logical),
        missing_native_outcomes,
        unexecuted_source,
        unexecuted_native,
        original_witnesses: triples(original_hits),
        logical_witnesses: triples(logical),
        native_witnesses: physical
            .into_iter()
            .map(|((pc, e), k)| (pc, e, k))
            .collect(),
    })
}
