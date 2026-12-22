//! Compare declared application state, results, typed faults, UM-S clocks
//! and the shader program. No display, device output or draw lists involved.
use super::*;
use std::{
    io::Read,
    process::{Child, Command, Stdio},
};
use trame_native::Fault;
type Entry<T> = fn(&mut Memory, &mut u64) -> Result<T, Fault>;

// The private build wrapper requests a comparison with the adjacent
// uninstrumented executable. Direct cargo tests have no such candidate.
struct Candidate(Option<Child>);
impl Candidate {
    fn open(request: &str) -> Self {
        if std::env::var_os("TRAME_VERIFY_CANDIDATE").is_none() {
            return Self(None);
        }
        let exe = std::env::current_exe().unwrap();
        let profile = exe.parent().unwrap().parent().unwrap();
        let path = profile.join(format!("trame-player{}", std::env::consts::EXE_SUFFIX));
        let binary = std::fs::read(&path).unwrap();
        let child = Command::new(path)
            .arg(request)
            .env_remove("TRAME_VERIFY_CANDIDATE")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut candidate = Self(Some(child));
        let pipe = candidate.0.as_mut().unwrap().stdout.as_mut().unwrap();
        check_payload(pipe, &binary).unwrap();
        println!(
            "Candidate executable contains and reports the verified {}-byte SPIR-V module",
            CODE.len()
        );
        candidate
    }
    fn compare(&mut self, phase: &str, state: &Memory, result: i32, left: u64) {
        if let Some(child) = self.0.as_mut() {
            let pipe = child.stdout.as_mut().unwrap();
            compare_stream(pipe, phase, state, result, left).unwrap();
        }
    }
    fn sample(&mut self, result: i32, left: u64) {
        if let Some(child) = self.0.as_mut() {
            compare_sample(child.stdout.as_mut().unwrap(), "trial step", result, left).unwrap();
        }
    }
    fn finish(mut self, message: &str) {
        if let Some(mut child) = self.0.take() {
            let mut pipe = child.stdout.take().unwrap();
            assert_eq!(
                pipe.read(&mut [0]).unwrap(),
                0,
                "unexpected extra observations"
            );
            assert!(child.wait().unwrap().success());
            println!("{message}");
        }
    }
}
fn check_payload(pipe: &mut impl Read, binary: &[u8]) -> std::io::Result<()> {
    let mut size = [0; 4];
    pipe.read_exact(&mut size)?;
    if u32::from_le_bytes(size) as usize != CODE.len() {
        return Err(std::io::Error::other("candidate shader size"));
    }
    let mut actual = vec![0; CODE.len()];
    pipe.read_exact(&mut actual)?;
    if actual != CODE || !binary.windows(CODE.len()).any(|s| s == CODE) {
        return Err(std::io::Error::other(
            "candidate shader differs or is absent",
        ));
    }
    Ok(())
}
impl Drop for Candidate {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            drop(child.stdout.take());
            let _ = child.wait();
        }
    }
}
fn compare_stream(
    pipe: &mut impl Read,
    phase: &str,
    state: &Memory,
    result: i32,
    left: u64,
) -> std::io::Result<()> {
    compare_sample(pipe, phase, result, left)?;
    compare_arrays(pipe, phase, state)
}
fn compare_sample(
    pipe: &mut impl Read,
    phase: &str,
    result: i32,
    left: u64,
) -> std::io::Result<()> {
    let mut value = [0; 4];
    let mut clock = [0; 8];
    pipe.read_exact(&mut value)?;
    pipe.read_exact(&mut clock)?;
    if i32::from_le_bytes(value) != result || u64::from_le_bytes(clock) != left {
        return Err(std::io::Error::other(format!(
            "{phase}: executable result or clock differs"
        )));
    }
    Ok(())
}
fn compare_arrays(pipe: &mut impl Read, phase: &str, state: &Memory) -> std::io::Result<()> {
    let mut scratch = [0; 16384];
    for &slot in STATE {
        for (i, piece) in state[slot].as_flattened().chunks(scratch.len()).enumerate() {
            let part = &mut scratch[..piece.len()];
            pipe.read_exact(part)?;
            if part != piece {
                return Err(std::io::Error::other(format!(
                    "{phase}: executable differs at gameplay array {slot}, block {i}"
                )));
            }
        }
    }
    Ok(())
}
#[test]
fn shader_payload_is_bound_to_program_bytes() {
    let mut payload = (CODE.len() as u32).to_le_bytes().to_vec();
    payload.extend_from_slice(CODE);
    check_payload(&mut payload.as_slice(), CODE).unwrap();
    for bad in [0, 4, payload.len() - 1] {
        let mut modified = payload.clone();
        modified[bad] ^= 1;
        assert!(check_payload(&mut modified.as_slice(), CODE).is_err());
    }
    assert!(check_payload(&mut payload.as_slice(), &CODE[1..]).is_err());
    payload.pop();
    assert!(check_payload(&mut payload.as_slice(), CODE).is_err());
}

