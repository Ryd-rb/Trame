use crate::{
    Fault, Result, evidence,
    io::{Stage, checked},
    machine::Rules,
    peer::Peers,
    replay::{self, Cut},
    transform::{self, Code},
    unit::{Unit, hash},
};
use std::{
    collections::{BTreeSet, VecDeque},
    fs,
    path::Path,
};
use trame_vm::{Program, TraceStep};
use trame_wire::compact::{Value, value};

pub const MAX_BUDGET: usize = 16;
type Cost = [u64; 3];
struct Candidate {
    code: Code,
    post: Vec<u8>,
    edit: String,
    parent: usize,
}

fn encode_cut(c: &Cut) -> Value {
    let path = |p: &[TraceStep]| {
        p.iter()
            .map(|s| [s.pc, s.outcome as u8])
            .collect::<Vec<_>>()
    };
    value!([
        c.lo,
        c.hi,
        path(&c.original),
        path(&c.post),
        c.outputs,
        c.logical_ticks
    ])
}

fn report(unit: &Unit, c: &Candidate, rules: &mut Rules, attempt: usize) -> Result<Cost> {
    let program = Program::from_source(&c.post)?;
    let checked = replay::screen(&unit.source, &program)?;
    replay::check_cuts(&unit.source, &program, &checked.cuts)?;
    let a = transform::analyze(&c.code, rules)?;
    let peak = a
        .before
        .iter()
        .map(|m| m.count_ones())
        .max()
        .unwrap_or_default();
    let cost = [c.code.len() as u64, checked.total, u64::from(peak)];
    let post = hash(&c.post);
    evidence(
        value!({"format":"rivo.screen/1","attempt":attempt,"edit":c.edit,"parent":c.parent,
        "post":post,"sourceSites":checked.source_sites,"postSites":checked.post_sites,
        "writes":a.writes,"liveBefore":a.before,"modelCost":cost,"worstRows":checked.worst,
        "cuts":checked.cuts.len(),"inputs":65536u64}),
    )?;
    for chunk in checked.cuts.chunks(256) {
        let rows = chunk.iter().map(encode_cut).collect::<Vec<_>>();
        evidence(value!({"format":"rivo.cuts/1","post":post,"rows":rows}))?;
    }
    Ok(cost)
}

fn frontier(rules: &Rules, entries: &[(usize, Cost)]) -> Result<Vec<usize>> {
    let mut ids = Vec::new();
    for &(id, cost) in entries {
        let mut dominated = false;
        for &(other, rival) in entries {
            if other != id && rules.dominates(rival, cost)? {
                dominated = true;
                break;
            }
        }
        if !dominated {
            ids.push(id)
        }
    }
    ids.sort_unstable();
    Ok(ids)
}
fn prune(i: usize, edit: &str, reason: &str, detail: &str) -> Result<()> {
    evidence(
        value!({"format":"rivo.prune/1","attempt":i,"edit":edit,"code":reason,"detail":detail}),
    )
}

#[derive(Clone, Copy)]
enum Edit {
    Simplify,
    Mask,
    Swap(usize),
}
impl Edit {
    fn name(self) -> String {
        match self {
            Self::Simplify => "simplify".into(),
            Self::Mask => "mask".into(),
            Self::Swap(i) => format!("swap-{i}"),
        }
    }
    fn apply(self, code: &Code, rules: &mut Rules) -> Result<Code> {
        match self {
            Self::Simplify => transform::simplify(code, rules),
            Self::Mask => transform::mask(code).map_err(|why| Fault::bad("mask", why)),
            Self::Swap(i) => {
                let mut next = code.clone();
                next.swap(i, i + 1);
                Ok(next)
            }
        }
    }
}

fn expand(
    parent: usize,
    code: &Code,
    rules: &mut Rules,
    queue: &mut VecDeque<(usize, Edit)>,
) -> Result<()> {
    let a = transform::analyze(code, rules)?;
    for (pos, edit) in [Edit::Simplify, Edit::Mask].into_iter().enumerate() {
        if parent == 0 {
            queue.push_back((parent, edit))
        } else {
            queue.insert((pos + 1).min(queue.len()), (parent, edit))
        }
    }
    for pc in a.swaps {
        queue.push_back((parent, Edit::Swap(pc)))
    }
    Ok(())
}

