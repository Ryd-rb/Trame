//! Two different observations. The fragment fixed point covers only the
//! code-template evaluator. The closed-chain port additionally requires
//! one invocation to produce ALL bytes of the successor compiler.
use crate::{
    Host, Result, digest, encoded,
    files::{self, Stage, put, tree, unchanged, write},
    invalid, pending, record, reject, rows, systems, text, unsigned,
};
use rivo_front::output;
use rivo_sys::Frozen;
use std::{fs, path::Path};
use trame_wire::compact::{Value, value};

const EMITTER: &[u8] = include_bytes!("../../sys/emit.trame");
fn incomplete() -> crate::Error {
    pending(
        "bootstrap.output",
        "complete successor bytes not established",
    )
}
fn diagnostic(m: &[u8], n: &[u8]) -> crate::Error {
    let first = m
        .iter()
        .zip(n)
        .position(|(a, b)| a != b)
        .unwrap_or(m.len().min(n.len()));
    pending(
        "bootstrap.diverged",
        format!(
            "first byte {first}, expected {} bytes {}, observed {} bytes {}",
            m.len(),
            digest(m),
            n.len(),
            digest(n)
        ),
    )
}

/// Closed development compiler for the installed instruction templates.
/// The caller provides a new directory. No stored verdict can seed a stage.
pub fn fragments(host: &Host, out: &Path) -> Result<String> {
    host.unchanged()?;
    host.check_parent(out)?;
    let stage = Stage::new(out, &[])?;
    let dir = stage.dir();
    host.excludes(dir)?;
    let src = dir.join("emitter");
    fs::create_dir(&src)?;
    write(&src.join("emit.trame"), EMITTER)?;
    put(
        &src.join("manifest.trc"),
        value!({"format":"rivo.systems/1","main":"SysEmitter",
        "modules":[["SysEmitter","emit.trame",digest(EMITTER)]],
        "signatures":[["sys_fragment_contract",["u64","u64","u64"],["u64","u128","u64","u64","u64"]]]}),
    )?;
    let inputs = tree(&src)?;
    let frozen = Frozen::read(&src)?;
    let mut previous = frozen.compile(None)?;
    let seed = dir.join("gen0");
    host.call("sys", "compile", &[&src, &seed], "sys.compiled", None)?;
    previous = previous.verify(&seed)?;
    let first = previous.frame();
    let mut chain = vec![];
    for i in 0..=2 {
        let here = dir.join(format!("gen{i}"));
        let next = frozen.compile(Some(&previous))?;
        let actual = next.image().bytes();
        if previous.image().bytes() != actual {
            return Err(diagnostic(previous.image().bytes(), actual));
        }
        if previous.image().manifest()? != next.image().manifest()? || first != next.frame() {
            return Err(incomplete());
        }
        let current = output::read(&here.join("code.bin"))?;
        if current != previous.image().bytes() {
            return Err(incomplete());
        }
        let name = if i < 2 {
            format!("gen{}", i + 1)
        } else {
            "confirmation".into()
        };
        let output = dir.join(name);
        next.install(&output)?;
        chain.push(value!([
            i,
            digest(&current),
            digest(&next.image().manifest()?),
            digest(actual)
        ]));
        previous = next.verify(&output)?;
    }
    unchanged(&src, &inputs)?;
    let raw = encoded(
        value!({"format":"rivo.fragments/1","frame":digest(&first),"tools":host.identity(),"generations":chain,
        "scope":"instruction-templates","host":["binding","lowering","relocation","services","interpreter"]}),
    )?;
    write(&dir.join("evidence.trc"), &raw)?;
    files::exact(
        dir,
        &[
            "emitter",
            "gen0",
            "gen1",
            "gen2",
            "confirmation",
            "evidence.trc",
        ],
    )?;
    host.unchanged()?;
    let checked = tree(dir)?;
    stage.commit(&checked)?;
    Ok(digest(&raw))
}

fn decode_hex(s: &str) -> Result<Vec<u8>> {
    if !s.len().is_multiple_of(2)
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
    {
        return Err(invalid());
    }
    s.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| {
            u8::from_str_radix(std::str::from_utf8(p).map_err(|_| invalid())?, 16)
                .map_err(|_| invalid())
        })
        .collect()
}
fn buffers(v: &Value) -> Result<(&[Value], &[Value])> {
    let [a, b] = rows(&v["buffers"])? else {
        return Err(invalid());
    };
    let (a, b) = (rows(a)?, rows(b)?);
    if a.len() != 4 || b.len() != 4 {
        return Err(invalid());
    }
    Ok((a, b))
}
fn check_frame(input: &Value, frame: &[u8]) -> Result<()> {
    let (a, b) = buffers(input)?;
    if frame.len() > 2 << 20 || unsigned(&input["fuel"])? > 65_536 {
        return Err(pending(
            "bootstrap.limit",
            "frame or fuel exceeds the checker profile",
        ));
    }
    if input["format"] != "rivo.job/1"
        || unsigned(&a[0])? != frame.len() as u64
        || decode_hex(text(&a[1])?)? != frame
        || a[0] != a[2]
        || unsigned(&a[3])? != 0
        || b[1] != ""
        || b[0] != b[3]
        || unsigned(&b[0])? == 0
    {
        return Err(reject(
            "bootstrap.frame",
            "job does not supply the exact frozen frame and empty full output grant",
        ));
    }
    Ok(())
}
fn successor(input: &Value, response: &Value) -> Result<Vec<u8>> {
    let (s, d) = buffers(input)?;
    let (a, b) = buffers(response)?;
    if response["format"] != "rivo.result/1"
        || response["status"] != "ok"
        || a != s
        || b[0] != d[0]
        || b[2..] != d[2..]
    {
        return Err(incomplete());
    }
    let bytes = decode_hex(text(&b[1])?)?;
    if bytes.is_empty() || bytes.len() as u64 > unsigned(&d[0])? {
        return Err(incomplete());
    }
    Ok(bytes)
}

