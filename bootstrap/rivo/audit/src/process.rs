//! Only harness-selected native executables run. Guest code stays data.
//! The caller still owes an isolated host, a trusted runner and an approved model.
use super::*;
use std::{
    fs,
    io::Read,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use store::Tree;

#[cfg(windows)]
static EVENTS: std::sync::OnceLock<[std::os::windows::io::OwnedHandle; 2]> =
    std::sync::OnceLock::new();

#[cfg(windows)]
#[allow(unsafe_code)]
fn check_events() -> Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::{
        Foundation::WAIT_TIMEOUT,
        System::{
            IO::GetQueuedCompletionStatus, SystemServices::JOB_OBJECT_MSG_ACTIVE_PROCESS_LIMIT,
        },
    };
    let [port, job] = EVENTS.get().ok_or_else(|| open("job.unavailable"))?;
    use windows_sys::Win32::System::JobObjects::*;
    let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
    // SAFETY: the live job is held for this entire call. The exact matching
    // structure and its size are supplied for this fixed-size query.
    if unsafe {
        QueryInformationJobObject(
            job.as_raw_handle(),
            JobObjectBasicAccountingInformation,
            std::ptr::from_mut(&mut info).cast(),
            size_of_val(&info) as u32,
            std::ptr::null_mut(),
        )
    } == 0
    {
        return Err(open("job.accounting"));
    }
    require(info.TotalTerminatedProcesses == 0, "job.child")?;
    let (mut message, mut key, mut data) = (0, 0, std::ptr::null_mut());
    // SAFETY: this private port remains alive. The opaque message payload
    // is a process identifier and is never dereferenced.
    while unsafe {
        GetQueuedCompletionStatus(port.as_raw_handle(), &mut message, &mut key, &mut data, 0)
    } != 0
    {
        require(message != JOB_OBJECT_MSG_ACTIVE_PROCESS_LIMIT, "job.child")?;
    }
    if std::io::Error::last_os_error().raw_os_error() != Some(WAIT_TIMEOUT as i32) {
        return Err(open("job.events"));
    }
    Ok(())
}

// Keep this CLI and at most one peer in an inner Windows job. A peer
// cannot start an ordinary helper (including a stage-zero compiler).
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn restrict_children() -> Result<()> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::{JobObjects::*, Threading::GetCurrentProcess};
    use windows_sys::Win32::{
        Foundation::INVALID_HANDLE_VALUE, System::IO::CreateIoCompletionPort,
    };
    let limits = JOBOBJECT_BASIC_LIMIT_INFORMATION {
        LimitFlags: JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
        ActiveProcessLimit: 2,
        ..Default::default()
    };
    // SAFETY: private unnamed job, correct structure/length, current process
    // pseudo-handle. The kernel retains the job until its final process exits.
    unsafe {
        let port = CreateIoCompletionPort(INVALID_HANDLE_VALUE, std::ptr::null_mut(), 0, 1);
        if port.is_null() {
            return Err(open("job.port"));
        }
        let port = OwnedHandle::from_raw_handle(port);
        let assoc = JOBOBJECT_ASSOCIATE_COMPLETION_PORT {
            CompletionKey: std::ptr::dangling_mut(),
            CompletionPort: port.as_raw_handle(),
        };
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return Err(open("job.unavailable"));
        }
        let ok = SetInformationJobObject(
            job,
            JobObjectBasicLimitInformation,
            std::ptr::from_ref(&limits).cast(),
            size_of_val(&limits) as u32,
        ) != 0
            && SetInformationJobObject(
                job,
                JobObjectAssociateCompletionPortInformation,
                std::ptr::from_ref(&assoc).cast(),
                size_of_val(&assoc) as u32,
            ) != 0
            && AssignProcessToJobObject(job, GetCurrentProcess()) != 0;
        let error = std::io::Error::last_os_error();
        let job = OwnedHandle::from_raw_handle(job);
        if !ok {
            return Err(open("job.unavailable").at(error));
        }
        EVENTS.set([port, job]).map_err(|_| open("job.reuse"))?;
    }
    Ok(())
}
pub fn configured(key: &'static str) -> Result<String> {
    std::env::var(key).map_err(|_| open("trust.missing").at(key))
}
pub struct Tool {
    bytes: Vec<u8>,
    pub hash: String,
}
impl Tool {
    pub fn load(v: &V, exclude: &Path) -> Result<Self> {
        let [path, h] = tuple(v)?;
        let path = Path::new(path.string()?);
        require(path.is_absolute(), "tool.absolute")?;
        let file = store::root(path)?;
        require(!file.starts_with(exclude), "tool.inside")?;
        let bytes = store::read(&file, 64 * 1024 * 1024)?;
        pin(h, &bytes, "tool.pin")?;
        require(
            bytes.starts_with(if cfg!(windows) { b"MZ" } else { b"\x7fELF" }),
            "tool.native",
        )?;
        Ok(Self {
            bytes,
            hash: h.string()?.into(),
        })
    }
}