/// The offline port emits proposals only. No target ranking is inferred.
/// With pinned peers, reject a failed baseline and skip rejected alternatives.
pub fn search(input: &Path, dest: &Path, budget: usize, peers: Option<&Peers>) -> Result<String> {
    if budget > MAX_BUDGET {
        return Err(Fault::bad("budget", "maximum 16 edits"));
    }
    let input = checked(input, false)?;
    let dest = checked(dest, true)?;
    let unit = Unit::load(&input)?;
    let parent = dest
        .parent()
        .ok_or_else(|| Fault::bad("path", "no parent"))?;
    if dest.starts_with(&input) || fs::canonicalize(parent)?.starts_with(fs::canonicalize(&input)?)
    {
        return Err(Fault::bad("path", "OUT inside U"));
    }
    let stage = Stage::new(&dest)?;
    let scratch = Stage::new(&dest)?;
    let mut rules = Rules::load()?;
    let mut candidates: Vec<Candidate> = Vec::new();
    let mut queue: VecDeque<(usize, Edit)> = VecDeque::new();
    let mut ranks = Vec::new();
    let mut seen = BTreeSet::new();
    let mut attempt = 0;
    let mut rejected = 0;
    let mut first = Some(Candidate {
        code: unit.original(),
        post: unit.raw[0].clone(),
        edit: "identity".into(),
        parent: 0,
    });
    let mut supplied = unit.post.instructions() != unit.source.instructions();
    evidence(
        value!({"format":"rivo.search/1","budget":budget,"seed":0u64,"measurementBudget":0u64,
        "profile":unit.plan.profile,"allowance":unit.plan.allowance(),"pins":unit.plan.pins,"source":hash(&unit.raw[0]),
        "um16":hash(&unit.raw[1]),"plan":hash(&unit.raw[3]),"suppliedPost":hash(&unit.raw[2]),
        "mode":if peers.is_some(){"process"}else{"proposal"},"maxInputsPerPass":65536u64}),
    )?;
    loop {
        let c = if let Some(c) = first.take() {
            c
        } else {
            if attempt == budget {
                break;
            }
            if supplied {
                supplied = false;
                attempt += 1;
                let image = trame_encode::emit(&trame_wire::Program {
                    format: "um.program/1".into(),
                    profile: "UM16".into(),
                    code: unit.post.instructions().to_vec(),
                })?;
                Candidate {
                    code: transform::rows(&image),
                    post: unit.raw[2].clone(),
                    parent: 0,
                    edit: "supplied".into(),
                }
            } else {
                let Some((parent, edit)) = queue.pop_front() else {
                    break;
                };
                attempt += 1;
                let name = edit.name();
                let code = match edit.apply(&candidates[parent].code, &mut rules) {
                    Ok(code) => code,
                    Err(e) if e.exit == 4 => {
                        prune(attempt, &name, &e.code, &e.detail)?;
                        continue;
                    }
                    Err(e) => return Err(e),
                };
                Candidate {
                    post: transform::text(&code)?,
                    code,
                    parent,
                    edit: name,
                }
            }
        };
        if !seen.insert(c.code.clone()) {
            prune(attempt, &c.edit, "duplicate", "identical UM16 words")?;
            continue;
        }
        let mut cost = match report(&unit, &c, &mut rules, attempt) {
            Ok(cost) => cost,
            Err(e) if attempt > 0 && e.exit == 4 => {
                prune(attempt, &c.edit, &e.code, &e.detail)?;
                continue;
            }
            Err(e) => return Err(e),
        };
        let index = candidates.len();
        if let Some(peers) = peers {
            let u = scratch.path().join(format!("unit-{attempt}"));
            let e = scratch.path().join(format!("emit-{attempt}"));
            unit.write(&u, &c.post)?;
            match peers.assess(&unit, &c.post, &u, &e) {
                Ok(len) => {
                    cost[0] = len as u64;
                    ranks.push((index, cost));
                }
                Err(e)
                    if attempt > 0 && matches!(e.code.as_str(), "peer.reject" | "pin.conflict") =>
                {
                    rejected += 1;
                    prune(attempt, &c.edit, &e.code, &e.detail)?;
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
        let dir = stage.path().join(format!("{index:04}"));
        unit.write(&dir, &c.post)?;
        evidence(
            value!({"format":"rivo.candidate/1","attempt":attempt,"index":index,"post":hash(&c.post),"cost":cost,"peerChecked":peers.is_some()}),
        )?;
        if attempt < budget {
            expand(index, &c.code, &mut rules, &mut queue)?
        }
        candidates.push(c);
    }
    let front = frontier(&rules, &ranks)?;
    let count = candidates.len();
    let mode = if peers.is_some() {
        "peer-screened"
    } else {
        "proposal-only"
    };
    let reason = if attempt == budget {
        "budget"
    } else {
        "queue-empty"
    };
    let summary = format!(
        "{mode} candidates={count} attempts={attempt} pruned={} peerRejected={rejected} stop={reason} frontier={front:?}",
        attempt + 1 - count
    );
    evidence(
        value!({"format":"rivo.summary/1","detail":summary,"frontier":front,"outstanding":queue.len(),"physical":false}),
    )?;
    unit.unchanged(&input, &unit.raw[2])?;
    for (i, c) in candidates.iter().enumerate() {
        unit.unchanged(&stage.path().join(format!("{i:04}")), &c.post)?;
    }
    stage.install(&dest)?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ties_tradeoffs_and_dominated_rows() {
        let r = Rules::load().unwrap();
        let data = [
            (3, [5, 3, 7]),
            (1, [5, 3, 7]),
            (2, [3, 4, 7]),
            (0, [6, 9, 7]),
        ];
        assert_eq!(frontier(&r, &data).unwrap(), [1, 2, 3]);
        assert!(frontier(&r, &[]).unwrap().is_empty());
    }
}
