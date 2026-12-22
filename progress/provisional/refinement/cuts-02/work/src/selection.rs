//! Independently parsed producer *data*. No producer library dependency.
use crate::{Artifact, Checked, Closure, Result, model_error, parse, require};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use trame_checker_data::Value;
use trame_isa_models::{
    self as model, Edge, NativeStep, Row,
    rv::{Alu, Condition, Instruction},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    format: String,
    profile: String,
    semantics: String,
    base: String,
    entry: usize,
    end: usize,
    sha256: String,
    clobbers: Vec<u8>,
    cells: Vec<Cell>,
    spans: Vec<Span>,
    instructions: Vec<Selected>,
    pins: Vec<Value>,
    source_instructions: Vec<Value>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cell {
    source: u8,
    register: u8,
    shift: u8,
    bits: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Span {
    source_pc: usize,
    first: usize,
    end: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
enum Selected {
    Add(u8, u8, u8),
    Sub(u8, u8, u8),
    And(u8, u8, u8),
    Or(u8, u8, u8),
    Xor(u8, u8, u8),
    Sltu(u8, u8, u8),
    Addi(u8, u8, u32),
    Andi(u8, u8, u32),
    Ori(u8, u8, u32),
    Xori(u8, u8, u32),
    Sltiu(u8, u8, u32),
    Slli(u8, u8, u32),
    Srli(u8, u8, u32),
    Lui(u8, u32),
    Beq(u8, u8, u32),
    Bne(u8, u8, u32),
    Bltu(u8, u8, u32),
    Bgeu(u8, u8, u32),
    Jal(u32),
}
impl Selected {
    fn instruction(&self, pc: usize) -> Result<Instruction> {
        use Selected::*;
        let relative = |d: u32| -> Result<usize> {
            usize::try_from((pc as i128) + i128::from(d as i32))
                .map_err(|_| "destination overflow".into())
        };
        Ok(match *self {
            Add(rd, a, b) => Instruction::Reg {
                op: Alu::Add,
                rd,
                a,
                b,
            },
            Sub(rd, a, b) => Instruction::Reg {
                op: Alu::Sub,
                rd,
                a,
                b,
            },
            And(rd, a, b) => Instruction::Reg {
                op: Alu::And,
                rd,
                a,
                b,
            },
            Or(rd, a, b) => Instruction::Reg {
                op: Alu::Or,
                rd,
                a,
                b,
            },
            Xor(rd, a, b) => Instruction::Reg {
                op: Alu::Xor,
                rd,
                a,
                b,
            },
            Sltu(rd, a, b) => Instruction::Reg {
                op: Alu::Sltu,
                rd,
                a,
                b,
            },
            Addi(rd, a, imm) => Instruction::Imm {
                op: Alu::Add,
                rd,
                a,
                imm: i64::from(imm as i32),
            },
            Andi(rd, a, imm) => Instruction::Imm {
                op: Alu::And,
                rd,
                a,
                imm: i64::from(imm as i32),
            },
            Ori(rd, a, imm) => Instruction::Imm {
                op: Alu::Or,
                rd,
                a,
                imm: i64::from(imm as i32),
            },
            Xori(rd, a, imm) => Instruction::Imm {
                op: Alu::Xor,
                rd,
                a,
                imm: i64::from(imm as i32),
            },
            Sltiu(rd, a, imm) => Instruction::Imm {
                op: Alu::Sltu,
                rd,
                a,
                imm: i64::from(imm as i32),
            },
            Slli(rd, a, imm) => Instruction::Imm {
                op: Alu::Sll,
                rd,
                a,
                imm: i64::from(imm as i32),
            },
            Srli(rd, a, imm) => Instruction::Imm {
                op: Alu::Srl,
                rd,
                a,
                imm: i64::from(imm as i32),
            },
            Lui(rd, high) => {
                let high = i64::from(high as i32);
                require((-524288..=1048575).contains(&high), "LUI field")?;
                Instruction::Lui {
                    rd,
                    value: i64::from(((high as u32) << 12) as i32),
                }
            }
            Beq(a, b, d) => Instruction::Branch {
                condition: Condition::Eq,
                a,
                b,
                target: relative(d)?,
            },
            Bne(a, b, d) => Instruction::Branch {
                condition: Condition::Ne,
                a,
                b,
                target: relative(d)?,
            },
            Bltu(a, b, d) => Instruction::Branch {
                condition: Condition::Ltu,
                a,
                b,
                target: relative(d)?,
            },
            Bgeu(a, b, d) => Instruction::Branch {
                condition: Condition::Geu,
                a,
                b,
                target: relative(d)?,
            },
            Jal(d) => Instruction::Jump {
                target: relative(d)?,
            },
        })
    }
}
type SourceSteps = Vec<(usize, u8)>;
type Triples = Vec<(String, usize, String)>;
type SourceCut = (u16, u16, SourceSteps, SourceSteps, [String; 3]);
type TargetCut = (u16, u16, SourceSteps, Triples, [String; 3]);
type BinaryCut = (u16, u16, Triples, Triples, [String; 3]);
fn steps(t: &Triples, scale: usize) -> Result<Vec<NativeStep>> {
    t.iter()
        .map(|(asset, offset, edge)| {
            require(asset == "code", "cut asset")?;
            let edge = match edge.as_str() {
                "next" => Edge::Next,
                "taken" => Edge::Taken,
                "fallthrough" => Edge::Fallthrough,
                "jump" => Edge::Jump,
                "end" => Edge::End,
                _ => return Err("cut edge".into()),
            };
            Ok(NativeStep {
                offset: offset.checked_mul(scale).ok_or("cut offset overflow")?,
                edge,
            })
        })
        .collect()
}
fn source_image(raw: &[u8]) -> Result<Vec<u8>> {
    let c = trame_checker_core::parse_program(raw).map_err(|e| e.to_string())?;
    let mut image = b"UM16\x01\0".to_vec();
    image.extend_from_slice(&(c.instructions().len() as u16).to_le_bytes());
    for i in c.instructions() {
        image.extend_from_slice(&i.fields());
    }
    Ok(image)
}
/// Reconstruct source tuples from independently validated instruction fields.
pub fn source_rows(raw: &[u8]) -> Result<Vec<Value>> {
    let code = trame_checker_core::parse_program(raw).map_err(|e| e.to_string())?;
    code.instructions()
        .iter()
        .map(|instruction| {
            let [op, a, b, c] = instruction.fields();
            let name = match op {
                1 => "const",
                2 => "mov",
                3 => "addw",
                4 => "subw",
                5 => "ule",
                6 => "eq",
                7 => "and",
                8 => "xor",
                9 => "or",
                10 => "shr",
                11 => "shl",
                12 => "mulw",
                13 => "ult",
                16 => "br0",
                17 => "jmp",
                18 => "ret",
                _ => return Err("source opcode".into()),
            };
            let mut row = vec![Value::String(name.into())];
            if op != 17 {
                row.push(u64::from(a).into());
            }
            if [1, 16, 17].contains(&op) {
                row.push(u64::from(u16::from_le_bytes([b, c])).into());
            } else {
                row.push(u64::from(b).into());
                if op != 2 {
                    row.push(u64::from(c).into());
                }
            }
            Ok(Value::Array(row))
        })
        .collect()
}
pub fn check_source_cuts(raw: &[u8], source: &[u8]) -> Result<()> {
    check_portable_cuts(raw, source, None)
}

/// Both forms require the same steps and ordered register labels. For a
/// nonidentity proof, derive both instruction streams from their exact bytes
/// and compare the entire state before checking the submitted history.
pub(crate) fn check_portable_cuts(raw: &[u8], source: &[u8], other: Option<&[u8]>) -> Result<()> {
    let cuts: Vec<SourceCut> = parse(raw)?;
    let decode = |s: &[u8]| model::source::Program::decode(&source_image(s)?).map_err(model_error);
    let src = decode(source)?;
    let peer = other.map(decode).transpose()?;
    let code = trame_checker_core::parse_program(source).map_err(crate::transport_error)?;
    let mut next = 0u32;
    for (lo, hi, a, b, out) in cuts {
        require(u32::from(lo) == next && lo <= hi, "source cut partition")?;
        let last = a.last().ok_or("empty source history")?.0;
        let ret = code
            .instructions()
            .get(last)
            .ok_or("source terminal PC")?
            .fields();
        require(
            ret[0] == 18
                && out
                    == ret[1..]
                        .iter()
                        .map(|r| format!("r{r}"))
                        .collect::<Vec<_>>()
                        .as_slice(),
            "source cut outputs",
        )?;
        for k in lo..=hi {
            let path = match &peer {
                None => src.run(k),
                Some(rhs) => src.lockstep(rhs, k).map_err(model_error)?,
            };
            if path.steps != a || path.steps != b {
                return Err(format!("source cut history at {k}"));
            }
        }
        next = u32::from(hi) + 1;
    }
    require(next == 65536, "source cut incomplete")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Loader {
    format: String,
    operation: String,
    effects: Vec<Value>,
    continuation: String,
}

#[allow(clippy::too_many_arguments)]
pub fn subject(
    c: &Closure,
    source: &[u8],
    target: &[u8],
    package: &[u8],
    target_cuts: &[u8],
    binary_cuts: &[u8],
    max_ticks: u8,
) -> Result<model::Subject> {
    let sel: Selection = parse(target)?;
    require(
        sel.format == "trame.rv64i-selection/1" && sel.profile == "rv64i/1" && sel.pins.is_empty(),
        "unresolved: selection profile or private pins",
    )?;
    require(
        sel.source_instructions == source_rows(source)?,
        "selection source binding",
    )?;
    // Cells/spans are retained diagnostic hints only, never semantic proof premises.
    let symbolic = sel
        .instructions
        .iter()
        .enumerate()
        .map(|(i, x)| x.instruction(i * 4))
        .collect::<Result<Vec<_>>>()?;
    let p: crate::records::Package = parse(package)?;
    require(
        p.format == "trame.target-package/1" && p.profile == "rv64i/1" && p.assets.len() == 1,
        "M2 requires one code asset",
    )?;
    let a = &p.assets[0];
    require(
        a.id == "code" && a.kind == "code" && p.entry == a.id && a.alignment <= 2147483647,
        "code asset or entry",
    )?;
    let base = a.base.as_deref().ok_or("addressed code required")?;
    require(
        base.len() == 16
            && base
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            && base == sel.base,
        "fixed lowercase base",
    )?;
    let base = u64::from_str_radix(base, 16).map_err(|e| e.to_string())?;
    let loader: Loader = parse(p.loader.resolve(c)?)?;
    require(
        loader.format == "trame.rv64i-identity-loader/1"
            && loader.operation == "identity"
            && loader.effects.is_empty()
            && loader.continuation == "exclusive-end-runner-boundary",
        "unresolved: loader",
    )?;
    let image = a.content.resolve(c)?.to_vec();
    require(
        crate::hash(&image) == sel.sha256,
        "selection final byte binding",
    )?;
    let mut clobbers = sel.clobbers.clone();
    // Producer lists outputs with scratch. Outputs are implicit in fixed model ABI.
    require(
        [10, 11, 12]
            .iter()
            .all(|r| clobbers.iter().filter(|x| *x == r).count() == 1),
        "output clobber list",
    )?;
    clobbers.retain(|r| ![10, 11, 12].contains(r));
    let tc: Vec<TargetCut> = parse(target_cuts)?;
    let bc: Vec<BinaryCut> = parse(binary_cuts)?;
    require(tc.len() == bc.len(), "adjacent cut partitions differ")?;
    let mut rows = Vec::new();
    for ((lo, hi, source, ir, out), (bl, bh, bir, bin, bout)) in tc.into_iter().zip(bc) {
        require(
            lo == bl && hi == bh && out == bout && out == ["x10", "x11", "x12"] && ir == bir,
            "adjacent cuts differ",
        )?;
        rows.push(Row {
            lo,
            hi,
            source,
            symbolic: steps(&ir, 4)?,
            binary: steps(&bin, 1)?,
            outputs: [10, 11, 12],
        });
    }
    Ok(model::Subject {
        source: source_image(source)?,
        symbolic,
        package: model::Package {
            profile: p.profile,
            model: model::MODEL.into(),
            asset: a.id.clone(),
            asset_count: 1,
            base,
            alignment: u64::from(a.alignment),
            entry: sel.entry,
            end: sel.end,
            loaded: image.clone(),
            image,
            clobbers,
            pins: vec![],
        },
        rows,
        max_ticks,
    })
}

/// Candidate-only data port; no producer replay summary is trusted.
pub const BUNDLE_FILES: [&str; 10] = [
    "binary-cuts.trc",
    "bundle.trc",
    "code.bin",
    "cuts.trc",
    "loader.trc",
    "package.trc",
    "producer-replay.trc",
    "selection.trc",
    "source.trame",
    "target-cuts.trc",
];
pub fn check_bundle(c: &Closure) -> Result<Checked> {
    require(
        c.len() == BUNDLE_FILES.len() && BUNDLE_FILES.iter().all(|n| c.contains_key(*n)),
        "exact ten-file bundle closure required",
    )?;
    #[derive(Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Bundle {
        format: String,
        purpose: String,
        relations: Vec<BundleRelation>,
        subjects: BTreeMap<String, Artifact>,
        unresolved: Vec<String>,
    }
    #[derive(Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct BundleRelation {
        cuts: String,
        from: String,
        to: String,
    }
    let get = |n: &str| {
        c.get(n)
            .map(Vec::as_slice)
            .ok_or_else(|| format!("missing {n}"))
    };
    let b: Bundle = parse(get("bundle.trc")?)?;
    require(
        b.format == "trame.rv64i-producer-bundle/1"
            && b.purpose == "candidate-only"
            && b.subjects.len() == 9
            && BUNDLE_FILES
                .iter()
                .filter(|n| **n != "bundle.trc")
                .all(|n| b.subjects.contains_key(*n)),
        "bundle shape",
    )?;
    for (n, a) in &b.subjects {
        require(n == &a.name, "bundle name mismatch")?;
        a.resolve(c)?;
    }
    require(
        b.relations.len() == 2
            && b.relations[0].from == "source.trame"
            && b.relations[0].to == "selection.trc"
            && b.relations[0].cuts == "target-cuts.trc"
            && b.relations[1].from == "selection.trc"
            && b.relations[1].to == "code.bin"
            && b.relations[1].cuts == "binary-cuts.trc",
        "bundle relation binding",
    )?;
    let subject = subject(
        c,
        get("source.trame")?,
        get("selection.trc")?,
        get("package.trc")?,
        get("target-cuts.trc")?,
        get("binary-cuts.trc")?,
        64,
    )?;
    // Also crosscheck the independently exported direct source→binary map.
    let direct: Vec<TargetCut> = parse(get("cuts.trc")?)?;
    require(direct.len() == subject.rows.len(), "direct cut partition")?;
    for ((lo, hi, src, bin, out), r) in direct.into_iter().zip(&subject.rows) {
        require(
            lo == r.lo
                && hi == r.hi
                && src == r.source
                && steps(&bin, 1)? == r.binary
                && out == ["x10", "x11", "x12"],
            "direct cut disagrees",
        )?;
    }
    let report = model::check(&subject).map_err(model_error)?;
    Ok(Checked {
        raw: c.clone(),
        request: None,
        report,
        stages: vec![],
    })
}
