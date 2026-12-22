//! Process boundary only. No target semantics, decoder or independent checker.
#[cfg(test)]
#[path = "vectors.rs"]
mod vectors;
use crate::{
    Fault, Result, evidence, io,
    unit::{Unit, hash, hex, record},
};
use serde::Deserialize;
use std::{
    collections::BTreeSet,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use trame_wire::compact::{LIMIT, value};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    code: String,
    detail: String,
    status: String,
}

fn decode(data: &[u8], exit: Option<i32>) -> Result<Reply> {
    let reply: Reply = record(data).map_err(|e| Fault::unknown("peer.record", e.detail))?;
    let expected = match reply.status.as_str() {
        "ok" => 0,
        "reject" => 4,
        "unresolved" => 5,
        "io" => 6,
        _ => return Err(Fault::unknown("peer.status", "unknown status")),
    };
    if exit != Some(expected)
        || reply.code.is_empty()
        || reply.code.len() > 128
        || reply.detail.len() > 16384
    {
        return Err(Fault::unknown(
            "peer.protocol",
            "status/exit mismatch or field limit",
        ));
    }
    Ok(reply)
}

pub struct Peers {
    pub emitter: PathBuf,
    pub verifier: PathBuf,
    pub timeout: Duration,
}

fn invoke(exe: &Path, verb: &str, u: &Path, e: &Path, limit: Duration) -> Result<()> {
    if limit.is_zero() {
        return Err(Fault::unknown("peer.timeout", verb));
    }
    let start = Instant::now();
    let mut child = Command::new(io::binary(exe)?)
        .arg(verb)
        .arg(u)
        .arg(e)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let mut data = Vec::new();
        let r = stdout
            .take(LIMIT as u64 + 1)
            .read_to_end(&mut data)
            .map(|_| data);
        let _ = tx.send(r);
    });
    let outcome = (|| {
        let data = rx
            .recv_timeout(limit.saturating_sub(start.elapsed()))
            .map_err(|_| Fault::unknown("peer.timeout", verb))??;
        if data.len() > LIMIT {
            return Err(Fault::unknown("peer.size", verb));
        }
        loop {
            if let Some(status) = child.try_wait()? {
                return decode(&data, status.code());
            }
            if start.elapsed() >= limit {
                return Err(Fault::unknown("peer.timeout", verb));
            }
            thread::sleep(Duration::from_millis(5));
        }
    })();
    if outcome.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let reply = outcome?;
    evidence(
        value!({"format":"rivo.peer/1","operation":verb,"status":reply.status,"detail":reply.detail,"code":reply.code}),
    )?;
    match reply.status.as_str() {
        "ok" => Ok(()),
        "reject" => Err(Fault::bad(
            "peer.reject",
            format!("{verb} {} {}", reply.code, reply.detail),
        )),
        "io" => Err(Fault::io("peer.io", reply.detail)),
        _ => Err(Fault::unknown(
            "peer.unresolved",
            format!("{verb} {} {}", reply.code, reply.detail),
        )),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    format: String,
    profile: String,
    rows: Vec<(usize, String, String)>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Map {
    base: String,
    format: String,
    plan: String,
    post: String,
    profile: String,
    source: String,
    spans: Vec<(usize, usize, usize)>,
    um16: String,
}
const OUTPUT: [&str; 3] = ["code.bin", "target.trc", "map.trc"];
fn blobs(path: &Path) -> Result<[Vec<u8>; 3]> {
    io::closed(path, &OUTPUT)?;
    let [a, b, c] = OUTPUT.map(|name| io::read(path, name));
    Ok([a?, b?, c?])
}

fn projection(unit: &Unit, post: &[u8], files: &[Vec<u8>; 3]) -> Result<usize> {
    let [bytes, stream, map] = files;
    let t: Target = record(stream)?;
    let m: Map = record(map)?;
    let plan = &unit.plan;
    if t.format != "rivo.target/1"
        || m.format != "rivo.map/1"
        || t.profile != plan.profile
        || m.profile != plan.profile
        || m.base != plan.base
        || m.source != hash(&unit.raw[0])
        || m.um16 != hash(&unit.raw[1])
        || m.post != hash(post)
        || m.plan != hash(&unit.raw[3])
    {
        return Err(Fault::bad("peer.binding", "map identity or profile"));
    }
    if bytes.is_empty() {
        return Err(Fault::bad("peer.empty", "empty region"));
    }
    plan.end(bytes.len())?;
    let mut boundaries = BTreeSet::from([0]);
    let mut end = 0;
    for (offset, op, s) in t.rows {
        let word = hex(&s)?;
        if offset != end
            || !op.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
            || !op
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'.')
            || (plan.alignment() == 4 && word.len() != 4)
            || word.len() > 15
            || bytes.get(end..end + word.len()) != Some(word.as_slice())
        {
            return Err(Fault::bad("peer.row", format!("offset {end}")));
        }
        end += word.len();
        boundaries.insert(end);
    }
    if end != bytes.len() {
        return Err(Fault::bad("peer.trailing", end.to_string()));
    }
    let n = trame_vm::Program::from_source(post)?.instructions().len();
    end = 0;
    for (pc, lo, hi) in m.spans {
        if (pc >= n && pc != 64) || lo != end || hi <= lo || !boundaries.contains(&hi) {
            return Err(Fault::bad("peer.span", lo.to_string()));
        }
        end = hi;
    }
    if end != bytes.len() {
        return Err(Fault::bad("peer.partition", end.to_string()));
    }
    for (off, s) in &plan.pins {
        let word = hex(s)?;
        let hi = off + word.len();
        if !boundaries.contains(off)
            || !boundaries.contains(&hi)
            || bytes.get(*off..hi) != Some(word.as_slice())
        {
            return Err(Fault::bad("pin.conflict", format!("pin {off}")));
        }
    }
    Ok(bytes.len())
}
impl Peers {
    pub fn assess(&self, unit: &Unit, post: &[u8], u: &Path, e: &Path) -> Result<usize> {
        let emitted = invoke(&self.emitter, "emit", u, e, self.timeout);
        unit.unchanged(u, post)?;
        emitted?;
        let sealed = blobs(e)?;
        let len = projection(unit, post, &sealed)?;
        evidence(
            value!({"format":"rivo.seal/1","code":hash(&sealed[0]),"target":hash(&sealed[1]),"map":hash(&sealed[2]),"post":hash(post),"bytes":len}),
        )?;
        let verified = invoke(&self.verifier, "check", u, e, self.timeout);
        unit.unchanged(u, post)?;
        if sealed != blobs(e)? {
            return Err(Fault::bad("peer.changed", "sealed files changed"));
        }
        verified?;
        Ok(len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replies_are_closed_and_consistent() {
        for data in [
            "!1 [ok ok ok]",
            "!1 (code ok status ok detail ok more 0)",
            "!1 (code a code b status ok detail ok)",
            "!1 (code ok detail ok status ok) !1 ()",
            "!1 (code ok detail 1 status ok)",
            "!1 (code ok detail ok status reject)",
        ] {
            assert!(decode(data.as_bytes(), Some(0)).is_err())
        }
        assert!(
            decode(
                b"!1 (code stop detail ask_human status unresolved)",
                Some(5)
            )
            .is_ok()
        );
    }

    #[test]
    fn named_records_cannot_be_positional() {
        assert!(record::<Target>(b"!1 [rivo.target/1 rv64i/1 []]").is_err());
        assert!(record::<Map>(b"!1 [x rivo.map/1 x x rv64i/1 x [] x]").is_err());
        assert!(
            record::<crate::unit::Plan>(b"!1 ['0000000000010000' rivo.m2/1 [] rv64i/1]").is_err()
        );
    }
}
