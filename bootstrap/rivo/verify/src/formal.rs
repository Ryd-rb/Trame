//! Separate chapter 15 closed records and a versioned finite-proof vocabulary.
//! This library has no authenticated authority store and cannot issue eligibility.
use super::*;
use std::collections::BTreeSet;
use trame_refinement::{id, records::*};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub format: String,
    pub profile: String,
    pub base: String,
    pub entry: usize,
    pub end: usize,
    pub model: Artifact,
    pub post: Artifact,
    pub image: Artifact,
    pub clobbers: Vec<u8>,
    pub flags: bool,
    pub instructions: Vec<Instruction>,
    pub relocations: Vec<(usize, usize)>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Diagnostic {
    pub code: String,
    pub stage: String,
    pub detail: String,
    pub witness: Option<Artifact>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verdict {
    pub format: String,
    pub request: Artifact,
    pub checker: Artifact,
    pub status: String,
    pub reports: Vec<Artifact>,
    pub diagnostics: Vec<Diagnostic>,
    pub released: Option<Artifact>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Loader {
    format: String,
    operation: String,
    effects: Vec<wire::Value>,
    continuation: String,
}
struct Store<'a> {
    objects: &'a Closure,
    seen: BTreeSet<String>,
}
impl<'a> Store<'a> {
    fn get(&mut self, a: &Artifact) -> Result<&'a [u8]> {
        if a.bytes as usize > LIMIT {
            return Err(Issue::pending("artifact exceeds four MiB"));
        }
        self.seen.insert(a.name.clone());
        a.resolve(self.objects)
            .map_err(|e| Issue::reject("artifact", e))
    }
    fn record<T: serde::de::DeserializeOwned + Serialize>(&mut self, a: &Artifact) -> Result<T> {
        parse(self.get(a)?)
    }
    fn tag(&mut self, a: &Artifact, want: &str) -> Result<()> {
        let actual: String = self.record(a)?;
        if actual != want {
            return Err(Issue::pending(format!("expected {want}")));
        }
        Ok(())
    }
}
type History = Vec<(usize, u8)>;
type Triples = Vec<(String, usize, Edge)>;
type Rows<A, B> = Vec<(u16, u16, A, B, [String; 3])>;
fn path(v: &Triples) -> Result<Path> {
    v.iter()
        .map(|(asset, x, edge)| {
            need(
                asset == "code" && *x <= i32::MAX as usize,
                "cut",
                "invalid asset or location",
            )?;
            Ok((*x, *edge))
        })
        .collect()
}
// Partitions may differ across relations. Visit each intersection, never just a
// single representative of a submitted interval that spans several real paths.
fn intersections<A, B>(
    rows: Rows<A, B>,
    report: &Report,
    mut check: impl FnMut(&Cut, u16, &A, &B, &[String; 3]) -> Result<()>,
) -> Result<()> {
    let mut next = 0u32;
    let mut i = 0;
    for (lo, hi, a, b, out) in rows {
        need(
            u32::from(lo) == next && lo <= hi,
            "partition",
            "gap or overlap",
        )?;
        while next <= u32::from(hi) {
            let real = &report.cuts[i];
            check(real, next as u16, &a, &b, &out)?;
            next = u32::from(real.hi.min(hi)) + 1;
            if next > u32::from(real.hi) {
                i += 1
            }
        }
    }
    need(next == 65536, "partition", "incomplete u16 domain")
}
fn relation(
    n: usize,
    data: &[u8],
    report: &Report,
    portable: &[core16::CheckedCode; 2],
) -> Result<()> {
    match n {
        0 | 1 => intersections::<History, History>(parse(data)?, report, |r, k, l, h, out| {
            let (a, b) = if n == 0 {
                (&r.source, &r.preopt)
            } else {
                (&r.preopt, &r.postopt)
            };
            replay::compare(k, replay::NAMES[n], a, l)?;
            replay::compare(k, replay::NAMES[n + 1], b, h)?;
            let w = portable[n].instructions()[b.last().unwrap().0].fields();
            need(
                *out == [w[1], w[2], w[3]].map(|r| format!("r{r}")),
                "cut",
                "portable output locations",
            )
        }),
        2 => intersections::<History, Triples>(parse(data)?, report, |r, k, a, b, out| {
            replay::compare(k, "postopt", &r.postopt, a)?;
            replay::compare(k, "target", &r.target, &path(b)?)?;
            need(out == &r.outputs, "cut", "register labels")
        }),
        _ => intersections::<Triples, Triples>(parse(data)?, report, |r, k, a, b, out| {
            replay::compare(k, "target", &r.target, &path(a)?)?;
            replay::compare(k, "binary", &r.binary, &path(b)?)?;
            need(out == &r.outputs, "cut", "register labels")
        }),
    }
}
/// Validate the technical obligations only. Opaque human authority artifacts
/// are bound to their original bytes for an external decision.
pub fn check_request(raw: &[u8], objects: &Closure) -> Result<Report> {
    let mut c = Store {
        objects,
        seen: BTreeSet::new(),
    };
    let req: Request = parse(raw)?;
    need(
        req.format == "trame.target-request/1" && id(&req.run),
        "request",
        "format or run",
    )?;
    for a in [&req.objective, &req.history, &req.review, &req.tools] {
        let _: wire::Value = c.record(a)?;
    }
    if req.objective.bytes > 1024 * 1024 {
        return Err(Issue::pending("objective size"));
    }
    for a in &req.evidence {
        c.get(a)?;
    }
    if !req.evidence.is_empty() {
        return Err(Issue::pending("unrecognized extension evidence"));
    }
    let plan: Plan = c.record(&req.plan)?;
    need(plan.format == "trame.target-plan/1", "plan", "format")?;
    if plan.faults.is_some() {
        return Err(Issue::pending("fault model"));
    }
    let p = Profile::parse(&plan.profile)?;
    c.tag(&req.model, p.model())?;
    c.tag(&plan.environment, "rivo.fixed-region/1")?;
    c.tag(&plan.features, "rivo.base-registers/1")?;
    c.tag(&plan.observations, "rivo.um16-history/1")?;
    let abi: Abi = c.record(&plan.abi)?;
    need(
        abi.format == "rivo.abi/1" && abi.input == p.input() && abi.outputs == p.outputs(),
        "abi",
        "input or output registers",
    )?;
    let limits: Limits = c.record(&plan.limits)?;
    need(
        limits.format == "rivo.limits/1" && (1..=64).contains(&limits.max_ticks),
        "limits",
        "tick bound",
    )?;
    need(
        req.stages.len() == 7,
        "stages",
        "seven ordered stages required",
    )?;
    let mut assets = vec![];
    for (n, s) in req.stages.iter().enumerate() {
        need(s.stage == replay::NAMES[n], "stages", "stage order")?;
        if n < 5 {
            let a = s
                .artifact
                .as_ref()
                .ok_or_else(|| Issue::reject("stages", "absent executable"))?;
            need(s.exclusion.is_none(), "stages", "executable exclusion")?;
            c.get(a)?;
            assets.push(a.clone())
        } else {
            need(
                s.artifact.is_none() && s.exclusion.as_deref() == Some(replay::EXCLUSIONS[n - 5]),
                "stages",
                "exclusion",
            )?
        }
    }
    need(
        assets[0] == plan.source && assets[4] == req.package,
        "stages",
        "endpoint mismatch",
    )?;
    let pack: Package = c.record(&req.package)?;
    need(
        pack.format == "trame.target-package/1"
            && pack.profile == plan.profile
            && pack.entry == "code"
            && pack.assets.len() == 1,
        "package",
        "expected one code asset",
    )?;
    let item = &pack.assets[0];
    let base = item
        .base
        .as_deref()
        .ok_or_else(|| Issue::reject("layout", "missing base"))?;
    let addr = address(base)?;
    let align = u64::from(item.alignment);
    need(
        item.kind == "code"
            && item.id == "code"
            && align <= 2147483647
            && align.is_power_of_two()
            && align >= p.align()
            && addr.is_multiple_of(align),
        "layout",
        "asset or alignment",
    )?;
    let loader: Loader = c.record(&pack.loader)?;
    need(
        loader.format == "rivo.loader/1"
            && loader.operation == "identity"
            && loader.effects.is_empty()
            && loader.continuation == "exclusive-end-runner-boundary",
        "loader",
        "fixed identity loader required",
    )?;
    let code = c.get(&item.content)?;
    let selection: Selection = c.record(&assets[3])?;
    need(
        selection.format == "rivo.typed/1"
            && selection.profile == plan.profile
            && selection.model == req.model
            && selection.post == assets[2]
            && selection.image == item.content
            && selection.entry == 0
            && selection.end == code.len()
            && selection.base == base,
        "selection",
        "typed target binding",
    )?;
    let mut pins = vec![];
    let mut budget = code.len();
    for pin in &plan.pins {
        need(
            pin.bytes.bytes > 0 && pin.bytes.bytes as usize <= budget,
            "pin-range",
            "aggregate pin length exceeds asset",
        )?;
        budget -= pin.bytes.bytes as usize;
        let pc: PinContract = c.record(&pin.contract)?;
        need(
            pin.offset <= 2147483647
                && pin.asset == "code"
                && pc.format == "rivo.enclosing-pin/1"
                && pc.package == req.package
                && pc.source == plan.source
                && pc.abi == plan.abi
                && pc.asset == pin.asset
                && pc.offset == pin.offset
                && pc.length == pin.bytes.bytes,
            "pin-contract",
            "whole region contract mismatch",
        )?;
        pins.push((pin.offset as usize, c.get(&pin.bytes)?.to_vec()));
    }
    pins.sort_by_key(|x| x.0);
    let maps: Maps = c.record(&req.maps)?;
    need(
        maps.format == "trame.target-maps/1" && maps.relations.len() == 4,
        "maps",
        "four relations required",
    )?;
    let mut tables = vec![];
    for (n, rel) in maps.relations.iter().enumerate() {
        let proof: Proof = c.record(&rel.proof)?;
        need(
            rel.from == assets[n]
                && rel.to == assets[n + 1]
                && proof.format == "rivo.finite/1"
                && proof.from == rel.from
                && proof.to == rel.to
                && proof.cuts == rel.cuts,
            "maps",
            "relation or proof endpoints",
        )?;
        if proof.method != "exhaustive-u16/1" {
            return Err(Issue::pending("unsupported proof method"));
        }
        tables.push(c.get(&rel.cuts)?);
    }
    let text = c.get(&assets[0])?;
    let pre = c.get(&assets[1])?;
    let post = c.get(&assets[2])?;
    let contract = core16::parse_contract(c.get(&req.contract)?)?;
    let portable = [core16::parse_program(pre)?, core16::parse_program(post)?];
    let um = image(pre)?;
    need(
        c.seen.len() == objects.len() && !objects.contains_key("request.trc"),
        "closure",
        "unexpected object or request collision",
    )?;
    let mut bindings: BTreeMap<_, _> = objects
        .iter()
        .map(|(k, b)| (k.clone(), Artifact::bind(k, b)))
        .collect();
    bindings.insert("request.trc".into(), Artifact::bind("request.trc", raw));
    let report = replay::verify(
        Subject {
            portable: [text, &um, post],
            profile: p,
            base: addr,
            code,
            target: selection.instructions,
            pins,
            max_ticks: limits.max_ticks,
            bindings,
        },
        assets.try_into().unwrap(),
        None,
    )?;
    let scratch = report
        .clobbers
        .iter()
        .copied()
        .filter(|&r| p.scratch(r))
        .collect::<Vec<_>>();
    need(
        selection.clobbers == report.clobbers
            && selection.flags == report.flags
            && abi.clobbers == scratch,
        "clobber",
        "effective register or flag writes",
    )?;
    need(
        selection.relocations == report.relocations,
        "relocation",
        "branch destinations differ",
    )?;
    for (n, t) in tables.into_iter().enumerate() {
        relation(n, t, &report, &portable)?
    }
    core16::check_finite(&contract, &core16::parse_program(text)?)?;
    Ok(report)
}
/// Materialize a non-releasing verdict and its exact stage report objects in memory.
pub fn decide(raw: &[u8], c: &Closure, checker: &[u8]) -> Result<(Vec<u8>, Closure)> {
    if raw.len() > LIMIT || checker.len() > i32::MAX as usize {
        return Err(Issue::pending("verdict artifact size"));
    }
    let mut reports = Closure::new();
    let mut v = Verdict {
        format: "trame.target-verdict/1".into(),
        request: Artifact::bind("request.trc", raw),
        checker: Artifact::bind("checker", checker),
        status: "unresolved".into(),
        reports: vec![],
        diagnostics: vec![],
        released: None,
    };
    let issue = match check_request(raw, c) {
        Ok(r) => {
            for stage in r.stages {
                let name = format!("{}.report.trc", stage.stage);
                let data = wire::to_vec(&stage)?;
                if data.len() > LIMIT {
                    return Err(Issue::pending("report size"));
                }
                v.reports.push(Artifact::bind(&name, &data));
                reports.insert(name, data);
            }
            Issue::pending(
                "technical replay passed, authenticated model, objective, review and release authority unavailable",
            )
        }
        Err(e) => e,
    };
    v.status = issue.status.into();
    v.diagnostics.push(Diagnostic {
        code: issue.code.replace('_', "-").to_ascii_lowercase(),
        stage: "request".into(),
        detail: issue.detail,
        witness: None,
    });
    Ok((wire::to_vec(&v)?, reports))
}
/// Wire inspection is not authentication. An eligibility claim requires an external authority.
pub fn inspect_verdict(
    raw: &[u8],
    request: &[u8],
    checker: &[u8],
    objects: &Closure,
) -> Result<Verdict> {
    if request.len() > LIMIT || checker.len() > i32::MAX as usize {
        return Err(Issue::pending("verdict artifact size"));
    }
    let v: Verdict = parse(raw)?;
    need(v.reports.len() <= 7, "verdict", "too many stage reports")?;
    need(
        v.format == "trame.target-verdict/1"
            && v.request == Artifact::bind("request.trc", request)
            && v.checker == Artifact::bind("checker", checker),
        "verdict",
        "subject or checker binding",
    )?;
    let mut names = BTreeSet::new();
    let mut prior = None;
    for a in &v.reports {
        let data = a.resolve(objects).map_err(|e| Issue::reject("report", e))?;
        let report: wire::Value = parse(data)?;
        let pos = replay::NAMES
            .iter()
            .position(|name| report["stage"] == wire::Value::String((*name).into()))
            .ok_or_else(|| Issue::reject("report", "unknown stage"))?;
        need(
            names.insert(&a.name) && prior.is_none_or(|x| x < pos),
            "report",
            "duplicate or unordered stage",
        )?;
        prior = Some(pos);
    }
    for d in &v.diagnostics {
        need(
            id(&d.code) && id(&d.stage) && !d.detail.is_empty(),
            "diagnostic",
            "fields",
        )?;
        if let Some(a) = &d.witness {
            a.resolve(objects)
                .map_err(|e| Issue::reject("witness", e))?;
        }
    }
    if v.status == "eligible" {
        let req: Request = parse(request)?;
        need(
            v.reports.len() == 7
                && v.diagnostics.is_empty()
                && v.released.as_ref() == Some(&req.package),
            "verdict",
            "eligibility shape",
        )?;
        return Err(Issue::pending("cannot authenticate eligibility"));
    }
    need(
        matches!(
            v.status.as_str(),
            "reject" | "unresolved" | "stop" | "ask_human"
        ) && !v.diagnostics.is_empty()
            && v.released.is_none(),
        "verdict",
        "non-release obligations",
    )?;
    Ok(v)
}

/// Exact replay of a verdict emitted by this checker. External stops remain
/// inspectable, but only a full reconstruction can validate our own reports.
pub fn replay_verdict(
    raw: &[u8],
    request: &[u8],
    checker: &[u8],
    c: &Closure,
    reports: &Closure,
) -> Result<()> {
    inspect_verdict(raw, request, checker, reports)?;
    let (fresh, objects) = decide(request, c, checker)?;
    need(
        raw == fresh && *reports == objects,
        "stale",
        "verdict or reports differ from fresh replay",
    )
}
