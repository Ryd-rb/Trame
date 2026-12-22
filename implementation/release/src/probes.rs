//! A reproducible negative control must fail in the independent process for
//! the mutated bytes. Never edit or submit the original evidence in its place.
use crate::{Error, Objects, Result, add, require, schema::Probe};
use std::{ffi::OsStr, time::Duration};
use trame_process::{Installed, Limits};
use trame_synthesis::Candidate;
use trame_wire::compact::value;
use trame_wire::{Artifact, ParsedRecord, parse_attachment};

pub(crate) fn run(
    tool: &Installed,
    c: &ParsedRecord,
    a: &Candidate,
    map: &mut Objects,
) -> Result<Vec<Probe>> {
    let mut probes = vec![];
    // Alter the profile-reserved byte, then one real opcode. These failures
    // are applicable even to a valid one-instruction constant function.
    for (i, (id, offset, mask)) in [("reserved", 5, 1u8), ("opcode", 8, 128u8)]
        .into_iter()
        .enumerate()
    {
        let mut bytes = a.binary().to_vec();
        *bytes
            .get_mut(offset)
            .ok_or(Error::Invalid("candidate truncated"))? ^= mask;
        let mut frame = b"TRADV1\0\0".to_vec();
        for b in [c.raw_bytes(), a.source(), &bytes] {
            frame.extend((b.len() as u32).to_le_bytes());
            frame.extend(b);
        }
        let max = trame_jobs::MAX_RECORD;
        let out = tool.run(
            &[OsStr::new("--stdin")],
            &frame,
            Limits {
                deadline: Duration::from_secs(90),
                max_input: 3 * max + 20,
                max_stdout: max,
                max_stderr: 65536,
            },
        )?;
        if out.code == 5 {
            return Err(Error::Unresolved(
                "independent negative control inconclusive",
            ));
        }
        require(
            out.code == 4 && out.stderr.is_empty(),
            "mutated executable accepted or no failure evidence",
        )?;
        let v = parse_attachment(&out.stdout)?;
        let expected = [
            c.artifact("contract")?,
            Artifact::from_bytes("source", a.source())?,
            Artifact::from_bytes("binary", &bytes)?,
        ];
        let f: trame_challenge_port::Finding =
            trame_package::closed(&trame_wire::compact::to_vec(&v["diagnostics"][0])?)?;
        require(
            f.status == "reject"
                && !f.code.is_empty()
                && !f.detail.is_empty()
                && v == value!({"format":"trame.adversary-result/1","status":"reject","inputs":expected,"value":null,"diagnostics":[f]}),
            "negative control witness or subject",
        )?;
        probes.push(Probe {
            id: id.into(),
            offset: offset as u32,
            mask,
            altered: add(map, &format!("job.mutation.{}", i + 1), &bytes)?,
            rejected: add(map, &format!("job.rejection.{}", i + 1), &out.stdout)?,
        });
    }
    Ok(probes)
}
