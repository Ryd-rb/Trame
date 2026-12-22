//! Finite producer screen. A successful screen has no checker authority.
use super::*;
use isa::{Inst, Op::*};
use std::collections::BTreeMap;

pub(crate) type PathTrace = Vec<(u16, u8)>;
type Triple = [u64; 3];
fn portable(rows: &[[u8; 4]], input: u16, path: &mut PathTrace) -> Triple {
    let mut regs = [0u16; 16];
    regs[0] = input;
    let mut pc = 0;
    path.clear();
    loop {
        let [op, d, b, c] = rows[pc];
        let w = u16::from_le_bytes([b, c]);
        let (a, x, y) = (
            regs[d as usize],
            regs[(b & 15) as usize],
            regs[(c & 15) as usize],
        );
        let mut next = pc + 1;
        let mut edge = 0;
        match op {
            16 => {
                if a == 0 {
                    edge = 1;
                    next = usize::from(w)
                } else {
                    edge = 2
                }
            }
            17 => {
                edge = 3;
                next = usize::from(w)
            }
            18 => {
                path.push((pc as u16, 4));
                return [a, x, y].map(u64::from);
            }
            _ => {
                regs[d as usize] = match op {
                    1 => w,
                    2 => x,
                    3 => x.wrapping_add(y),
                    4 => x.wrapping_sub(y),
                    5 => u16::from(x <= y),
                    6 => u16::from(x == y),
                    7 => x & y,
                    8 => x ^ y,
                    9 => x | y,
                    10 => x >> c,
                    11 => x << c,
                    12 => x.wrapping_mul(y),
                    13 => u16::from(x < y),
                    _ => unreachable!("validated Bootstrap word"),
                }
            }
        }
        path.push((pc as u16, edge));
        pc = next;
    }
}
fn condition(cc: u16, z: bool, carry: bool) -> bool {
    match cc {
        1 => !z,
        2 => carry,
        8 => carry && !z,
        _ => unreachable!("checked condition"),
    }
}
pub(super) fn native(code: &[Inst], input: u16, path: &mut PathTrace, poison: u64) -> Triple {
    // Registers beyond X15, SP, memory and system state have no write rule.
    let mut regs = [poison; 32];
    regs[0] = u64::from(input);
    regs[31] = 0;
    let (mut z, mut carry) = (false, false);
    let mut pc = 0;
    path.clear();
    while pc < code.len() {
        let Inst { op, d, n, m, imm } = code[pc];
        let (d, n, m) = (d as usize, n as usize, m as usize);
        let x = regs[n];
        let a = x as u32;
        let b = regs[m & 31] as u32;
        let mut next = pc + 1;
        let mut tag = if next == code.len() { 4 } else { 0 };
        match op {
            Subs => {
                z = a == b;
                carry = a >= b
            }
            B | BCond | Cbz => {
                let taken = match op {
                    B => true,
                    Cbz => regs[d] as u32 == 0,
                    _ => condition(d as u16, z, carry),
                };
                tag = if op == B {
                    3
                } else if taken {
                    1
                } else {
                    2
                };
                if taken {
                    next = usize::from(imm) / 4
                }
            }
            BfmX => {
                let shift = (64 - imm) & 63;
                regs[d] = (regs[d] & !(65535u64 << shift)) | ((x & 65535) << shift);
            }
            UbfmX | UbfmW => {
                let s = m as u16;
                let width = if op == UbfmX { 64 } else { 32 };
                let x = if width == 64 { x } else { u64::from(a) };
                regs[d] = if s >= imm {
                    (x >> imm) & (u64::MAX >> (63 - (s - imm)))
                } else {
                    (x & (u64::MAX >> (63 - s))) << (width - imm)
                };
            }
            _ => {
                regs[d] = u64::from(match op {
                    Movz => u32::from(imm),
                    Orr => a | b,
                    Add => a.wrapping_add(b),
                    Sub => a.wrapping_sub(b),
                    Csinc => u32::from(!condition(imm, z, carry)),
                    And => a & b,
                    Eor => a ^ b,
                    Madd => a.wrapping_mul(b),
                    AndImm => a & 65535,
                    _ => unreachable!(),
                })
            }
        }
        path.push((pc as u16, tag));
        pc = next;
    }
    [regs[0], regs[1], regs[2]]
}

