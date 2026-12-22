//! Producer-owned chapter 15 records, kept outside the closed emission port.
//! The caller retains U and OUT. No invented objective, review, model, tools,
//! checker signature or verdict may fill the coordinator's missing roles.
use super::*;

fn reference(name: &str, bytes: &[u8]) -> Value {
    value!({"name":name,"bytes":bytes.len(),"sha256":hash(bytes)})
}
fn bind(dir: &Path, name: &str, v: Value) -> Result<Value> {
    let bytes = compact::encode(&v).map_err(unresolved)?;
    if bytes.len() > compact::LIMIT {
        return Err(unresolved(
            "large relation needs an approved segmented format",
        ));
    }
    files::put(dir, name, &bytes)?;
    Ok(reference(name, &bytes))
}
fn stage(name: &str, artifact: &Value) -> Value {
    value!({"name":name,"artifact":artifact,"exclusion":null})
}
pub(super) fn write(dir: &Path, raw: &[Vec<u8>; 4], c: &Candidate) -> Result<()> {
    let [source, original, post, plan] = raw;
    let p = Plan::parse(plan)?;
    let source = reference("source.trame", source);
    let abi = bind(
        dir,
        "abi.trc",
        value!({"format":"rivo.arm.abi/1","profile":PROFILE,
        "input":"X0","outputs":["X0","X1","X2"],"scratch":[3,4,5,6,7,8,9,10,11,12,13,14,15],"flags":"NZCV","bits":16}),
    )?;
    let environment = bind(
        dir,
        "environment.trc",
        value!({"format":"rivo.arm.environment/1","base":p.base,"alignment":4,"endian":"little","memory":"fetch-only","loader":"identity"}),
    )?;
    let observations = bind(
        dir,
        "observations.trc",
        value!({"format":"rivo.arm.observations/1","domain":[0,65535],"events":["ret"],"ticks":"source-path-including-ret","compareBits":64}),
    )?;
    let features = bind(
        dir,
        "features.trc",
        value!({"format":"rivo.arm.features/1","manual":c.summary["manual"],"model":c.summary["model"],"extensions":[]}),
    )?;
    let limits = bind(
        dir,
        "limits.trc",
        value!({"format":"rivo.arm.limits/1","sourceRows":64,"maxBytes":1296,"guestFuel":250000}),
    )?;
    let mut pins = Vec::new();
    for (i, (offset, required)) in p.pins.iter().enumerate() {
        // check_pins already established exact equality with these loaded bytes.
        let bytes = &c.code[*offset..*offset + required.len() / 2];
        let name = format!("pin-{i}.bin");
        files::put(dir, &name, bytes)?;
        let contract = bind(
            dir,
            &format!("pin-{i}.trc"),
            value!({"format":"rivo.arm.pin/1","profile":PROFILE,
            "basis":reference("plan.trc",plan),"effects":"enclosing-region","abi":abi,"range":[*offset,*offset+bytes.len()]}),
        )?;
        pins.push(value!({"asset":"code","offset":*offset,"bytes":reference(&name,bytes),"contract":contract}));
    }
    let proposal = bind(
        dir,
        "target-plan.trc",
        value!({"format":"trame.target-plan/1","profile":PROFILE,
        "source":source,"abi":abi,"environment":environment,"observations":observations,"features":features,"limits":limits,"pins":pins,"faults":null}),
    )?;
    let loader = bind(
        dir,
        "loader.trc",
        value!({"format":"rivo.arm.loader/1","mode":"identity","entryOffset":0,"exclusiveEndOffset":c.code.len(),"transformations":[]}),
    )?;
    let code = reference("code.bin", &c.code);
    let package = bind(
        dir,
        "target-package.trc",
        value!({"format":"trame.target-package/1","profile":PROFILE,
        "assets":[{"id":"code","kind":"code","content":code,"base":p.base,"alignment":4}],"entry":"code","loader":loader}),
    )?;
    let typed = bind(
        dir,
        "typed.trc",
        value!({"format":"rivo.arm.typed/1","profile":PROFILE,
        "instructions":c.summary["symbolic"],"fixups":c.summary["fixups"],"allocation":c.summary["allocation"],"writes":c.summary["writes"]}),
    )?;
    let mut stages = Vec::new();
    for (name, artifact) in [
        ("source", source),
        ("preopt", reference("source.um16", original)),
        ("postopt", reference("post.trame", post)),
        ("target", typed),
        ("binary", package.clone()),
    ] {
        stages.push(bind(
            dir,
            &format!("stage-{name}.trc"),
            stage(name, &artifact),
        )?);
    }
    let mut cut_parts = Vec::new();
    for (i, chunk) in c.history.intervals.chunks(128).enumerate() {
        cut_parts.push(bind(
            dir,
            &format!("cuts-{i:04}.trc"),
            c.history.cuts(chunk, words(original)?, &c.post_words),
        )?);
    }
    let evidence = bind(dir, "evidence.trc", c.summary.clone())?;
    let mut relations = Vec::new();
    for (i, projection) in ["sourcePreopt", "preoptPost", "postTarget", "targetBinary"]
        .into_iter()
        .enumerate()
    {
        let cuts = bind(
            dir,
            &format!("relation-{i}.trc"),
            value!({"format":"rivo.arm.cut-index/1","parts":cut_parts,"projection":projection}),
        )?;
        let proof = bind(
            dir,
            &format!("replay-{i}.trc"),
            value!({"format":"rivo.arm.finite-replay/1",
            "domain":[0,65535],"from":stages[i],"to":stages[i+1],"cuts":cuts,"witnesses":evidence,
            "obligations":["reconstruct-paths","preserve-state","compare-return","charge-source-ticks","cover-edges"],"requiresIndependentReplay":true}),
        )?;
        relations.push(value!({"from":stages[i],"to":stages[i+1],"cuts":cuts,"proof":proof}));
    }
    let maps = bind(
        dir,
        "target-maps.trc",
        value!({"format":"trame.target-maps/1","relations":relations}),
    )?;
    for (name, reason) in [
        ("circuit", "ISA region only"),
        ("faults", "healthy execution only"),
    ] {
        stages.push(bind(
            dir,
            &format!("stage-{name}.trc"),
            value!({"name":name,"artifact":null,"exclusion":reason}),
        )?);
    }
    files::record(
        dir,
        "handoff.trc",
        &value!({"format":"rivo.arm.handoff/1","plan":proposal,"package":package,
        "maps":maps,"stageRecords":stages,"evidence":[evidence],"targetProjection":reference("target.trc",&c.target),
        "spanMap":reference("map.trc",&c.map),"status":"unresolved",
        "missing":["run","objective","history","contract","review","model","tools","independent-check"]}),
    )
}