fn install(p: &Path, bytes: &[u8], exe: bool) -> Result<()> {
    let mut f = fs::File::create_new(p)?;
    f.write_all(bytes)?;
    let mut perm = f.metadata()?.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        perm.set_mode(if exe { 0o500 } else { 0o400 });
    }
    #[cfg(not(unix))]
    {
        let _ = exe;
        perm.set_readonly(true);
    }
    f.set_permissions(perm)?;
    Ok(())
}
const MAX_RESPONSE: usize = 65536;
fn wait(cmd: &mut Command, ms: u64) -> Result<(i32, Vec<u8>)> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    linux::single_process(cmd);
    if !cfg!(any(
        windows,
        all(target_os = "linux", target_arch = "x86_64")
    )) {
        return Err(open("isolation.unsupported"));
    }
    let mut child = cmd
        .env_clear()
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let deadline = Instant::now() + Duration::from_millis(ms);
    let pipe = child.stdout.take().expect("piped");
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    let reader = thread::Builder::new().spawn(move || {
        let mut buf = vec![];
        let res = pipe
            .take(MAX_RESPONSE as u64 + 1)
            .read_to_end(&mut buf)
            .map(|_| buf);
        let _ = tx.send(res);
    });
    let result = (|| {
        reader?;
        let buf = rx
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|_| open("tool.timeout"))??;
        require(buf.len() <= MAX_RESPONSE, "tool.output")?;
        loop {
            if let Some(status) = child.try_wait()? {
                #[cfg(windows)]
                check_events()?;
                #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
                {
                    use std::os::unix::process::ExitStatusExt;
                    require(status.signal() != Some(libc::SIGSYS), "job.child")?;
                }
                return Ok((status.code().ok_or_else(|| open("tool.signal"))?, buf));
            }
            if Instant::now() >= deadline {
                return Err(open("tool.timeout"));
            }
            thread::sleep(Duration::from_millis(2));
        }
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[allow(unsafe_code)]
mod linux {
    use libc::{sock_filter as Filter, sock_fprog};
    use std::{os::unix::process::CommandExt, process::Command};
    // Narrow, inherited process-count restriction. This is not a filesystem
    // sandbox. The approved single-threaded peer must not replace itself.
    pub fn single_process(cmd: &mut Command) {
        let ins = |code, jt, jf, k| Filter { code, jt, jf, k };
        let kill = ins(6, 0, 0, libc::SECCOMP_RET_KILL_PROCESS);
        let blocked = |n| ins(0x15, 0, 1, n);
        let mut rules = [
            ins(0x20, 0, 0, 4), // seccomp_data.arch
            ins(0x15, 1, 0, 0xc000003e),
            kill,               // AUDIT_ARCH_X86_64
            ins(0x20, 0, 0, 0), // seccomp_data.nr
            ins(0x35, 0, 1, 0x40000000),
            kill, // reject x32
            blocked(libc::SYS_clone as u32),
            kill,
            blocked(libc::SYS_clone3 as u32),
            kill,
            blocked(libc::SYS_fork as u32),
            kill,
            blocked(libc::SYS_vfork as u32),
            kill,
            ins(6, 0, 0, libc::SECCOMP_RET_ALLOW),
        ];
        // SAFETY: only stack data and syscalls in the post-fork context.
        // The kernel copies the array synchronously before exec.
        unsafe {
            cmd.pre_exec(move || {
                let prog = sock_fprog {
                    len: rules.len() as u16,
                    filter: rules.as_mut_ptr(),
                };
                if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0
                    || libc::syscall(libc::SYS_seccomp, libc::SECCOMP_SET_MODE_FILTER, 0, &prog)
                        != 0
                {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
}

pub struct Reply {
    pub exit: i32,
    pub raw: Vec<u8>,
    pub product: Option<Vec<u8>>,
}
// Match the native current-directory spelling used by the declared peer ports.
// canonicalize on Windows adds a verbatim-disk prefix; changing that prefix
// alone preserves the exact absolute local path and all inspected components.
fn child_root(root: std::path::PathBuf) -> std::path::PathBuf {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let mut parts = root.components();
        if let Some(Component::Prefix(prefix)) = parts.next()
            && let Prefix::VerbatimDisk(drive) = prefix.kind()
        {
            let mut plain = std::path::PathBuf::from(format!("{}:", char::from(drive)));
            for part in parts {
                plain.push(part.as_os_str());
            }
            return plain;
        }
    }
    root
}
// Delete only exact, preflighted private staging contents. Failed calls retain
// the complete tree, including unknown peer output, for external review.
fn discard(root: &Path, inputs: &Tree, tool: &Tool, product: Option<&[u8]>) -> Result<()> {
    let dir = root.join("inputs");
    let mut expected = inputs.clone();
    if let Some(bytes) = product {
        require(
            expected
                .insert("actual.trc".into(), bytes.to_vec())
                .is_none(),
            "stage.output",
        )?;
    }
    require(store::snapshot(&dir)? == expected, "stage.changed")?;
    let exe = root.join(if cfg!(windows) { "peer.exe" } else { "peer" });
    require(
        store::read(&exe, 64 * 1024 * 1024)? == tool.bytes,
        "tool.substitution",
    )?;
    require(fs::read_dir(root)?.count() == 2, "stage.surplus")?;
    let mut files = vec![exe];
    let mut dirs = std::collections::BTreeSet::from([dir.clone()]);
    for key in expected.keys() {
        let p = dir.join(key);
        if !key.ends_with('/') {
            files.push(p.clone());
        }
        let mut d = if key.ends_with('/') {
            Some(p.as_path())
        } else {
            p.parent()
        };
        while let Some(path) = d {
            if path == dir {
                break;
            }
            require(path.starts_with(&dir), "stage.path")?;
            dirs.insert(path.to_owned());
            d = path.parent();
        }
    }
    for file in files {
        #[cfg(windows)]
        {
            let mut permissions = fs::metadata(&file)?.permissions();
            // This changes only the Windows readonly attribute of an owned,
            // preflighted file. Unix removal needs no permission changes.
            #[allow(
                clippy::permissions_set_readonly_false,
                reason = "Windows-only private staging attribute"
            )]
            permissions.set_readonly(false);
            fs::set_permissions(&file, permissions)?;
        }
        fs::remove_file(file)?;
    }
    let mut dirs = dirs.into_iter().collect::<Vec<_>>();
    dirs.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for dir in dirs {
        fs::remove_dir(dir)?;
    }
    fs::remove_dir(root)?;
    Ok(())
}

pub fn spawn(tool: &Tool, inputs: &Tree, args: &[&str], ms: u64, output: bool) -> Result<Reply> {
    // Disable TempDir's implicit recursive deletion before any peer can run.
    let root = tempfile::Builder::new().prefix("rivo-").tempdir()?.keep();
    let call = (|| {
        let root = child_root(root.canonicalize()?);
        let dir = root.join("inputs");
        fs::create_dir(&dir)?;
        let exe = root.join(if cfg!(windows) { "peer.exe" } else { "peer" });
        install(&exe, &tool.bytes, true)?;
        let mut cmd = Command::new(&exe);
        cmd.current_dir(&dir);
        for (name, bytes) in inputs {
            let path = dir.join(name);
            if name.ends_with('/') {
                fs::create_dir_all(path)?;
                continue;
            }
            fs::create_dir_all(path.parent().expect("staged file"))?;
            install(&path, bytes, false)?;
        }
        for arg in args {
            if matches!(*arg, "check" | "run" | "--rejected") {
                cmd.arg(arg);
            } else {
                cmd.arg(dir.join(arg));
            }
        }
        require(&store::snapshot(&dir)? == inputs, "stage.changed")?;
        require(
            store::read(&exe, 64 * 1024 * 1024)? == tool.bytes,
            "tool.substitution",
        )?;
        let (exit, raw) = wait(&mut cmd, ms)?;
        require(
            store::read(&exe, 64 * 1024 * 1024)? == tool.bytes,
            "tool.substitution",
        )?;
        let mut after = store::snapshot(&dir)?;
        let product = if output && exit == 0 {
            Some(store::take(&mut after, "actual.trc")?)
        } else {
            None
        };
        require(after == *inputs, "stage.changed")?;
        require(fs::read_dir(&root)?.count() == 2, "stage.surplus")?;
        discard(&root, inputs, tool, product.as_deref())?;
        Ok(Reply { exit, raw, product })
    })();
    if call.is_err() {
        eprintln!("retained private peer stage {}", root.display());
    }
    call
}

fn binding(tool: &Tool, inputs: &Tree, op: &str, i: usize, policy: &str) -> Result<String> {
    let mut nonce = [0u8; 32];
    getrandom::getrandom(&mut nonce).map_err(|_| open("nonce"))?;
    let mut hash = Sha256::new();
    hash.update(b"rivo.replay/1");
    hash.update(nonce);
    hash.update(policy);
    hash.update(tool.hash.as_bytes());
    hash.update(op);
    hash.update([i as u8]);
    for (name, bytes) in inputs {
        hash.update((name.len() as u64).to_le_bytes());
        hash.update(name);
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    Ok(format!("{:x}", hash.finalize()))
}
pub fn invoke(
    tool: &Tool,
    inputs: &Tree,
    op: &str,
    i: usize,
    ms: u64,
    policy: &str,
) -> Result<Vec<u8>> {
    let run = op == "run";
    let token = binding(tool, inputs, op, i, policy)?;
    let mut files = inputs.clone();
    let request = compact::encode(&object([
        ("binding", s(&token)),
        ("format", s("rivo.replay/1")),
        ("generation", V::Number(i.to_string())),
        ("operation", s(op)),
        ("policy", s(policy)),
    ]))?;
    files.insert("request.trc".into(), request);
    let args: &[&str] = if run {
        &["run", "compiler", "job.trc", "actual.trc"]
    } else {
        &["check", "frozen", "compiler", "job.trc", "result.trc"]
    };
    let reply = spawn(tool, &files, args, ms, run)?;
    let v = parse(&reply.raw)?;
    let r = v.fields(&["code", "detail", "status"])?;
    let code = r["code"].string()?;
    let detail = r["detail"].string()?;
    let status = r["status"].string()?;
    require(!code.is_empty(), "tool.code")?;
    match (reply.exit, status) {
        (0, "ok") => {
            require(
                code == if run {
                    "run.observed"
                } else {
                    "translation.checked"
                },
                "tool.scope",
            )?;
            require(detail == token, "tool.stale")?;
            Ok(reply.product.unwrap_or_default())
        }
        (4, "reject") | (5, "unresolved") | (6, "io") => {
            let witness = detail
                .strip_prefix(&token)
                .and_then(|d| d.strip_prefix(' '))
                .filter(|d| !d.is_empty())
                .ok_or_else(|| bad("tool.stale"))?;
            Err(Fault(
                reply.exit as u8,
                "peer.verdict",
                format!("{op} {code} {witness}"),
            ))
        }
        _ => Err(bad("tool.status")),
    }
}
