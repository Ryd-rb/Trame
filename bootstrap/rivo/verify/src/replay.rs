use super::*;
use engine::Program;
use trame_isa_models::source;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    Next,
    Taken,
    Fallthrough,
    Jump,
    End,
}
pub type Path = Vec<(usize, Edge)>;
type History = Vec<(usize, u8)>;
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    pub lo: u16,
    pub hi: u16,
    pub source: History,
    pub preopt: History,
    pub postopt: History,
    pub target: Path,
    pub binary: Path,
    pub ticks: u8,
    pub outputs: [String; 3],
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claims {
    pub cuts: Vec<Cut>,
    pub results: Vec<(u16, [u64; 3])>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Stage {
    pub stage: &'static str,
    pub artifact: Option<Artifact>,
    pub model: &'static str,
    pub inputs: u32,
    pub inventory: Vec<(usize, String)>,
    pub witnesses: Vec<(usize, String, u16)>,
    pub proved_classes: Vec<&'static str>,
    pub missing: Vec<String>,
    pub exclusion: Option<&'static str>,
}
pub(crate) const NAMES: [&str; 7] = [
    "source", "preopt", "postopt", "target", "binary", "circuit", "faults",
];
pub(crate) const EXCLUSIONS: [&str; 2] = [
    "Pure register CPU region without circuit implementation",
    "Healthy CPU model without fault inputs",
];
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Report {
    pub stages: Vec<Stage>,
    pub cuts: Vec<Cut>,
    pub base: String,
    pub image: String,
    pub clobbers: Vec<u8>,
    pub flags: bool,
    pub relocations: Vec<(usize, usize)>,
    pub selected: Vec<Instruction>,
    pub bindings: BTreeMap<String, Artifact>,
    pub registers: [String; 3],
    pub results: Vec<[u64; 3]>,
    /// Private claimed ownership and uncovered post sites, distinct from checked histories.
    pub spans: Vec<(usize, usize, usize)>,
    pub eliminated: Vec<usize>,
}
impl Report {
    pub fn revalidate(&self, u: &Closure, out: &Closure) -> Result<()> {
        need(
            *self == check_bytes(u, out)?,
            "stale",
            "subject, model or evidence changed",
        )
    }
}
pub(crate) fn compare<T: Eq + std::fmt::Debug>(
    k: u16,
    stage: &'static str,
    a: &[(usize, T)],
    b: &[(usize, T)],
) -> Result<()> {
    if a != b {
        let n = a.iter().zip(b).take_while(|(l, r)| l == r).count();
        let pc = a.get(n).or_else(|| b.get(n)).unwrap().0;
        return Err(div(
            "path",
            k,
            pc,
            n,
            format!("{stage} {:?} vs {:?}", a.get(n), b.get(n)),
        ));
    }
    Ok(())
}
fn div(code: &'static str, k: u16, pc: usize, event: usize, why: impl std::fmt::Display) -> Issue {
    Issue::reject(code, format!("input {k} pc {pc} event {event} {why}"))
}
struct Ledger {
    sites: Vec<(usize, u8, &'static str)>,
    hits: Vec<[Option<u16>; 5]>,
}
impl Ledger {
    fn portable(p: &core16::CheckedCode) -> Self {
        let mut sites = vec![];
        for (pc, i) in p.instructions().iter().enumerate() {
            match i.fields()[0] {
                16 => sites.extend([(pc, 1, "zero"), (pc, 2, "nonzero")]),
                17 => sites.push((pc, 3, "jump")),
                18 => sites.push((pc, 4, "ret")),
                _ => sites.push((pc, 0, "next")),
            }
        }
        Self {
            sites,
            hits: vec![[None; 5]; p.instructions().len()],
        }
    }
    fn native(ops: &[Instruction], index: bool) -> Self {
        let mut sites = vec![];
        for (i, x) in ops.iter().enumerate() {
            let pc = if index { i } else { x.pc };
            match x.op {
                Op::Flags(..) | Op::Branch(..) => {
                    sites.extend([(pc, 1, "taken"), (pc, 2, "fallthrough")])
                }
                Op::Jump(_) => sites.push((pc, 3, "jump")),
                _ if i + 1 == ops.len() => sites.push((pc, 4, "end")),
                _ => sites.push((pc, 0, "next")),
            }
        }
        Self {
            sites,
            hits: vec![
                [None; 5];
                if index {
                    ops.len()
                } else {
                    ops.last().unwrap().pc + 1
                }
            ],
        }
    }
    fn finish(self, i: usize, p: Profile, binding: Option<Artifact>) -> Result<Stage> {
        let mut stage = Stage {
            stage: NAMES[i],
            artifact: binding,
            model: if i < 3 { "UM16/1" } else { p.model() },
            inputs: if i < 5 { 65536 } else { 0 },
            inventory: vec![],
            witnesses: vec![],
            proved_classes: vec![],
            missing: vec![],
            exclusion: if i >= 5 {
                Some(EXCLUSIONS[i - 5])
            } else {
                None
            },
        };
        for (pc, t, label) in self.sites {
            let k = self.hits[pc][t as usize].ok_or_else(|| {
                Issue::reject(
                    "coverage",
                    format!(
                        "equivalent over 65536 inputs, unreachable {} pc {pc} {label}",
                        stage.stage
                    ),
                )
            })?;
            stage.inventory.push((pc, label.to_string()));
            stage.witnesses.push((pc, label.to_string(), k));
        }
        if i < 5 {
            stage.proved_classes.push("finite-u16")
        }
        if i == 3 || i == 4 {
            stage
                .proved_classes
                .extend(["forward-cfg", "scratch-independent", "preserved-state"])
        }
        Ok(stage)
    }
}
pub(crate) fn pins(s: &Subject, ops: &[Instruction]) -> Result<()> {
    let mut end = 0;
    let boundary = |x| x == s.code.len() || ops.binary_search_by_key(&x, |i| i.pc).is_ok();
    for (start, bytes) in &s.pins {
        let stop = start
            .checked_add(bytes.len())
            .ok_or_else(|| Issue::reject("pin-range", "overflow"))?;
        need(
            !bytes.is_empty()
                && *start >= end
                && stop <= s.code.len()
                && boundary(*start)
                && boundary(stop),
            "pin-range",
            "expected sorted disjoint whole instructions",
        )?;
        for (j, (&a, &b)) in bytes.iter().zip(&s.code[*start..stop]).enumerate() {
            if a != b {
                return Err(
                    Issue::reject("pin", format!("required {a:02x} loaded {b:02x}")).at(start + j),
                );
            }
        }
        end = stop
    }
    Ok(())
}
pub(crate) fn verify(s: Subject, assets: [Artifact; 5], claims: Option<&Claims>) -> Result<Report> {
    let [text, um16, post] = s.portable;
    let src = core16::parse_program(text)?;
    let pre = core16::decode(um16)?;
    need(
        src.instructions() == pre.instructions() && image(text)? == um16,
        "source-binding",
        "source.um16 differs from original",
    )?;
    let machine = source::Program::decode(um16).map_err(|e| Issue::reject(e.code, e.detail))?;
    let opt = core16::parse_program(post)?;
    need(
        s.base.is_multiple_of(s.profile.align())
            && s.base.checked_add(s.code.len() as u64).is_some(),
        "layout",
        "alignment or exclusive end overflow",
    )?;
    // The exclusive end is a runner boundary and must also be representable.
    let end = s.base + s.code.len() as u64;
    let valid = match s.profile {
        Profile::X86 => end < (1u64 << 47) || s.base >= 0xffff_8000_0000_0000,
        Profile::Arm => end < (1u64 << 48) || s.base >= 0xffff_0000_0000_0000,
        Profile::Rv => true,
    };
    need(valid, "layout", "noncanonical address or hole crossing")?;
    let loaded = disassemble(s.profile, s.code)?;
    pins(&s, &loaded)?;
    need(
        s.target == loaded,
        "selection",
        "typed instructions differ from loaded image",
    )?;
    let sym = Program::build(s.profile, &s.target, s.code.len())?;
    let bin = Program::build(s.profile, &loaded, s.code.len())?;
    let blank = || Ledger {
        sites: vec![],
        hits: vec![],
    };
    let mut ledgers = [
        Ledger::portable(&src),
        Ledger::portable(&pre),
        Ledger::portable(&opt),
        Ledger::native(&s.target, true),
        Ledger::native(&loaded, false),
        blank(),
        blank(),
    ];
    let mut cuts: Vec<Cut> = vec![];
    let mut results = Vec::with_capacity(65536);
    let mut target = vec![];
    let mut binary = vec![];
    let mut source = vec![];
    let mut postopt = vec![];
    let mut retained = 0;
    let mut claimed = 0;
    if let Some(c) = claims {
        let mut next = 0;
        for cut in &c.cuts {
            need(
                u32::from(cut.lo) == next && cut.hi >= cut.lo,
                "partition",
                "gap or overlap in finite cuts",
            )?;
            next = u32::from(cut.hi) + 1;
        }
        need(next == 65536, "partition", "incomplete u16 domain")?;
        need(
            c.results.windows(2).all(|pair| pair[0].0 < pair[1].0),
            "results",
            "unordered or duplicate result",
        )?;
    }
    let registers = s.profile.labels().map(String::from);
    for k in 0..=u16::MAX {
        let a = core16::trace(&src, k);
        let b = machine.run(k);
        let c = core16::trace(&opt, k);
        source.clear();
        postopt.clear();
        source.extend(a.steps.iter().map(|x| (x.pc as usize, x.outcome as u8)));
        postopt.extend(c.steps.iter().map(|x| (x.pc as usize, x.outcome as u8)));
        compare(k, "preopt", &source, &b.steps)?;
        if a.ticks() > s.max_ticks {
            return Err(div(
                "ticks",
                k,
                source[s.max_ticks as usize].0,
                s.max_ticks as usize,
                "bound exceeded",
            ));
        }
        let expected = a.result.map(u64::from);
        let ir = sym.symbolic(k, &mut target);
        let raw = bin.loaded(k, &mut binary);
        if let Some(c) = claims {
            if k > c.cuts[claimed].hi {
                claimed += 1
            }
            let claim = &c.cuts[claimed];
            if a.ticks() != claim.ticks {
                return Err(div(
                    "ticks",
                    k,
                    source.last().unwrap().0,
                    source.len() - 1,
                    format!("{} vs {}", a.ticks(), claim.ticks),
                ));
            }
            compare(k, "source", &source, &claim.source)?;
            compare(k, "preopt", &b.steps, &claim.preopt)?;
            compare(k, "postopt", &postopt, &claim.postopt)?;
            compare(k, "target", &target, &claim.target)?;
            compare(k, "binary", &binary, &claim.binary)?;
            need(registers == claim.outputs, "abi", "output registers")?;
            if let Ok(j) = c.results.binary_search_by_key(&k, |x| x.0)
                && c.results[j].1 != raw
            {
                return Err(div(
                    "result",
                    k,
                    binary.last().unwrap().0,
                    source.len() - 1,
                    "forged result",
                ));
            }
        }
        for (stage, pc, v) in [
            (
                "preopt",
                b.steps.last().unwrap().0,
                b.outputs.map(u64::from),
            ),
            (
                "postopt",
                postopt.last().unwrap().0,
                c.result.map(u64::from),
            ),
            ("target", target.last().unwrap().0, ir),
            ("binary", binary.last().unwrap().0, raw),
        ] {
            if expected != v {
                let lane = expected.iter().zip(v).position(|(&x, y)| x != y).unwrap();
                let reg = s.profile.outputs()[lane];
                let writer = target
                    .iter()
                    .rev()
                    .map(|(i, _)| &s.target[*i])
                    .find(|ins| ins.op.dest() == Some(reg))
                    .map(|ins| ins.pc);
                return Err(div(
                    "result",
                    k,
                    pc,
                    source.len() - 1,
                    format!(
                        "{stage} return {v:?} expected {expected:?}, lane {lane}, register {reg}, last writer byte pc {writer:?}, final byte pc {}",
                        binary.last().unwrap().0
                    ),
                ));
            }
        }
        if target.len() != binary.len() {
            return Err(div("path", k, 0, 0, "native path lengths"));
        }
        for (j, (&(ix, edge), &(pc, label))) in target.iter().zip(&binary).enumerate() {
            if s.target[ix].pc != pc || edge != label {
                return Err(div("path", k, pc, j, "target to binary"));
            }
            ledgers[3].hits[ix][edge as usize].get_or_insert(k);
            ledgers[4].hits[pc][label as usize].get_or_insert(k);
        }
        for (l, path) in ledgers.iter_mut().zip([&source, &b.steps, &postopt]) {
            for &(pc, t) in path {
                l.hits[pc][t as usize].get_or_insert(k);
            }
        }
        if let Some(last) = cuts.last_mut()
            && last.source == source
            && last.postopt == postopt
            && last.target == target
            && last.binary == binary
        {
            last.hi = k;
        } else {
            retained += source.len() * 2 + postopt.len() + target.len() + binary.len();
            if retained > 4_000_000 {
                return Err(Issue::pending("cut storage exceeds four million steps"));
            }
            cuts.push(Cut {
                lo: k,
                hi: k,
                source: source.clone(),
                preopt: b.steps,
                postopt: postopt.clone(),
                target: target.clone(),
                binary: binary.clone(),
                ticks: a.ticks(),
                outputs: registers.clone(),
            })
        }
        results.push(raw);
    }
    let stages = ledgers
        .into_iter()
        .enumerate()
        .map(|(i, l)| l.finish(i, s.profile, assets.get(i).cloned()))
        .collect::<Result<_>>()?;
    Ok(Report {
        spans: vec![],
        eliminated: vec![],
        stages,
        cuts,
        base: format!("{:016x}", s.base),
        image: hash(s.code),
        clobbers: bin.clobbers,
        flags: bin.flags,
        relocations: loaded
            .iter()
            .filter_map(|i| i.op.target().map(|t| (i.pc, t)))
            .collect(),
        selected: s.target,
        bindings: s.bindings,
        registers,
        results,
    })
}
