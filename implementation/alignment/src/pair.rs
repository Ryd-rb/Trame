use super::{Artifact, Issue, Result, closed};
use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::time::Duration;
use trame_process::{Installed, Limits};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub format: String,
    pub status: String,
    pub author: Option<String>,
    pub critic: Option<String>,
    pub checked: u32,
    pub code: String,
    pub detail: String,
    pub input: Option<u16>,
}

impl Comparison {
    pub fn check(checker: &Installed, author: &[u8], critic: &[u8]) -> Result<Self> {
        let mut frame = b"TRPAIR1\0".to_vec();
        for bytes in [author, critic] {
            if bytes.len() > trame_jobs::MAX_RECORD {
                return Err(Issue::open(
                    "alignment.size",
                    "The contract requires a larger approved checker input budget.",
                ));
            }
            frame.extend((bytes.len() as u32).to_le_bytes());
            frame.extend(bytes);
        }
        let output = checker
            .run(
                &[OsStr::new("--stdin")],
                &frame,
                Limits {
                    deadline: Duration::from_secs(60),
                    max_input: 2 * trame_jobs::MAX_RECORD + 16,
                    max_stdout: 65536,
                    max_stderr: 65536,
                },
            )
            .map_err(|e| Issue::open("alignment.checker", e.to_string()))?;
        let report: Self = closed(&output.stdout)?;
        if report.format != "trame.pair/1"
            || report.author.as_ref() != Some(&Artifact::from_bytes("translation", author)?.sha256)
            || report.critic.as_ref() != Some(&Artifact::from_bytes("independent", critic)?.sha256)
            || !trame_wire::valid_id(&report.code)
            || report.detail.trim().is_empty()
        {
            return Err(Issue::reject(
                "alignment.response",
                "Unbound comparison result.",
            ));
        }
        match (output.code, report.status.as_str(), report.checked) {
            (0, "agreement", 65536)
                if report.input.is_none() && report.code == "alignment.equal" =>
            {
                Ok(report)
            }
            (4, "reject", 0) => Err(Issue::reject(&report.code, report.detail).at(report.input)),
            (5, "unresolved", 0) => Err(Issue::open(&report.code, report.detail).at(report.input)),
            _ => Err(Issue::open(
                "alignment.checker",
                "Missing or inconsistent final status from the independent comparator.",
            )),
        }
    }
}
