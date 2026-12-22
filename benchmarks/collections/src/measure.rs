//! Same-process, alternating, paired resident comparisons. Nothing here is
//! release authority, CPU-time accounting or a hardware performance claim.
use std::{hint::black_box, time::Instant};
use trame_wire::compact::{Value, value};

pub const PAIRS: usize = 20;
const WARMUPS: usize = 3;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    Trame,
    Rust,
}
pub struct Case {
    pub structure: &'static str,
    pub rust: &'static str,
    pub workload: &'static str,
    pub sizes: [usize; 2],
    pub ops: fn(usize) -> usize,
    pub run: fn(&Input, Side, usize, bool) -> Outcome,
}
pub struct Input {
    pub n: usize,
    pub keys: Vec<u64>,
    pub values: Vec<u64>,
    pub indices: Vec<usize>,
}
impl Input {
    pub fn new(n: usize) -> Self {
        assert!(n > 0);
        let mut state = 0x9e3779b97f4a7c15u64 ^ n as u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut indices: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let j = next() as usize % (i + 1);
            indices.swap(i, j)
        }
        let keys = indices
            .iter()
            .map(|&x| (x as u64).wrapping_mul(0xd1342543de82ef95))
            .collect();
        let values = (0..n).map(|_| next()).collect();
        Self {
            n,
            keys,
            values,
            indices,
        }
    }
}
pub struct Sink {
    digest: u64,
    trace: Option<Vec<u64>>,
}
impl Sink {
    #[inline]
    pub fn take(&mut self, v: u64) {
        if let Some(t) = &mut self.trace {
            t.push(v)
        }
        self.digest = self.digest.rotate_left(11).wrapping_add(v) ^ 0xa0761d6478bd642f;
    }
}
pub struct Outcome {
    elapsed: u64,
    digest: u64,
    trace: Option<Vec<u64>>,
    pub ticks: u64,
}

/// Allocate storage before entering. Timed code includes all per-operation
/// checks, success handling, result consumption, and any internal allocations.
pub fn batch(rounds: usize, verify: bool, mut body: impl FnMut(&mut Sink)) -> Outcome {
    let mut sink = Sink {
        digest: 0,
        trace: verify.then(Vec::new),
    };
    let start = Instant::now();
    for _ in 0..rounds {
        body(&mut sink);
        black_box(sink.digest);
    }
    let elapsed = start.elapsed().as_nanos().try_into().unwrap();
    Outcome {
        elapsed,
        digest: sink.digest,
        trace: sink.trace,
        ticks: 0,
    }
}
fn pair(c: &Case, input: &Input, rounds: usize, even: bool, verify: bool) -> (Outcome, Outcome) {
    let run = |side| (c.run)(black_box(input), side, rounds, verify);
    let (a, b) = if even {
        (run(Side::Trame), run(Side::Rust))
    } else {
        let r = run(Side::Rust);
        (run(Side::Trame), r)
    };
    assert_eq!(a.trace, b.trace, "{} trace, n={}", c.structure, input.n);
    assert_eq!(a.digest, b.digest, "{} results, n={}", c.structure, input.n);
    assert!(a.ticks > 0 && b.ticks == 0);
    (a, b)
}
pub fn validate(c: &Case, n: usize) {
    control(c, n);
}
pub fn control(c: &Case, n: usize) -> (Vec<u64>, u64) {
    let input = Input::new(n);
    let (a, _) = pair(c, &input, 2, true, true);
    let output = a.trace.unwrap();
    assert!(!output.is_empty());
    (output, a.ticks)
}

