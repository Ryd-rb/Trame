//! Producer-side equivalence screen. Never a replacement for target verification.
use crate::{Fault, Result};
use serde::Serialize;
use trame_vm::{Instruction, Outcome, Program, Trace, TraceStep};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cut {
    pub lo: u16,
    pub hi: u16,
    pub original: Vec<TraceStep>,
    pub post: Vec<TraceStep>,
    pub logical_ticks: u8,
    pub outputs: [u8; 3],
}
#[derive(Debug, Serialize)]
pub struct Witness {
    pub pc: u8,
    pub tag: u8,
    pub first: u16,
    pub hits: u32,
}
#[derive(Debug)]
pub struct Replay {
    pub cuts: Vec<Cut>,
    pub source_sites: Vec<Witness>,
    pub post_sites: Vec<Witness>,
    pub worst: u8,
    pub total: u64,
}

struct Inventory([[Option<(u16, u32)>; 5]; 64]);
impl Inventory {
    fn new() -> Self {
        Self([[None; 5]; 64])
    }
    fn hit(&mut self, k: u16, t: &Trace) {
        for step in &t.steps {
            self.0[step.pc as usize][step.outcome as usize]
                .get_or_insert((k, 0))
                .1 += 1;
        }
    }
    fn finish(&self, p: &Program, stage: &str) -> Result<Vec<Witness>> {
        let mut sites = Vec::new();
        for (pc, row) in p.instructions().iter().enumerate() {
            let tags: &[_] = match row {
                Instruction::Br0(..) => &[Outcome::Zero, Outcome::Nonzero],
                Instruction::Jmp(_) => &[Outcome::Jump],
                Instruction::Ret(..) => &[Outcome::Return],
                _ => &[Outcome::Next],
            };
            for &tag in tags {
                let Some((first, hits)) = self.0[pc][tag as usize] else {
                    return Err(Fault::bad(
                        "coverage",
                        format!("{stage} pc={pc} missing {tag:?}"),
                    ));
                };
                sites.push(Witness {
                    pc: pc as u8,
                    tag: tag as u8,
                    first,
                    hits,
                });
            }
        }
        Ok(sites)
    }
}

fn locations(program: &Program, path: &Trace) -> [u8; 3] {
    match program.instructions()[path.steps.last().expect("returned").pc as usize] {
        Instruction::Ret(a, b, c) => [a, b, c],
        _ => unreachable!(),
    }
}
fn compare(k: u16, a: &Trace, b: &Trace) -> Result<()> {
    if a.result != b.result {
        return Err(Fault::bad(
            "result",
            format!(
                "k={k} expected={:?} actual={:?} source-pc={} post-pc={}",
                a.result,
                b.result,
                a.steps.last().unwrap().pc,
                b.steps.last().unwrap().pc
            ),
        ));
    }
    Ok(())
}
/// Stream all inputs in order. Adjacent inputs merge only when both full
/// paths agree, including the decision labels of equal-successor edges.
pub fn screen(source: &Program, post: &Program) -> Result<Replay> {
    let mut cuts: Vec<Cut> = Vec::new();
    let (mut original, mut optimized) = (Inventory::new(), Inventory::new());
    let mut total = 0;
    let mut worst = 0;
    for k in 0..=u16::MAX {
        let a = source.run(k);
        let b = post.run(k);
        compare(k, &a, &b)?;
        original.hit(k, &a);
        optimized.hit(k, &b);
        total += u64::from(b.ticks);
        worst = worst.max(b.ticks);
        if let Some(c) = cuts.last_mut()
            && c.original == a.steps
            && c.post == b.steps
        {
            c.hi = k;
        } else {
            cuts.push(Cut {
                lo: k,
                hi: k,
                outputs: locations(post, &b),
                logical_ticks: a.ticks,
                original: a.steps,
                post: b.steps,
            });
        }
    }
    Ok(Replay {
        cuts,
        source_sites: original.finish(source, "source")?,
        post_sites: optimized.finish(post, "postopt")?,
        worst,
        total,
    })
}

/// Replay the claimed observation map, without trusting totals or PC-only paths.
pub fn check_cuts(source: &Program, post: &Program, cuts: &[Cut]) -> Result<()> {
    let mut next = 0u32;
    for c in cuts {
        if u32::from(c.lo) != next || c.hi < c.lo {
            return Err(Fault::bad("partition", next.to_string()));
        }
        for k in c.lo..=c.hi {
            let a = source.run(k);
            let b = post.run(k);
            compare(k, &a, &b)?;
            if a.ticks != c.logical_ticks {
                return Err(Fault::bad(
                    "ticks",
                    format!("k={k} expected={} got={}", a.ticks, c.logical_ticks),
                ));
            }
            if a.steps != c.original || b.steps != c.post || locations(post, &b) != c.outputs {
                return Err(Fault::bad("path", format!("k={k}")));
            }
        }
        next = u32::from(c.hi) + 1;
    }
    if next != 65536 {
        return Err(Fault::bad("partition", next.to_string()));
    }
    Ok(())
}