fn closed(host: &Host, dir: &Path, input: &Path, job: &[u8]) -> Result<String> {
    host.excludes(dir)?;
    host.unchanged()?;
    let frozen = dir.join("frozen");
    systems::freeze(input, &frozen)?;
    let fixed = tree(&frozen)?;
    let source = Frozen::read(&frozen)?;
    let mut program = source.compile(None)?;
    let source_hash = digest(program.manifest());
    let request = record(job)?;
    check_frame(&request, &program.frame())?;
    let dependencies = encoded(value!({"format":"rivo.deps/1","files":[]}))?;
    let mut chain = vec![];
    let mut previous: Option<Vec<u8>> = None;
    let mut previous_result: Option<Vec<u8>> = None;
    for i in 0..=2 {
        let here = dir.join(format!("gen{i}"));
        fs::create_dir(&here)?;
        let image = here.join("compiler");
        if let Some(code) = previous {
            fs::create_dir(&image)?;
            write(&image.join("code.bin"), &code)?;
            write(&image.join("manifest.trc"), &program.image().manifest()?)?;
        } else {
            host.call("sys", "compile", &[&frozen, &image], "sys.compiled", None)?;
        }
        // Verify, then execute from precisely the supplied successor bytes.
        program = program.verify(&image)?;
        let meta = output::read(&image.join("manifest.trc"))?;
        let image_state = tree(&image)?;
        let j = here.join("job.trc");
        let result = here.join("result.trc");
        write(&j, job)?;
        write(&here.join("dependencies.trc"), &dependencies)?;
        fs::create_dir(here.join("host"))?;
        systems::invocation(host, dir, &frozen, &image, &j, &result)?;
        let raw = output::read(&result)?;
        if program.image().run(job)?.result != raw || output::read(&j)? != job {
            return Err(incomplete());
        }
        let next = successor(&request, &record(&raw)?)?;
        // This profile has a deterministic instruction form at every site.
        // Another encoding would need its own independently supported model.
        if next != program.image().bytes() {
            return Err(diagnostic(program.image().bytes(), &next));
        }
        if let Some(ref earlier) = previous_result
            && earlier != &raw
        {
            return Err(incomplete());
        }
        previous_result = Some(raw.clone());
        previous = Some(next);
        unchanged(&image, &image_state)?;
        unchanged(&frozen, &fixed)?;
        files::exact(
            &here,
            &[
                "compiler",
                "host",
                "job.trc",
                "result.trc",
                "dependencies.trc",
            ],
        )?;
        chain.push(value!([
            digest(&meta),
            digest(job),
            digest(&raw),
            digest(&dependencies)
        ]));
    }
    let raw = encoded(value!({"format":"rivo.chain/1","source":source_hash,"generations":chain}))?;
    write(&dir.join("manifest.trc"), &raw)?;
    files::exact(dir, &["frozen", "gen0", "gen1", "gen2", "manifest.trc"])?;
    host.unchanged()?;
    Ok(digest(&raw))
}

pub fn bootstrap(host: &Host, input: &Path, job: &Path, out: &Path) -> Result<String> {
    let data = output::read(job)?;
    let roots = if input.symlink_metadata()?.is_dir() {
        vec![input]
    } else {
        vec![]
    };
    host.check_parent(out)?;
    let stage = Stage::new(out, &roots)?;
    let id = closed(host, stage.dir(), input, &data).map_err(|mut e| {
        e.detail = format!("{} [stage {}]", e.detail, stage.dir().display());
        e
    })?;
    let items = tree(stage.dir())?;
    stage.commit(&items)?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_frame_not_the_buffer_capacity_is_compiler_input() {
        let j = value!({"format":"rivo.job/1","buffers":[[2,"0102",2,0],[4,"",0,4]],"fuel":10});
        check_frame(&j, &[1, 2]).unwrap();
        assert!(check_frame(&j, &[1, 3]).is_err());
        let mut r = value!({"format":"rivo.result/1","status":"ok","buffers":[[2,"0102",2,0],[4,"ab00",0,4]]});
        assert_eq!(successor(&j, &r).unwrap(), [171, 0]);
        r["buffers"][1][1] = value!("");
        assert!(successor(&j, &r).is_err());
        r["buffers"][1][1] = value!("aa");
        r["status"] = value!("fuel");
        assert!(successor(&j, &r).is_err());
    }
}