#[test]
fn incomplete_or_different_observations_cannot_pass() {
    let state: Memory = LENGTHS.iter().map(|_| vec![[1; 4]]).collect();
    let mut raw = vec![0; 12];
    raw.resize(12 + 4 * STATE.len(), 1);
    compare_stream(&mut raw.as_slice(), "test", &state, 0, 0).unwrap();
    for i in [0, 4, raw.len() - 1] {
        let mut bad = raw.clone();
        bad[i] ^= 1;
        assert!(compare_stream(&mut bad.as_slice(), "test", &state, 0, 0).is_err());
    }
    raw.pop();
    assert!(compare_stream(&mut raw.as_slice(), "test", &state, 0, 0).is_err());
}

#[test]
fn original_source_against_installed_code() {
    use trame_finite::source::{Action as Response, Source};
    let files = std::collections::BTreeMap::from(include!(concat!(env!("OUT_DIR"), "/units.rs")));
    let app = files["main"].strip_prefix(b"!a1 ").unwrap();
    let manifest = trame_compact::parse(&[b"!1 ", app].concat()).unwrap();
    let shader = manifest.as_object().unwrap()["graphics"].as_str().unwrap();
    let (words, trailing) = CODE.as_chunks::<4>();
    assert!(trailing.is_empty());
    let words = words
        .iter()
        .copied()
        .map(u32::from_le_bytes)
        .collect::<Vec<_>>();
    println!(
        "Embedded shader correspondence {:?}",
        trame_gpu::audit::translation(&files[shader], &words).unwrap()
    );
    let program = Source::read(&files).unwrap();
    let live = program.live_sites();
    assert_eq!(program.state(), STATE);
    let mut log = program.observations();
    let prior = include_str!(concat!(env!("OUT_DIR"), "/source-sites.txt"));
    assert_eq!(prior.lines().count(), program.sites().len());
    for (i, row) in prior.lines().enumerate() {
        let (bits, site) = row.split_once(' ').unwrap();
        assert_eq!(program.sites()[i], site);
        log.outcomes[i] = bits.parse().unwrap();
    }
    let check = |a: &Memory, b: &Memory, phase: &str| {
        for &slot in program.state() {
            if a[slot] != b[slot] {
                let i = a[slot].iter().zip(&b[slot]).position(|(x, y)| x != y);
                panic!("{phase}: source mismatch at array {slot}, word {i:?}");
            }
        }
    };
    let mut a = allocate(6221105, 0);
    let mut b = a.clone();
    let mut child = Candidate::open("--witness");
    let mut left = START_FUEL;
    start(&mut a, &mut left).unwrap();
    child.compare("init", &a, 0, left);
    assert_eq!(
        program
            .execute("init", &mut b, START_FUEL, &mut log)
            .unwrap(),
        Response::Done(0)
    );
    check(&a, &b, "init");
    let (mut c, mut d) = (a.clone(), b.clone());
    left = TEST_FUEL;
    let code = super::check(&mut c, &mut left).unwrap();
    child.compare("check", &c, code, left);
    assert_eq!(code, 0);
    assert_eq!(
        program
            .execute("check", &mut d, TEST_FUEL, &mut log)
            .unwrap(),
        Response::Done(code)
    );
    check(&c, &d, "check");
    for i in 0..6 {
        if i < 4 {
            for m in [&mut a, &mut b] {
                put(&mut m[EVENTS], 14, &[i, i % 3]);
                put(&mut m[EVENTS], 2, &[8334]);
            }
            left = FRAME_FUEL;
            let value = bench(&mut a, &mut left).unwrap();
            child.compare("bench", &a, value, left);
            assert_eq!(
                program
                    .execute("bench", &mut b, FRAME_FUEL, &mut log)
                    .unwrap(),
                Response::Done(value)
            );
            check(&a, &b, "bench");
        } else {
            for m in [&mut a, &mut b] {
                if i == 4 {
                    put(&mut m[EVENTS], 0, &[0, 0]);
                } else {
                    put(&mut m[EVENTS], 0, &[1920, 1080, 8334, 6221105, 16]);
                    put(&mut m[EVENTS], 12, &[1, 0, 3, 0, 9, 0, 0, 0, 0, 0]);
                }
            }
        }
        left = FRAME_FUEL;
        let result = frame(&mut a, &mut left).unwrap();
        child.compare(
            "loop",
            &a,
            match result {
                Action::Present => 1,
                Action::Idle => 2,
                Action::Quit => 3,
            },
            left,
        );
        let expected = match result {
            Action::Idle => Response::Idle,
            Action::Quit => Response::Quit,
            Action::Present => Response::Present,
        };
        assert_eq!(
            program
                .execute("loop", &mut b, FRAME_FUEL, &mut log)
                .unwrap(),
            expected
        );
        check(&a, &b, "loop");
    }
    child.finish("Candidate executable matched all twelve gameplay observations");
    let observed: u32 = log.outcomes.iter().map(|m| m.count_ones()).sum();
    println!(
        "CPU source replay {} work units, {observed}/{} syntactic decision outcomes observed including finite predicates",
        log.steps,
        2 * log.outcomes.len()
    );
    let seen: u32 = live.iter().map(|&i| log.outcomes[i].count_ones()).sum();
    println!(
        "CPU source startup and frame functions including callees {seen}/{} decision outcomes observed across all replays",
        live.len() * 2
    );
    let mut missing = Vec::new();
    for (i, (site, mask)) in program.sites().iter().zip(log.outcomes).enumerate() {
        if mask != 3 {
            if live.contains(&i) {
                missing.push(site);
            }
            println!("Unwitnessed source outcome at {site}, observed mask {mask}")
        }
    }
    assert!(
        missing.is_empty(),
        "source decision regression in startup or frame code: {missing:?}"
    );
}

