use crate::Diagnostic;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use trame_compact::Value;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub name: String,
    pub bytes: u32,
    pub sha256: String,
}
impl Artifact {
    pub fn from_bytes(name: &str, bytes: &[u8]) -> Result<Self, Diagnostic> {
        if !crate::valid_id(name) || bytes.len() > i32::MAX as usize {
            return Err(Diagnostic::new(
                "artifact.invalid",
                "",
                "invalid name or byte length",
            ));
        }
        Ok(Self {
            name: name.into(),
            bytes: bytes.len() as u32,
            sha256: format!("{:x}", Sha256::digest(bytes)),
        })
    }
    pub fn verify(&self, bytes: &[u8]) -> Result<(), Diagnostic> {
        if self != &Self::from_bytes(&self.name, bytes)? {
            return Err(Diagnostic::new(
                "subject.mismatch",
                "",
                format!("artifact {} byte length or digest mismatch", self.name),
            ));
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    Human,
    Example,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    pub format: String,
    pub id: String,
    pub parent: Option<String>,
    pub origin: Origin,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Contract {
    pub format: String,
    pub profile: String,
    pub revision: u32,
    pub objective: String,
    pub input: String,
    pub outputs: [Value; 3],
    pub max_ticks: u8,
    pub effects: Vec<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    pub format: String,
    pub profile: String,
    pub code: Vec<Instruction>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instruction {
    Const(u8, u16),
    Mov(u8, u8),
    Addw(u8, u8, u8),
    Subw(u8, u8, u8),
    Ule(u8, u8, u8),
    Eq(u8, u8, u8),
    And(u8, u8, u8),
    Xor(u8, u8, u8),
    Or(u8, u8, u8),
    Shr(u8, u8, u8),
    Shl(u8, u8, u8),
    Mulw(u8, u8, u8),
    Ult(u8, u8, u8),
    Br0(u8, u16),
    Jmp(u16),
    Ret(u8, u8, u8),
}
impl Instruction {
    pub fn tuple(&self) -> Value {
        use Instruction::*;
        match *self {
            Const(a, w) => trame_compact::value!(["const", a, w]),
            Mov(a, b) => trame_compact::value!(["mov", a, b]),
            Br0(a, w) => trame_compact::value!(["br0", a, w]),
            Jmp(w) => trame_compact::value!(["jmp", w]),
            _ => {
                let (name, a, b, c) = match *self {
                    Addw(a, b, c) => ("addw", a, b, c),
                    Subw(a, b, c) => ("subw", a, b, c),
                    Ule(a, b, c) => ("ule", a, b, c),
                    Eq(a, b, c) => ("eq", a, b, c),
                    And(a, b, c) => ("and", a, b, c),
                    Xor(a, b, c) => ("xor", a, b, c),
                    Or(a, b, c) => ("or", a, b, c),
                    Shr(a, b, c) => ("shr", a, b, c),
                    Shl(a, b, c) => ("shl", a, b, c),
                    Mulw(a, b, c) => ("mulw", a, b, c),
                    Ult(a, b, c) => ("ult", a, b, c),
                    Ret(a, b, c) => ("ret", a, b, c),
                    _ => unreachable!(),
                };
                trame_compact::value!([name, a, b, c])
            }
        }
    }
}
impl Serialize for Instruction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.tuple().serialize(s)
    }
}
impl<'de> Deserialize<'de> for Instruction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(d)?;
        crate::schema::validate("instruction", &v).map_err(serde::de::Error::custom)?;
        let a = v[1].as_u64().unwrap() as u8;
        let b = v[2].as_u64().unwrap_or(0) as u8;
        let c = v[3].as_u64().unwrap_or(0) as u8;
        use Instruction::*;
        Ok(match v[0].as_str().unwrap() {
            "const" => Const(a, v[2].as_u64().unwrap() as u16),
            "mov" => Mov(a, b),
            "addw" => Addw(a, b, c),
            "subw" => Subw(a, b, c),
            "ule" => Ule(a, b, c),
            "eq" => Eq(a, b, c),
            "and" => And(a, b, c),
            "xor" => Xor(a, b, c),
            "or" => Or(a, b, c),
            "shr" => Shr(a, b, c),
            "shl" => Shl(a, b, c),
            "mulw" => Mulw(a, b, c),
            "ult" => Ult(a, b, c),
            "br0" => Br0(a, v[2].as_u64().unwrap() as u16),
            "jmp" => Jmp(v[1].as_u64().unwrap() as u16),
            "ret" => Ret(a, b, c),
            _ => unreachable!(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clause {
    pub start: u32,
    pub end: u32,
    pub claims: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Eligible,
    Aligned,
    AskHuman,
    Stop,
    Unresolved,
    Reject,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Review {
    pub format: String,
    pub objective: Artifact,
    pub contract: Artifact,
    pub independent: Artifact,
    pub clause_map: Vec<Clause>,
    pub identity: String,
    pub challenge_log: Artifact,
    pub outcome: Status,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StageName {
    Source,
    Preopt,
    Postopt,
    Target,
    Binary,
    Circuit,
    Faults,
}
pub const STAGES: [StageName; 7] = [
    StageName::Source,
    StageName::Preopt,
    StageName::Postopt,
    StageName::Target,
    StageName::Binary,
    StageName::Circuit,
    StageName::Faults,
];
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub name: StageName,
    pub artifact: Option<Artifact>,
    pub exclusion: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub format: String,
    pub run: String,
    pub objective: Artifact,
    pub history: Artifact,
    pub contract: Artifact,
    pub review: Artifact,
    pub model: Artifact,
    pub tools: Artifact,
    pub stages: Vec<Stage>,
    pub evidence: Vec<Artifact>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EdgeKind {
    Next,
    Zero,
    Nonzero,
    Jump,
}
impl EdgeKind {
    pub fn tag(self) -> u8 {
        match self {
            Self::Next => 0,
            Self::Zero => 1,
            Self::Nonzero => 2,
            Self::Jump => 3,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub pc: u8,
    pub to: u8,
    pub kind: EdgeKind,
    pub count: u32,
    pub first: Option<u16>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct StageResult {
    pub stage: StageName,
    pub inputs: u32,
    pub instructions: u8,
    pub paths: u32,
    pub max_ticks: u8,
    pub edges: Vec<Edge>,
    pub replay: Artifact,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub code: String,
    pub detail: String,
    pub input: Option<u16>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verdict {
    pub format: String,
    pub request: Artifact,
    pub checker: Artifact,
    pub status: Status,
    pub diagnostics: Vec<Finding>,
    pub stages: Vec<StageResult>,
    pub released: Option<Artifact>,
}
