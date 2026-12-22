//! Byte parser v2. Defaults < configuration < designated environment < command line.
//! Each layer is validated before overriding it. Within a layer the last occurrence wins.
use crate::{Artifact, Failure, Result, Revisions};
use serde::Serialize;
use sha2::{Digest, Sha256};

const PARSER: &[u8] = b"trame.argv-bytes/2;utf8-ascii;default<config<env<cli;last-wins;strict-u16;compact|csv;help-short-circuit;no-positionals;validate-all-layers";

pub fn parser_artifact() -> Artifact {
    Artifact {
        name: "argv-parser".into(),
        bytes: PARSER.len() as u32,
        sha256: format!("{:x}", Sha256::digest(PARSER)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Compact,
    Csv,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Profile {
    pub default_format: Option<Format>,
    pub default_input: Option<u16>,
    pub revisions: Revisions,
}

/// Explicit designated layer bytes, not a read of process environment or an implicit config file.
#[derive(Clone, Default, PartialEq, Eq, Serialize)]
pub struct Inputs {
    pub config: Vec<(Vec<u8>, Vec<u8>)>,
    pub environment: Vec<(Vec<u8>, Vec<u8>)>,
    pub argv: Vec<Vec<u8>>,
}

#[derive(PartialEq, Eq)]
pub struct RunArguments {
    format: Format,
    input: u16,
}
impl RunArguments {
    pub fn format(&self) -> Format {
        self.format
    }
    pub fn input(&self) -> u16 {
        self.input
    }
}

#[derive(PartialEq, Eq)]
pub enum Invocation {
    Help,
    Run(RunArguments),
}

pub struct Capture {
    original: Inputs,
    profile: Profile,
    normalized: Invocation,
    identity: [u8; 32],
    compact_bytes: Vec<u8>,
}

macro_rules! private_debug {
    ($($t:ty),+) => { $(impl std::fmt::Debug for $t {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(concat!(stringify!($t), "(<private>)")) }
    })+ };
}
private_debug!(Profile, Inputs, RunArguments, Invocation, Capture);

/// Both routes borrow the exact normalized value, preventing dispatch followed by a fresh read.
#[derive(Debug)]
pub enum Route<'a> {
    Specialized(&'a RunArguments),
    GeneralFallback(&'a RunArguments),
    Help,
}

impl Capture {
    /// Sensitive canonical evidence; never include in public diagnostics.
    pub fn private_bytes(&self) -> &[u8] {
        &self.compact_bytes
    }
    pub fn normalized(&self) -> &Invocation {
        &self.normalized
    }
    pub fn original(&self) -> &Inputs {
        &self.original
    }
    pub fn profile(&self) -> &Profile {
        &self.profile
    }
    pub fn route(&self, specialized_format: Format) -> Route<'_> {
        match &self.normalized {
            Invocation::Help => Route::Help,
            Invocation::Run(run) if run.format == specialized_format => Route::Specialized(run),
            Invocation::Run(run) => Route::GeneralFallback(run),
        }
    }
    pub fn check_current(&self, inputs: &Inputs, profile: &Profile) -> Result<()> {
        let fresh = capture(inputs, profile)?;
        if self.identity != fresh.identity {
            return Err(Failure::Stale);
        }
        Ok(())
    }
}

fn parse_format(raw: &[u8]) -> Result<Format> {
    match raw {
        b"compact" => Ok(Format::Compact),
        b"csv" => Ok(Format::Csv),
        _ => Err(Failure::Argument),
    }
}

fn parse_input(raw: &[u8]) -> Result<u16> {
    if raw.is_empty()
        || raw.len() > 5
        || (raw.len() > 1 && raw[0] == b'0')
        || !raw.iter().all(u8::is_ascii_digit)
    {
        return Err(Failure::Argument);
    }
    let text = std::str::from_utf8(raw).map_err(|_| Failure::Argument)?;
    text.parse().map_err(|_| Failure::Argument)
}

pub fn capture(inputs: &Inputs, profile: &Profile) -> Result<Capture> {
    profile.revisions.validate()?;
    if profile.revisions.parser != parser_artifact() {
        return Err(Failure::InvalidBinding);
    }
    let size = inputs.argv.iter().map(Vec::len).sum::<usize>()
        + inputs
            .config
            .iter()
            .chain(&inputs.environment)
            .map(|(k, v)| k.len() + v.len())
            .sum::<usize>();
    if size > 1_048_576 || inputs.argv.len() + inputs.config.len() + inputs.environment.len() > 4096
    {
        return Err(Failure::Limit);
    }
    let (mut format, mut input) = (profile.default_format, profile.default_input);
    for (layer, env) in [(&inputs.config, false), (&inputs.environment, true)] {
        for (k, v) in layer {
            match (env, k.as_slice()) {
                (false, b"format") | (true, b"TRAME_FORMAT") => format = Some(parse_format(v)?),
                (false, b"input") | (true, b"TRAME_INPUT") => input = Some(parse_input(v)?),
                _ => return Err(Failure::Argument),
            }
        }
    }
    let mut help = false;
    let mut iter = inputs.argv.iter();
    while let Some(arg) = iter.next() {
        match arg.as_slice() {
            b"--help" | b"-h" => {
                help = true;
                break;
            }
            b"--format" | b"-f" => {
                format = Some(parse_format(iter.next().ok_or(Failure::MissingArgument)?)?)
            }
            b"--input" | b"-k" => {
                input = Some(parse_input(iter.next().ok_or(Failure::MissingArgument)?)?)
            }
            raw if raw.starts_with(b"--format=") => format = Some(parse_format(&raw[9..])?),
            raw if raw.starts_with(b"--input=") => input = Some(parse_input(&raw[8..])?),
            _ => return Err(Failure::Argument),
        }
    }
    let normalized = if help {
        Invocation::Help
    } else {
        Invocation::Run(RunArguments {
            format: format.ok_or(Failure::MissingArgument)?,
            input: input.ok_or(Failure::MissingArgument)?,
        })
    };
    #[derive(Serialize)]
    struct Record<'a> {
        format: &'static str,
        inputs: &'a Inputs,
        profile: &'a Profile,
    }
    let compact_bytes = crate::compact_bytes(&Record {
        format: "trame.argv-capture/1",
        inputs,
        profile,
    })?;
    let identity = Sha256::digest(&compact_bytes).into();
    Ok(Capture {
        original: inputs.clone(),
        profile: profile.clone(),
        normalized,
        identity,
        compact_bytes,
    })
}
