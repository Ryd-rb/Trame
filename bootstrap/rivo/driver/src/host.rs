//! Host-supplied local development ports. The installation digest belongs
//! to the trusted caller. Neither a source unit nor a receipt can install a peer.
use super::{
    Error, Result, Status, absolute, digest, exact, invalid, pending, record, reject, rows, text,
};
use rivo_front::output;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use trame_wire::compact::{self, Value};

const ROLES: [&str; 8] = [
    "arm", "front", "opt", "rv", "scheck", "sys", "verify", "x64",
];
#[derive(Debug)]
pub struct Host {
    peers: BTreeMap<String, (PathBuf, String)>,
    policy: PathBuf,
    hash: String,
    immutable: bool,
}

fn mismatch() -> Error {
    reject("driver.identity", "installation or tool bytes changed")
}
fn missing() -> Error {
    pending("driver.host", "pinned development installation unavailable")
}
fn bad_peer() -> Error {
    pending("driver.peer", "incomplete or inconsistent peer reply")
}

fn capture(pipe: impl Read, limit: usize) -> io::Result<Vec<u8>> {
    let mut b = vec![];
    pipe.take(limit as u64 + 1).read_to_end(&mut b)?;
    Ok(b)
}
pub(crate) struct Reply {
    pub raw: Vec<u8>,
    pub diagnostics: Vec<u8>,
    pub value: Value,
}
fn response(rc: Option<i32>, raw: Vec<u8>, diagnostics: Vec<u8>, expected: &str) -> Result<Reply> {
    if raw.len() > compact::LIMIT || diagnostics.len() > 32 << 20 {
        return Err(bad_peer());
    }
    let v = record(&raw).map_err(|_| bad_peer())?;
    exact(&v, &["code", "detail", "status"]).map_err(|_| bad_peer())?;
    let field = |k: &str| v[k].as_str().ok_or_else(bad_peer);
    let code = field("code")?;
    let detail = field("detail")?;
    if code.is_empty() || code.len() > 128 || detail.len() > 16_384 {
        return Err(bad_peer());
    }
    if matches!(code, "ask_human" | "stop") {
        return Err(pending(
            if code == "ask_human" {
                "ask_human"
            } else {
                "stop"
            },
            detail,
        ));
    }
    let status = match (rc, field("status")?) {
        (Some(0), "ok") if code == expected => {
            return Ok(Reply {
                raw,
                diagnostics,
                value: v,
            });
        }
        (Some(4), "reject") => Status::Reject,
        (Some(5), "unresolved") => Status::Unresolved,
        (Some(6), "io") => Status::Io,
        _ => return Err(bad_peer()),
    };
    Err(Error {
        status,
        code: "driver.peer",
        detail: format!("{code} {detail}"),
    })
}
impl Host {
    /// For an installed executable only the build host can choose the pin.
    /// The runtime supplies the location of that same immutable policy.
    pub fn installed() -> Result<Self> {
        let hash = option_env!("RIVO_DRIVER_INSTALL_SHA256").ok_or_else(missing)?;
        let p = std::env::var_os("RIVO_DRIVER_INSTALL").ok_or_else(missing)?;
        Self::open(Path::new(&p), hash)
    }
    /// The calling handler must obtain expected from independent trusted
    /// configuration and keep every installed peer and parent quiescent.
    pub fn open(path: &Path, expected: &str) -> Result<Self> {
        if !path.is_absolute() {
            return Err(mismatch());
        }
        let b = output::read(path)?;
        if digest(&b) != expected {
            return Err(mismatch());
        }
        let v = record(&b)?;
        exact(&v, &["format", "inputs", "tools"])?;
        if v["format"] != "rivo.install/1" {
            return Err(invalid());
        }
        let immutable = match text(&v["inputs"])? {
            "private-readonly-v1" => true,
            "unsealed" => false,
            _ => return Err(invalid()),
        };
        let mut peers = BTreeMap::new();
        let mut paths = BTreeSet::new();
        let entries = rows(&v["tools"])?;
        if entries.len() != ROLES.len() {
            return Err(missing());
        }
        for (row, want) in entries.iter().zip(ROLES) {
            let [name, location, hash] = rows(row)? else {
                return Err(invalid());
            };
            let file = Path::new(text(location)?);
            let name = text(name)?;
            if name != want
                || !file.is_absolute()
                || absolute(file)? != file
                || !paths.insert(file.to_path_buf())
            {
                return Err(mismatch());
            }
            let pin = text(hash)?;
            if digest(&output::read(file)?) != pin {
                return Err(mismatch());
            }
            peers.insert(name.to_string(), (file.to_path_buf(), pin.to_string()));
        }
        Ok(Self {
            peers,
            policy: path.to_owned(),
            hash: expected.to_owned(),
            immutable,
        })
    }
    pub fn identity(&self) -> &str {
        &self.hash
    }
    fn checked(&self, role: &str) -> Result<&Path> {
        let (p, h) = self.peers.get(role).ok_or_else(missing)?;
        if *h != digest(&output::read(p)?) {
            return Err(mismatch());
        }
        Ok(p)
    }
    pub(crate) fn unchanged(&self) -> Result<()> {
        if digest(&output::read(&self.policy)?) != self.hash {
            return Err(mismatch());
        }
        for role in ROLES {
            self.checked(role)?;
        }
        Ok(())
    }
    pub(crate) fn check_parent(&self, path: &Path) -> Result<()> {
        let target = absolute(path)?;
        self.excludes(target.parent().ok_or_else(invalid)?)
    }