#[derive(Default)]
struct Coverage(Vec<[(u32, u16); 5]>);
impl Coverage {
    fn add(&mut self, path: &PathTrace, k: u16) {
        for &(pc, tag) in path {
            let hit = &mut self.0[pc as usize][tag as usize];
            if hit.0 == 0 {
                hit.1 = k
            }
            hit.0 += 1;
        }
    }
    fn finish(
        &self,
        stage: &str,
        conditional: impl Fn(usize) -> bool,
        unit: usize,
    ) -> Result<Value> {
        let mut hits = Vec::new();
        for (i, tags) in self.0.iter().enumerate() {
            let loc = i * unit;
            if tags.iter().all(|v| v.0 == 0) {
                return Err(reject("coverage.site", format!("{stage} {loc}")));
            }
            for (tag, &(n, k)) in tags.iter().enumerate() {
                if n > 0 {
                    hits.push((loc, tag, n, k))
                } else if conditional(i) && matches!(tag, 1 | 2) {
                    return Err(reject("coverage.edge", format!("{stage} {loc} {tag}")));
                }
            }
        }
        Ok(value!({"stage":stage,"inputs":65536u64,"sites":self.0.len(),"hits":hits}))
    }
}
#[derive(Default)]
pub(crate) struct History {
    pub reports: Vec<Value>,
    pub paths: Vec<[PathTrace; 3]>,
    pub intervals: Vec<(u16, u16, usize)>,
}
pub(crate) fn screen(
    source: &[[u8; 4]],
    pre: &[[u8; 4]],
    post: &[[u8; 4]],
    target: &[Inst],
    bytes: &[u8],
) -> Result<History> {
    let bin = isa::decode(bytes)?;
    isa::flow(&bin)?;
    let names = ["source", "preopt", "postopt", "target", "binary"];
    let sizes = [source.len(), pre.len(), post.len(), target.len(), bin.len()];
    let mut coverage = sizes.map(|n| Coverage(vec![[(0, 0); 5]; n]));
    let mut paths = sizes.map(Vec::with_capacity);
    let mut history = History::default();
    let mut index = BTreeMap::new();
    for k in 0..=u16::MAX {
        let original = portable(source, k, &mut paths[0]);
        let results = [
            portable(pre, k, &mut paths[1]),
            portable(post, k, &mut paths[2]),
            native(target, k, &mut paths[3], u64::MAX),
            native(&bin, k, &mut paths[4], 0xbaad_f00d_dead_beef),
        ];
        for (i, result) in results.into_iter().enumerate() {
            if result != original {
                let first = paths[3].iter().find_map(|&(pc, _)| {
                    let p = usize::from(pc);
                    (target.get(p) != bin.get(p)).then_some((p, 4 * p))
                });
                return Err(reject(
                    "result",
                    format!(
                        "result {k} {} expected {original:?} saw {result:?} first logical difference ret {:?} first changed instruction (index, byte) {first:?} terminal target {:?} binary byte/edge {:?}",
                        names[i + 1],
                        paths[0].last(),
                        paths[3].last(),
                        paths[4].last().map(|(pc, t)| (pc * 4, t))
                    ),
                ));
            }
        }
        ensure(paths[0] == paths[1], "preopt.path")?;
        if paths[3] != paths[4] {
            let step = paths[3]
                .iter()
                .zip(&paths[4])
                .take_while(|(l, r)| l == r)
                .count();
            return Err(reject(
                "path",
                format!(
                    "path {k} step {step} target index/edge {:?} binary byte/edge {:?}",
                    paths[3].get(step),
                    paths[4].get(step).map(|(pc, t)| (pc * 4, t))
                ),
            ));
        }
        for (c, p) in coverage.iter_mut().zip(&paths) {
            c.add(p, k)
        }
        // Intern repeated traces, including alternations on adjacent inputs.
        let key = [
            paths[0].as_slice(),
            paths[2].as_slice(),
            paths[3].as_slice(),
        ];
        if let Some((_, hi, id)) = history.intervals.last_mut()
            && history.paths[*id].each_ref().map(Vec::as_slice) == key
        {
            *hi = k;
            continue;
        }
        let owned = key.map(<[_]>::to_vec);
        let id = *index.entry(owned).or_insert_with_key(|v| {
            let next = history.paths.len();
            history.paths.push(v.clone());
            next
        });
        history.intervals.push((k, k, id));
    }
    if target != bin {
        let p = target.iter().zip(&bin).take_while(|(l, r)| l == r).count();
        return Err(reject("target.bytes", format!("index {p} byte {}", 4 * p)));
    }
    for (i, c) in coverage.iter().enumerate() {
        history.reports.push(c.finish(
            names[i],
            |pc| match i {
                0 => source[pc][0] == 16,
                1 => pre[pc][0] == 16,
                2 => post[pc][0] == 16,
                3 => matches!(target[pc].op, Cbz | BCond),
                _ => matches!(bin[pc].op, Cbz | BCond),
            },
            if i == 4 { 4 } else { 1 },
        )?);
    }
    Ok(history)
}

impl History {
    pub fn native_path(p: &PathTrace, unit: usize) -> Vec<(&'static str, usize, &'static str)> {
        p.iter()
            .map(|&(i, t)| {
                (
                    "code",
                    usize::from(i) * unit,
                    ["next", "taken", "fallthrough", "jump", "end"][t as usize],
                )
            })
            .collect()
    }
    pub fn cuts(
        &self,
        rows: &[(u16, u16, usize)],
        pre: &[[u8; 4]],
        optimized: &[[u8; 4]],
    ) -> Value {
        let locations = |p: &PathTrace, program: &[[u8; 4]]| {
            let [_, a, b, c] = program[usize::from(p[p.len() - 1].0)];
            [a, b, c].map(|r| format!("R{r}"))
        };
        let mut identity = Vec::new();
        let mut optimized_paths = Vec::new();
        let mut logical = Vec::new();
        let mut post_target = Vec::new();
        let mut target_binary = Vec::new();
        for &(lo, hi, i) in rows {
            let [source, post, target] = &self.paths[i];
            let out = ["X0", "X1", "X2"];
            let t = Self::native_path(target, 1);
            let b = Self::native_path(target, 4);
            logical.push((lo, hi, source, post, source.len()));
            identity.push((lo, hi, source, source, locations(source, pre)));
            optimized_paths.push((lo, hi, source, post, locations(post, optimized)));
            post_target.push((lo, hi, post, t.clone(), out));
            target_binary.push((lo, hi, t, b, out));
        }
        value!({"format":"rivo.arm.cuts/1","original":logical,"sourcePreopt":identity,"preoptPost":optimized_paths,"postTarget":post_target,"targetBinary":target_binary})
    }
}
