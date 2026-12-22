use crate::{Host, Request, Result, absolute, build, reject, replay};
use std::ffi::OsString;
use std::path::Path;

fn usage() -> crate::Error {
    reject(
        "driver.usage",
        "build SOURCE --target PROFILE --out NEW [--plan PLAN | --job JOB], check PRODUCT [--expect HASH], replay PRODUCT --out NEW [--expect HASH], fragments --out NEW, bootstrap S --job JOB --out NEW",
    )
}
pub fn command(args: Vec<OsString>) -> Result<(&'static str, String)> {
    match args.as_slice() {
        [v, f, out] if v == "fragments" && f == "--out" => {
            let path = absolute(Path::new(out))?;
            return Ok((
                "driver.fragments",
                crate::fragments(&Host::installed()?, &path)?,
            ));
        }
        [v, src, j, job, o, out] if v == "bootstrap" && j == "--job" && o == "--out" => {
            let (src, job, out) = (
                absolute(Path::new(src))?,
                absolute(Path::new(job))?,
                absolute(Path::new(out))?,
            );
            return Ok((
                "driver.chain",
                crate::bootstrap(&Host::installed()?, &src, &job, &out)?,
            ));
        }
        _ => {}
    }
    let [verb, subject, flags @ ..] = args.as_slice() else {
        return Err(usage());
    };
    let verb = verb.to_str().ok_or_else(usage)?;
    if !matches!(verb, "build" | "check" | "replay") || !flags.len().is_multiple_of(2) {
        return Err(usage());
    }
    let source = absolute(Path::new(subject))?;
    let (mut profile, mut out, mut job, mut plan, mut expected) = (None, None, None, None, None);
    for [key, v] in flags.as_chunks::<2>().0 {
        if v.is_empty() {
            return Err(usage());
        }
        match (verb, key.to_str().ok_or_else(usage)?) {
            ("build", "--target") if profile.is_none() => {
                profile = Some(v.to_str().ok_or_else(usage)?)
            }
            ("build" | "replay", "--out") if out.is_none() => out = Some(absolute(Path::new(v))?),
            ("build", "--plan") if plan.is_none() && job.is_none() => {
                plan = Some(absolute(Path::new(v))?)
            }
            ("build", "--job") if job.is_none() && plan.is_none() => {
                job = Some(absolute(Path::new(v))?)
            }
            ("check" | "replay", "--expect") if expected.is_none() => {
                expected = Some(v.to_str().ok_or_else(usage)?)
            }
            _ => return Err(usage()),
        }
    }
    match verb {
        "build" => {
            let profile = profile.ok_or_else(usage)?;
            if profile != crate::systems::PROFILE {
                crate::m2::emitter(profile)?;
            }
            let out = out.ok_or_else(usage)?;
            let req = Request {
                source: &source,
                profile,
                job: job.as_deref(),
                plan: plan.as_deref(),
            };
            let host = Host::installed()?;
            Ok(("driver.built", build(&host, &req, &out)?))
        }
        "check" => Ok((
            "driver.checked",
            replay(&Host::installed()?, &source, None, expected)?,
        )),
        "replay" => {
            let out = out.ok_or_else(usage)?;
            Ok((
                "driver.replayed",
                replay(&Host::installed()?, &source, Some(&out), expected)?,
            ))
        }
        _ => Err(usage()),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unknown_targets_and_repeated_flags_fail_before_opening_a_service() {
        for (request, code) in [
            ("build A --target imaginary --out O", "driver.profile"),
            ("build A --target rv64i/1 --out O --out Q", "driver.usage"),
            (
                "build A --target rv64i/1 --out O --job J --plan P",
                "driver.usage",
            ),
            ("check A --out B", "driver.usage"),
            ("check ../outside", "driver.path"),
            ("replay A --expect B", "driver.usage"),
        ] {
            let err =
                super::command(request.split_whitespace().map(Into::into).collect()).unwrap_err();
            assert_eq!(err.code, code)
        }
    }
}