fn compare<T: std::fmt::Debug + Eq>(
    fast: Entry<T>,
    standard: Entry<T>,
    a: &mut Memory,
    b: &mut Memory,
    fuel: u64,
) -> Result<T, Fault> {
    measured(fast, standard, a, b, fuel).0
}
fn measured<T: std::fmt::Debug + Eq>(
    fast: Entry<T>,
    standard: Entry<T>,
    a: &mut Memory,
    b: &mut Memory,
    fuel: u64,
) -> (Result<T, Fault>, u64) {
    let (mut f, mut g) = (fuel, fuel);
    let result = fast(a, &mut f);
    let other = standard(b, &mut g);
    assert_eq!(result, other, "outcome at fuel={fuel}");
    assert_eq!(f, g, "clock at fuel={fuel}");
    for &slot in STATE {
        if a[slot] != b[slot] {
            let i = a[slot].iter().zip(&b[slot]).position(|(x, y)| x != y);
            panic!("state mismatch at array {slot}, word {i:?}, fuel {fuel}");
        }
    }
    (result, f)
}
#[test]
fn project_runs_against_installed_code() {
    // Decode the original obligations again, without using the project
    // linker. A dropped row or altered constant must not pass silently.
    let files = std::collections::BTreeMap::from(include!(concat!(env!("OUT_DIR"), "/units.rs")));
    if let Some(raw) = files.get("README") {
        let body = raw.strip_prefix(b"!b1 ").unwrap();
        let recipe = trame_compact::parse(&[b"!1 ", body].concat()).unwrap();
        let rows = recipe["verify"].as_array().unwrap();
        assert!(!rows.is_empty());
        assert_eq!(rows.len(), TRIALS.len());
        let signed = |v: &trame_compact::Value| -> i128 {
            match v.as_u64() {
                Some(n) => i128::from(n),
                None => {
                    let op = v.as_array().unwrap();
                    assert_eq!(op.len(), 2);
                    assert_eq!(op[0].as_str(), Some("neg"));
                    -i128::from(op[1].as_u64().unwrap())
                }
            }
        };
        for (row, &(seed, mode, count, sum)) in rows.iter().zip(TRIALS) {
            let actual = row
                .as_array()
                .unwrap()
                .iter()
                .map(signed)
                .collect::<Vec<_>>();
            assert_eq!(
                actual,
                [
                    i128::from(seed),
                    i128::from(mode),
                    i128::from(count),
                    i128::from(sum)
                ]
            );
        }
    } else {
        assert!(TRIALS.is_empty());
        assert!(
            !std::path::Path::new(
                &std::env::var_os("TRAME_APP").unwrap_or_else(|| "sample".into())
            )
            .join("README.trame")
            .exists()
        );
    }
    let mut child = Candidate::open("--witness-runs");
    let mut steps = 0;
    let mut snapshots = 0;
    for &(seed, mode, count, expected) in TRIALS {
        let mut a = allocate(seed, mode);
        let mut b = a.clone();
        let (result, left) = measured(start, reference_start, &mut a, &mut b, START_FUEL);
        result.unwrap();
        child.compare("trial init", &a, 0, left);
        snapshots += 1;
        let mut sum = 0i64;
        for step in 1..=count {
            for m in [&mut a, &mut b] {
                put(&mut m[EVENTS], 14, &[step as i32 - 1]);
            }
            let (result, left) = measured(bench, reference_bench, &mut a, &mut b, FRAME_FUEL);
            let value = result.unwrap();
            sum += i64::from(value);
            if step % 120 == 0 || step == count {
                child.compare("trial step", &a, value, left);
                snapshots += 1;
            } else {
                child.sample(value, left);
            }
            steps += 1;
        }
        assert_eq!(sum, expected, "seed={seed}, case={mode}, steps={count}");
        for dt in [0, 1000, 8333, 16667, 50000] {
            for m in [&mut a, &mut b] {
                put(&mut m[EVENTS], 2, &[dt]);
            }
            let (result, left) = measured(frame, reference_frame, &mut a, &mut b, FRAME_FUEL);
            let code = match result.unwrap() {
                Action::Present => 1,
                Action::Idle => 2,
                Action::Quit => 3,
            };
            child.compare("trial frame", &a, code, left);
            snapshots += 1;
        }
        println!("Project seed={seed} case={mode} steps={count} sum={sum}");
    }
    child.finish(&format!("Candidate executable checked project workloads={} steps={steps} gameplay checkpoints={snapshots}",TRIALS.len()));
}
#[test]
fn initial_loans_stops_and_resume_workloads() {
    for limit in [0, 1, 2, 4, 8, 31, 255, 8192, 100_000] {
        let mut a = allocate(-1, 0);
        let mut b = a.clone();
        let _ = compare(start, reference_start, &mut a, &mut b, limit);
    }
    for (seed, mode) in [(6221105, 0), (-115, 1)] {
        let mut a = allocate(seed, mode);
        let mut b = a.clone();
        compare(start, reference_start, &mut a, &mut b, START_FUEL).unwrap();
        for budget in [0, 1, 12, 255, 10000, 1000000] {
            let _ = compare(
                bench,
                reference_bench,
                &mut a.clone(),
                &mut b.clone(),
                budget,
            );
        }
        for i in 0..192 {
            for m in [&mut a, &mut b] {
                put(&mut m[EVENTS], 14, &[i]);
            }
            compare(bench, reference_bench, &mut a, &mut b, FRAME_FUEL).unwrap();
        }
        for dt in [0, 1000, 8333, 16667, 50000] {
            for m in [&mut a, &mut b] {
                put(&mut m[EVENTS], 2, &[dt]);
            }
            compare(frame, reference_frame, &mut a, &mut b, FRAME_FUEL).unwrap();
        }
    }
}
#[test]
fn exact_state_after_application_checks() {
    let mut a = allocate(6221105, 0);
    let mut b = a.clone();
    compare(start, reference_start, &mut a, &mut b, START_FUEL).unwrap();
    let result = compare(check, reference_check, &mut a, &mut b, TEST_FUEL);
    assert_eq!(result, Ok(0));
}
