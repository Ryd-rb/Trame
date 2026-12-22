# Installed verification subprocesses

`trame-process` 0.1.0 is a common host integration helper, independent of both
producer and checker implementations. It grants no verification or publication
authority. Its synthetic test executable is not a checker or model adapter.

```rust,ignore
pub struct Installed;
impl Installed {
    pub fn open(path: &std::path::Path, sha256: &str) -> Result<Self, Error>;
    pub fn digest(&self) -> &str;
    pub fn run(&self, args: &[&std::ffi::OsStr], input: &[u8], limits: Limits)
        -> Result<Output, Error>;
}
pub struct Limits {
    pub deadline: std::time::Duration,
    pub max_input: usize,
    pub max_stdout: usize,
    pub max_stderr: usize,
}
pub struct Output { pub code: i32, pub stdout: Vec<u8>, pub stderr: Vec<u8> }
```

The host supplies an absolute installed executable path, a lowercase SHA-256 from
protected trust configuration, reviewed arguments and finite byte/time limits.
No executable is found through PATH, a shell, a package manifest or a candidate.
All path ancestors must be free of symbolic links and Windows reparse points.
The final path must be a regular file, executable on Unix and `.exe` on Windows.
Windows paths must use a local drive prefix, with no alternate data stream.
Identity is checked at installation, immediately before spawn and after the
invocation. A failed postcheck discards the result. A digest establishes byte
identity, never trustworthiness or an authorization decision.

Requests are written concurrently with reads of both output channels. The
request handle closes after writing, including for empty input. Both response
channels must reach EOF and the process must exit within the wall deadline.
Oversized output triggers an error after reading at most one byte past its cap;
retained response buffers never exceed their configured caps. The helper uses
three scoped threads and bounded buffers, not an unbounded channel of chunks.
Input is borrowed for the synchronous invocation. On success stdout and stderr
are exact byte copies, including NULs and invalid UTF-8. Nonzero numeric exit
codes are returned for the caller to interpret. Errors return no partial response.
No framing, JSON decoding, newline repair or verdict interpretation occurs here.
The caller must validate the exact response format, preserve the successful raw
bytes, and independently establish any checker identity/role/authority.

`Command::env_clear` removes inherited environment credentials, loader variables
and PATH. Working directory is the protected executable's parent. Standard I/O
is replaced with private pipes. Arguments remain the host's responsibility:
reviewed options must not let an input select libraries, plugins, scripts,
credentials or arbitrary filesystem access. Executables requiring ambient PATH,
HOME, TEMP or provider credentials need a separate reviewed host adapter.

## Mandatory host prerequisites and limits

This helper is deliberately for **trusted direct children**, not hostile workers.
The host must enforce a protected, immutable executable installation, its full
dependency closure and ancestors throughout each call. Checking a pathname
before and after execution cannot exclude a transient substitution and reversal.
The test installation is deliberately writable only to exercise rejection paths;
the tests do not establish that production installation protection exists.

The trusted executable must not create descendants retaining inherited pipe
handles, duplicate them outside the invocation or evade direct-child termination.
On errors the helper kills and waits for its own direct child, then joins all I/O
workers. This bounds hanging, unread-input and overproducing **direct** children.
A descendant holding a pipe can prevent those joins. Process-tree containment
requires a separate host supervisor (for example a correctly configured Windows
job object); this implementation does not supply or claim it. It must not be used
as an adapter for hostile candidate executables or arbitrary model processes.

Deadline timing uses a monotonic clock and 2 ms maximum supervision poll interval.
The deadline includes pipe EOF, child status and executable hashing. Success is
rejected if postcheck finishes after the deadline. The call must still finish
mandatory kill/wait, joins and postcheck before returning an error. OS scheduling,
filesystem hashing/spawn, unavailable storage and failed process termination do
not have a portable hard real-time bound; failures are reported, not converted
to success. The host must provide responsive local storage and working process
termination primitives. This is not a child CPU/memory, filesystem, network,
credential-token or capability sandbox. No role isolation, private evaluation
storage or actual model isolation is established by this helper.

## Validation

Run from the repository root, offline with the committed lockfile:

```powershell
cargo fmt --manifest-path implementation/process/Cargo.toml -- --check
cargo test --manifest-path implementation/process/Cargo.toml --locked --offline --target-dir .trame-build/process
cargo test --manifest-path implementation/process/Cargo.toml --release --locked --offline --target-dir .trame-build/process
cargo clippy --manifest-path implementation/process/Cargo.toml --all-targets --locked --offline --target-dir .trame-build/process -- -D warnings
```

Seven integration tests exercise exact binary I/O and EOF, numeric exit status,
environment and cwd, invalid digests and paths, substitution before and after
launch, missing executables, input/output caps and explicit abort of a hanging
child whose request writer is blocked. An additional Unix-only test checks file
and ancestor symlink rejection. Windows MSVC is tested; Unix execution remains
unrun. No automated image test or real provider was used. This is component
evidence, not a live trial, independent review or release approval.