    pub(crate) fn excludes(&self, folder: &Path) -> Result<()> {
        let outside = output::directory(folder)?;
        for p in self.peers.values().map(|(p, _)| p).chain([&self.policy]) {
            let parent = output::directory(p.parent().ok_or_else(invalid)?)?;
            if outside.ancestors().any(|a| {
                a == parent
                    || cfg!(windows)
                        && a.as_os_str()
                            .to_string_lossy()
                            .eq_ignore_ascii_case(&parent.as_os_str().to_string_lossy())
            }) {
                return Err(reject("driver.install", "output inside installation"));
            }
        }
        Ok(())
    }

    pub(crate) fn call(
        &self,
        role: &str,
        verb: &str,
        args: &[&Path],
        expect: &str,
        search: Option<&str>,
    ) -> Result<Reply> {
        let exe = self.checked(role)?;
        let mut c = Command::new(exe);
        c.env_clear()
            .arg(verb)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(target) = search {
            if role != "opt" {
                return Err(bad_peer());
            }
            c.env("RIVO_OPT_BUDGET", "8")
                .env("RIVO_OPT_EMITTER", self.checked(target)?)
                .env("RIVO_OPT_VERIFY", self.checked("verify")?);
        }
        if role == "scheck" && self.immutable {
            // The trusted launcher must also protect the parent directories.
            // A read-only file flag by itself is insufficient.
            for path in args {
                if path.is_dir() {
                    for f in super::files::names(path)? {
                        let p = path.join(f);
                        if !p.symlink_metadata()?.permissions().readonly() {
                            return Err(pending("driver.inputs", "mutable checker input"));
                        }
                    }
                } else if !path.symlink_metadata()?.permissions().readonly() {
                    return Err(pending("driver.inputs", "mutable checker input"));
                }
            }
            c.env("RIVO_SCHECK_INPUTS", "private-readonly-v1");
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x0800_0000);
        }
        let mut child = c.spawn()?;
        let stdout = child.stdout.take().ok_or_else(bad_peer)?;
        let stderr = child.stderr.take().ok_or_else(bad_peer)?;
        let started = Instant::now();
        let limit = Duration::from_secs(if search.is_some() { 600 } else { 120 });
        let (rc, raw, diagnostics) = std::thread::scope(|s| -> Result<_> {
            let out = s.spawn(move || capture(stdout, compact::LIMIT));
            let err = s.spawn(move || capture(stderr, 32 << 20));
            let status = loop {
                match child.try_wait() {
                    Ok(Some(status)) => break status,
                    Ok(None) if started.elapsed() < limit => {
                        std::thread::sleep(Duration::from_millis(10))
                    }
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(pending(
                            "driver.wait",
                            "peer deadline or status unavailable",
                        ));
                    }
                }
            };
            Ok((
                status.code(),
                out.join().map_err(|_| bad_peer())??,
                err.join().map_err(|_| bad_peer())??,
            ))
        })?;
        self.checked(role)?;
        if let Some(target) = search {
            self.checked(target)?;
            self.checked("verify")?;
        }
        response(rc, raw, diagnostics, expect)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replies_never_convert_unknown_or_human_stops_to_success() {
        let reply = |rc, code: &str, status: &str| {
            response(
                Some(rc),
                format!("!1 (code {code} detail trace status {status})").into_bytes(),
                vec![],
                "checked",
            )
        };
        assert!(reply(0, "checked", "ok").is_ok());
        assert!(reply(0, "confirmed", "ok").is_err());
        assert!(reply(0, "checked", "reject").is_err());
        assert!(reply(4, "checked", "ok").is_err());
        for code in ["stop", "ask_human"] {
            let e = reply(0, code, "ok").err().unwrap();
            assert_eq!(e.code, code);
            assert_eq!(e.status, Status::Unresolved);
        }
    }
}
