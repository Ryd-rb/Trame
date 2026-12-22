//! Lossless local command decoding. A requested target is never replaced by a
//! different runner. The caller must implement or explicitly decline each variant.
use super::{
    Error, Result, require,
    result::{Command, parse_k},
};
use std::{
    ffi::{OsStr, OsString},
    path::PathBuf,
};
use trame_wire::valid_id;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Selection {
    Um16,
    Um16Target(String),
    Systems(String),
    WebUm16,
    Web,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Invocation {
    Build {
        objective: PathBuf,
        source: Option<PathBuf>,
        selection: Selection,
        out: PathBuf,
    },
    Analyze {
        run: String,
        scope: PathBuf,
        out: PathBuf,
    },
    Replay {
        package: PathBuf,
    },
    Run {
        package: PathBuf,
        k: u16,
    },
    Explain {
        run: String,
    },
}
fn text(token: &OsStr) -> Result<&str> {
    token
        .to_str()
        .ok_or(Error::Invalid("expected a Unicode option or identifier"))
}
fn path(token: &OsStr) -> Result<PathBuf> {
    require(
        !token.is_empty()
            && !token.as_encoded_bytes().starts_with(b"-")
            && !token.as_encoded_bytes().contains(&0),
        "expected a path, prefix option-like names with a directory",
    )?;
    Ok(PathBuf::from(token))
}
fn identifier(token: &OsStr) -> Result<String> {
    let id = text(token)?;
    require(valid_id(id), "invalid run identity")?;
    Ok(id.into())
}
fn selection(profile: Option<&str>, target: Option<&str>) -> Result<Selection> {
    if let Some(t) = target {
        require(valid_id(t), "invalid target name")?;
    }
    match (profile, target) {
        (Some("UM16"), None) => Ok(Selection::Um16),
        (Some("UM16") | None, Some("web-um16")) => Ok(Selection::WebUm16),
        (Some("UM-S") | None, Some("web")) => Ok(Selection::Web),
        (_, Some("web" | "web-um16")) => Err(Error::Invalid("incompatible target and profile")),
        (Some("UM16"), Some(t)) => Ok(Selection::Um16Target(t.into())),
        (Some("UM-S"), Some(t)) => Ok(Selection::Systems(t.into())),
        (Some("UM-S") | None, _) => Err(Error::Invalid("missing explicit profile or target")),
        _ => Err(Error::Unresolved("requested profile is unsupported")),
    }
}
fn assign<T>(field: &mut Option<T>, value: T) -> Result<()> {
    require(field.is_none(), "repeated option")?;
    *field = Some(value);
    Ok(())
}
impl Invocation {
    pub fn command(&self) -> Command {
        match self {
            Self::Build { .. } => Command::Build,
            Self::Analyze { .. } => Command::Analyze,
            Self::Run { .. } => Command::Run,
            Self::Replay { .. } => Command::Replay,
            Self::Explain { .. } => Command::Explain,
        }
    }
    /// Receives arguments after the program name, with no shell re-parsing.
    pub fn parse<I, T>(args: I) -> Result<Self>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        let args: Vec<_> = args.into_iter().take(11).map(Into::into).collect();
        require((2..=10).contains(&args.len()), "wrong argument count")?;
        let command = text(&args[0])?;
        let subject = &args[1];
        match (command, &args[2..]) {
            ("explain", []) => Ok(Self::Explain {
                run: identifier(subject)?,
            }),
            ("replay", []) => Ok(Self::Replay {
                package: path(subject)?,
            }),
            ("run", [k]) => Ok(Self::Run {
                package: path(subject)?,
                k: parse_k(text(k)?)?,
            }),
            ("build" | "analyze", flags) if flags.len().is_multiple_of(2) => {
                let (mut profile, mut target, mut source, mut scope, mut out) =
                    (None, None, None, None, None);
                for pair in flags.as_chunks::<2>().0 {
                    let value = &pair[1];
                    match (command, text(&pair[0])?) {
                        ("build", "--profile") => assign(&mut profile, text(value)?)?,
                        ("build", "--target") => assign(&mut target, text(value)?)?,
                        ("build", "--source") => assign(&mut source, path(value)?)?,
                        ("analyze", "--scope") => assign(&mut scope, path(value)?)?,
                        (_, "--out") => assign(&mut out, path(value)?)?,
                        _ => return Err(Error::Invalid("unexpected command option")),
                    }
                }
                let out = out.ok_or(Error::Invalid("missing output path"))?;
                if command == "build" {
                    Ok(Self::Build {
                        objective: path(subject)?,
                        source,
                        selection: selection(profile, target)?,
                        out,
                    })
                } else {
                    Ok(Self::Analyze {
                        run: identifier(subject)?,
                        scope: scope.ok_or(Error::Invalid("missing analysis scope"))?,
                        out,
                    })
                }
            }
            _ => Err(Error::Invalid("invalid command or arguments")),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn parse(s: &str) -> Result<Invocation> {
        Invocation::parse(s.split_whitespace())
    }
    #[test]
    fn exact_target_and_input_roles_survive_order_and_spaces() {
        for (request, want) in [
            ("--profile UM16", Selection::Um16),
            (
                "--target rv64i --profile UM16",
                Selection::Um16Target("rv64i".into()),
            ),
            (
                "--profile UM-S --target rv64i",
                Selection::Systems("rv64i".into()),
            ),
            ("--target web-um16", Selection::WebUm16),
            ("--target web", Selection::Web),
        ] {
            let cmd = parse(&format!(
                "build input --out private {request} --source fixed.trame"
            ))
            .unwrap();
            assert_eq!(cmd.command(), Command::Build);
            assert_eq!(
                cmd,
                Invocation::Build {
                    objective: "input".into(),
                    out: "private".into(),
                    source: Some("fixed.trame".into()),
                    selection: want
                }
            );
        }
        let cmd = Invocation::parse([
            "build",
            "my objective",
            "--profile",
            "UM16",
            "--out",
            "out dir",
        ])
        .unwrap();
        assert!(
            matches!(cmd,Invocation::Build{source:None,objective,out,..} if objective==std::path::Path::new("my objective") && out==std::path::Path::new("out dir"))
        );
        assert!(matches!(
            parse("analyze r1 --scope scope --out report").unwrap(),
            Invocation::Analyze { .. }
        ));
        assert_eq!(
            parse("explain attempt-2").unwrap().command(),
            Command::Explain
        );
        assert_eq!(parse("replay saved").unwrap().command(), Command::Replay);
        assert!(matches!(
            parse("run saved 65535").unwrap(),
            Invocation::Run { k: 65535, .. }
        ));
    }
    #[test]
    fn no_partial_numbers_missing_roles_mixed_profiles_or_last_option_wins() {
        for bad in [
            "run pkg 01",
            "run pkg 65536",
            "run pkg 1 extra",
            "replay pkg x",
            "explain ../x",
            "build a --out d",
            "build a --target rv64i --out d",
            "build a --profile UM-S --out d",
            "build a --target web --profile UM16 --out d",
            "build a --profile UM-S --target web-um16 --out d",
            "build a --profile UM16 --out d --out d",
            "build a --source --out --profile UM16 --out d",
            "build a --profile UM16 --out d --profile UM16 --target b --source c",
            "analyze r --scope a --source x --out d",
            "analyze r --out d",
            "build a --profile UM16 --disable-check true --out d",
            "build a --profile UM16 --out d --source",
            "run pkg -1",
            "run pkg 2.0",
            "build a --profile UM16 --target - --out d",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert!(Invocation::parse(["run", "file", " 1"]).is_err());
        assert!(Invocation::parse(["run", "file", "1 "]).is_err());
        assert!(Invocation::parse(["run", "", "1"]).is_err());
        assert!(Invocation::parse(["replay", "dir\0"]).is_err());
    }
}
