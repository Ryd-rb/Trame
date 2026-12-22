//! Independent, register-only RV64I model. No host instruction execution.
use std::collections::BTreeMap;

pub mod rv;
pub mod source;

pub type Result<T> = std::result::Result<T, Diagnostic>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub input: Option<u16>,
    pub offset: Option<usize>,
    pub detail: String,
}
pub(crate) fn fail<T>(code: &'static str, offset: usize, detail: impl Into<String>) -> Result<T> {
    Err(Diagnostic {
        code,
        input: None,
        offset: Some(offset),
        detail: detail.into(),
    })
}

/// Local immutable semantics revision, distinct from approval or a physical CPU.
pub const MODEL: &str = "trame.rv64i.register-model/1;isa=20260120;rv32i=2.1;rv64i=2.1;le;ialign=32;no-memory;no-traps;identity-loader";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    pub offset: usize,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub profile: String,
    pub model: String,
    /// M2 requires exactly one code asset and no extra loader assets.
    pub asset: String,
    pub asset_count: usize,
    pub base: u64,
    pub alignment: u64,
    pub entry: usize,
    pub end: usize,
    pub image: Vec<u8>,
    /// Actual effective identity-loader result, independently supplied by integration.
    pub loaded: Vec<u8>,
    pub clobbers: Vec<u8>,
    pub pins: Vec<Pin>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Edge {
    Next,
    Taken,
    Fallthrough,
    Jump,
    End,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeStep {
    pub offset: usize,
    pub edge: Edge,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub lo: u16,
    pub hi: u16,
    pub source: Vec<(usize, u8)>,
    pub symbolic: Vec<NativeStep>,
    pub binary: Vec<NativeStep>,
    pub outputs: [u8; 3],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subject {
    pub source: Vec<u8>,
    pub symbolic: Vec<rv::Instruction>,
    pub package: Package,
    pub rows: Vec<Row>,
    pub max_ticks: u8,
}

#[derive(Clone, Debug)]
pub struct Report {
    binding: Subject,
    pub image_sha256: String,
    pub inputs: u32,
    /// Smallest input witnessing each instruction and decision label.
    pub source_witnesses: BTreeMap<(usize, u8), u16>,
    pub symbolic_witnesses: BTreeMap<(usize, Edge), u16>,
    pub binary_witnesses: BTreeMap<(usize, Edge), u16>,
}
impl Report {
    pub fn revalidate(&self, current: &Subject) -> Result<()> {
        if self.binding != *current {
            return fail(
                "stale-subject",
                0,
                "bytes, ABI, model, loader, map or source changed; recheck required",
            );
        }
        Ok(())
    }
}

pub fn check(subject: &Subject) -> Result<Report> {
    use sha2::{Digest, Sha256};
    let s = source::Program::decode(&subject.source)?;
    let decoded = rv::validate_package(&subject.package)?;
    rv::validate(&subject.symbolic, &subject.package.clobbers)?;
    if subject.max_ticks == 0 || subject.max_ticks > 64 {
        return fail("tick-bound", 0, "expected 1..64");
    }
    let mut next = 0u32;
    for row in &subject.rows {
        if u32::from(row.lo) != next || row.lo > row.hi || row.outputs != [10, 11, 12] {
            return fail(
                "partition",
                0,
                "rows must partition u16 in ascending order with ABI outputs",
            );
        }
        next = u32::from(row.hi) + 1;
    }
    if next != 65536 {
        return fail("partition", 0, "incomplete domain");
    }
    let mut report = Report {
        binding: subject.clone(),
        image_sha256: format!("{:x}", Sha256::digest(&subject.package.loaded)),
        inputs: 0,
        source_witnesses: BTreeMap::new(),
        symbolic_witnesses: BTreeMap::new(),
        binary_witnesses: BTreeMap::new(),
    };
    for row in &subject.rows {
        for input in row.lo..=row.hi {
            let result = (|| {
                let src = s.run(input);
                if src.steps.len() > usize::from(subject.max_ticks) {
                    return fail("tick-bound", 0, "source exceeds bound");
                }
                if src.steps != row.source {
                    return fail(
                        "logical-history",
                        0,
                        format!("expected {:?}; map claims {:?}", src.steps, row.source),
                    );
                }
                for (instructions, claim, witnesses) in [
                    (
                        &subject.symbolic,
                        &row.symbolic,
                        &mut report.symbolic_witnesses,
                    ),
                    (&decoded, &row.binary, &mut report.binary_witnesses),
                ] {
                    let native = rv::run(instructions, input);
                    if native.steps != *claim {
                        return fail(
                            "target-path",
                            native
                                .steps
                                .iter()
                                .zip(claim)
                                .find(|(a, b)| a != b)
                                .map_or(0, |(a, _)| a.offset),
                            format!("actual {:?}; claimed {:?}", native.steps, claim),
                        );
                    }
                    if native.outputs != src.outputs.map(u64::from) {
                        return fail(
                            "result",
                            native.steps.last().map_or(0, |x| x.offset),
                            format!("source {:?}, target {:?}", src.outputs, native.outputs),
                        );
                    }
                    for step in native.steps {
                        witnesses.entry((step.offset, step.edge)).or_insert(input);
                    }
                }
                for step in src.steps {
                    report.source_witnesses.entry(step).or_insert(input);
                }
                Ok(())
            })();
            if let Err(mut diagnostic) = result {
                diagnostic.input = Some(input);
                return Err(diagnostic);
            }
            report.inputs += 1;
        }
    }
    for site in s.inventory() {
        if !report.source_witnesses.contains_key(&site) {
            return fail(
                "source-unreachable",
                site.0,
                format!("unwitnessed source edge {}", site.1),
            );
        }
    }
    for (instructions, witnesses) in [
        (&subject.symbolic, &report.symbolic_witnesses),
        (&decoded, &report.binary_witnesses),
    ] {
        for site in rv::inventory(instructions) {
            if !witnesses.contains_key(&site) {
                return fail(
                    "target-unreachable",
                    site.0,
                    format!("unwitnessed target edge {:?}", site.1),
                );
            }
        }
    }
    Ok(report)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogicalObservation {
    pub outputs: [u64; 3],
    pub ticks: u64,
    pub events: Vec<String>,
    pub termination: String,
}
/// Measurements/predictions are supplied evidence, never manufactured by ISA replay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalReport {
    pub provenance: String,
    pub cycles: Option<u64>,
    pub energy_nj: Option<u64>,
    pub exceeded_estimate: bool,
}
pub fn compare_observations(
    a: &LogicalObservation,
    b: &LogicalObservation,
    physical: PhysicalReport,
) -> Result<PhysicalReport> {
    for i in 0..a.events.len().max(b.events.len()) {
        if a.events.get(i) != b.events.get(i) {
            return fail(
                "logical-event",
                i,
                format!(
                    "first differing event: {:?} vs {:?}",
                    a.events.get(i),
                    b.events.get(i)
                ),
            );
        }
    }
    if a != b {
        return fail(
            "logical-observation",
            0,
            "result, ticks or termination differs",
        );
    }
    Ok(physical)
}