pub fn measure(c: &Case, n: usize) -> Value {
    validate(c, n);
    let input = Input::new(n);
    // Select a single repeat count for both sides. Aim for 1ms for the
    // faster side under a 40ms slower-side calibration target.
    let mut rounds = 1;
    loop {
        let (a, b) = pair(c, &input, rounds, true, false);
        if a.elapsed.min(b.elapsed) >= 1_000_000
            || a.elapsed.max(b.elapsed) >= 40_000_000
            || rounds >= 16384
        {
            break;
        }
        rounds *= 2;
    }
    let mut digest = 0;
    let mut ticks = 0;
    for i in 0..WARMUPS {
        let (a, _) = pair(c, &input, rounds, i % 2 == 0, false);
        digest = a.digest;
        ticks = a.ticks;
    }
    let mut samples = vec![];
    for i in 0..PAIRS {
        let (a, b) = pair(c, &input, rounds, i % 2 == 0, false);
        assert_eq!((a.digest, a.ticks), (digest, ticks));
        assert!(a.elapsed > 0 && b.elapsed > 0);
        samples.push([a.elapsed, b.elapsed]);
    }
    value!({"structure":c.structure,"rust":c.rust,"workload":c.workload,"size":n,
        "rounds":rounds,"operations":(c.ops)(n)*rounds,"warmups":WARMUPS,
        "digest":digest,"trameTicks":ticks,"nanoseconds":samples})
}

fn field_number(row: &Value, key: &str) -> u64 {
    row[key].as_u64().unwrap()
}

/// Replay returned data and guest step counts. Previously observed wall
/// times cannot be reproduced or authenticated by an output comparison.
pub fn verify_record(cases: &[Case], report: &Value, executable: &str) {
    verify_schedule(cases, report, executable, env!("BENCH_RUSTC"))
}

/// The comparison caller supplies the original compiler identity from the
/// retained build evidence. Never take it from the record under test.
pub fn verify_schedule(cases: &[Case], report: &Value, executable: &str, compiler: &str) {
    assert_eq!(report["executableSha256"].as_str(), Some(executable));
    assert_eq!(report["rustc"].as_str(), Some(compiler));
    let rows = report["rows"].as_array().unwrap();
    let mut keys = std::collections::BTreeSet::new();
    let mut index = 0;
    for c in cases {
        for n in c.sizes {
            let row = &rows[index];
            index += 1;
            assert!(keys.insert((c.structure, c.rust, n)));
            let rounds = usize::try_from(field_number(row, "rounds")).unwrap();
            assert!(rounds.is_power_of_two() && rounds <= 16384);
            let samples = row["nanoseconds"].as_array().unwrap();
            assert_eq!(samples.len(), PAIRS);
            for sample in samples {
                let pair = sample.as_array().unwrap();
                assert_eq!(pair.len(), 2);
                assert!(pair.iter().all(|v| v.as_u64().is_some_and(|x| x > 0)));
            }
            validate(c, n);
            let (answer, _) = pair(c, &Input::new(n), rounds, true, false);
            let expected = value!({"structure":c.structure,"rust":c.rust,"workload":c.workload,"size":n,
                "rounds":rounds,"operations":(c.ops)(n)*rounds,"warmups":WARMUPS,
                "digest":answer.digest,"trameTicks":answer.ticks,"nanoseconds":samples});
            assert_eq!(row, &expected);
        }
    }
    assert_eq!(index, rows.len());
    let expected = value!({"format":"trame.collection-timing/1","backend":"checked-native-bootstrap",
        "executableSha256":executable,"target":env!("BENCH_TARGET"),"rustc":compiler,
        "optimization":env!("BENCH_OPT"),"pairs":PAIRS,"clock":"std.time.Instant",
        "order":"alternate-starting-trame","columns":["trameNs","rustNs"],"rows":rows});
    assert!(report == &expected, "unrecognized timing envelope");
}

/// Exercise traced and plain result consumption on a separate training set.
/// Each run starts with the same fresh state, including churn workloads.
pub fn train(case: &Case, n: usize) {
    let input = Input::new(n);
    let (a, _) = pair(case, &input, 2, true, true);
    for trame_first in [false, true] {
        let (b, _) = pair(case, &input, 2, trame_first, false);
        assert_eq!((b.digest, b.ticks), (a.digest, a.ticks));
    }
}
