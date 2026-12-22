//! Exact, single UM16 translation or refusal via the pinned provisional
//! audit(source, Product) process. The chain driver is never a verifier.
use super::*;
use process::{Tool, configured};
use store::{LIMIT, Tree};
fn artifact(v: &V, bytes: &[u8]) -> Result<()> {
    let fields = v.fields(&["bytes", "sha256"])?;
    require(num(&fields["bytes"])? == bytes.len() as u64, "um16.size")?;
    pin(&fields["sha256"], bytes, "um16.digest")
}
pub fn check(source: &Path, product: &Path) -> Result<(&'static str, String)> {
    let source = store::root(source)?;
    let tool = Tool::load(
        &V::Array(vec![
            s(configured("RIVO_UM16_CHECKER")?),
            s(configured("RIVO_UM16_CHECKER_SHA256")?),
        ]),
        &source,
    )?;
    let rejected = product == Path::new("--rejected");
    let mut inputs = Tree::new();
    inputs.insert("program.trame".into(), store::read(&source, LIMIT)?);
    if !rejected {
        inputs.insert(
            "image.um16".into(),
            store::read(&store::root(product)?, LIMIT)?,
        );
    }
    let args = [
        "program.trame",
        if rejected { "--rejected" } else { "image.um16" },
    ];
    #[cfg(windows)]
    process::restrict_children()?;
    let reply = process::spawn(&tool, &inputs, &args, 30000, false)?;
    let v = parse(&reply.raw)?;
    let r = record(
        &v,
        &[
            "format",
            "model",
            "scope",
            "status",
            "source",
            "image",
            "rejected",
            "code",
            "detail",
            "witness",
            "input",
            "inputs",
            "traceSha256",
        ],
        "trame-bootstrap-audit/1",
    )?;
    require(
        r["model"].string()? == "UM16/1+compact/1"
            && r["scope"].string()? == "exact-um16-identity-translation-only",
        "um16.scope",
    )?;
    let detail = format!(
        "checker={} {}",
        tool.hash,
        std::str::from_utf8(&reply.raw)
            .expect("parsed UTF-8")
            .trim_end()
    );
    let unavailable = matches!(reply.exit, 5 | 6) && r["status"].string()? == "unresolved";
    if unavailable && r["source"] == V::Null {
        return Err(Fault(
            reply.exit as u8,
            "um16.unbound",
            format!("no source identity, reply sha256={}", sha(&reply.raw)),
        ));
    }
    artifact(&r["source"], &inputs["program.trame"])?;
    require(r["rejected"] == V::Bool(rejected), "um16.product")?;
    if rejected {
        require(r["image"] == V::Null, "um16.image")?
    } else {
        artifact(&r["image"], &inputs["image.um16"])?
    }
    let code = r["code"].string()?;
    r["detail"].string()?;
    if unavailable {
        return Err(Fault(reply.exit as u8, "um16.unresolved", detail));
    }
    if reply.exit == 4 && r["status"].string()? == "fail" {
        return Err(bad("um16.incorrect").at(detail));
    }
    require(
        reply.exit == 0
            && r["status"].string()? == "pass"
            && r["witness"] == V::Null
            && r["input"] == V::Null,
        "um16.verdict",
    )?;
    if rejected {
        require(
            num(&r["inputs"])? == 0
                && r["traceSha256"] == V::Null
                && matches!(
                    code,
                    "program.lines"
                        | "program.header"
                        | "program.line"
                        | "program.number"
                        | "program.instruction"
                        | "program.opcode"
                        | "program.arity"
                        | "code.count"
                        | "code.register"
                        | "code.successor"
                        | "code.shift"
                        | "code.reserved"
                        | "code.opcode"
                        | "transport.utf8"
                        | "record.range"
                ),
            "um16.refusal",
        )?;
        Ok(("um16.refusal", detail))
    } else {
        require(
            code == "audit.translation"
                && num(&r["inputs"])? == 65536
                && hex(r["traceSha256"].string()?)?.len() == 32,
            "um16.trace",
        )?;
        Ok(("um16.translation", detail))
    }
}
