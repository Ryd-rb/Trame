//! Producer-only UM16 encoding and byte-preserving M1 identity stages.
#![forbid(unsafe_code)]

use std::sync::Arc;
use trame_wire::{
    Artifact, Diagnostic, Instruction, Kind, ParsedRecord, Program, Record, Request, STAGES, Stage,
    StageName, parse_record,
};

pub const CIRCUIT_EXCLUSION: &str = "UM16 virtual instruction semantics only";
pub const FAULTS_EXCLUSION: &str = "Healthy UM16 model without fault inputs";
pub const MODEL_BYTES: &[u8] = include_bytes!("../../../design/spec/02-um16.md");

fn error(code: &str, stage: StageName, detail: impl Into<String>) -> Diagnostic {
    Diagnostic::new(code, format!("/stages/{}", stage_name(stage)), detail)
}
pub fn stage_name(stage: StageName) -> &'static str {
    match stage {
        StageName::Source => "source",
        StageName::Preopt => "preopt",
        StageName::Postopt => "postopt",
        StageName::Target => "target",
        StageName::Binary => "binary",
        StageName::Circuit => "circuit",
        StageName::Faults => "faults",
    }
}

/// Emit exactly 8 + 4*N bytes after validating all words and successors.
pub fn emit(program: &Program) -> Result<Vec<u8>, Diagnostic> {
    program.validate()?;
    let mut image = Vec::with_capacity(8 + 4 * program.code.len());
    image.extend_from_slice(b"UM16\x01\x00");
    image.extend_from_slice(&(program.code.len() as u16).to_le_bytes());
    for instruction in &program.code {
        use Instruction::*;
        let word = match *instruction {
            Const(a, w) => {
                let [b, c] = w.to_le_bytes();
                [0x01, a, b, c]
            }
            Mov(a, b) => [0x02, a, b, 0],
            Addw(a, b, c) => [0x03, a, b, c],
            Subw(a, b, c) => [0x04, a, b, c],
            Ule(a, b, c) => [0x05, a, b, c],
            Eq(a, b, c) => [0x06, a, b, c],
            And(a, b, c) => [0x07, a, b, c],
            Xor(a, b, c) => [0x08, a, b, c],
            Or(a, b, c) => [0x09, a, b, c],
            Shr(a, b, c) => [0x0a, a, b, c],
            Shl(a, b, c) => [0x0b, a, b, c],
            Mulw(a, b, c) => [0x0c, a, b, c],
            Ult(a, b, c) => [0x0d, a, b, c],
            Br0(a, w) => {
                let [b, c] = w.to_le_bytes();
                [0x10, a, b, c]
            }
            Jmp(w) => {
                let [b, c] = w.to_le_bytes();
                [0x11, 0, b, c]
            }
            Ret(a, b, c) => [0x12, a, b, c],
        };
        image.extend_from_slice(&word);
    }
    Ok(image)
}

/// Exact identity is mandatory at all M1 Program-stage seams, including raw spelling.
pub fn require_identity(
    before: &ParsedRecord,
    after: &ParsedRecord,
    stage: StageName,
) -> Result<(), Diagnostic> {
    if !matches!(
        stage,
        StageName::Preopt | StageName::Postopt | StageName::Target
    ) {
        return Err(error(
            "encode.stage",
            stage,
            "identity destination must be preopt, postopt or target",
        ));
    }
    let (Record::Program(a), Record::Program(b)) = (before.record(), after.record()) else {
        return Err(error(
            "encode.profile",
            stage,
            "identity passes require UM16 Program subjects",
        ));
    };
    if a != b || before.raw_bytes() != after.raw_bytes() {
        return Err(error(
            "encode.nonidentity",
            stage,
            "M1 identity pass changed original Program bytes or instruction sequence; a replacement requires a new revision and rechecking",
        ));
    }
    Ok(())
}

/// A model binding supported by this encoder, with fixed applicability dispositions.
/// Installed-model authorization is the coordinator's responsibility.
#[derive(Clone, Debug)]
pub struct Model {
    reference: Artifact,
}
impl Model {
    /// The built-in profile is the exact frozen chapter-02 model, not an external evaluator.
    pub fn um16() -> Result<Self, Diagnostic> {
        Ok(Self {
            reference: Artifact::from_bytes("model", MODEL_BYTES)?,
        })
    }
    /// Bind an installed role reference; refuse different model content, even self-consistent content.
    pub fn bind(reference: &Artifact, bytes: &[u8]) -> Result<Self, Diagnostic> {
        reference.verify(bytes)?;
        if bytes != MODEL_BYTES {
            return Err(Diagnostic::new(
                "encode.model",
                "/model",
                "encoder supports only the exact bundled UM16 profile model",
            ));
        }
        Ok(Self {
            reference: reference.clone(),
        })
    }
    pub fn reference(&self) -> &Artifact {
        &self.reference
    }
}

#[derive(Clone, Debug)]
pub struct Subject {
    stage: StageName,
    reference: Artifact,
    bytes: Arc<[u8]>,
}
impl Subject {
    fn new(stage: StageName, bytes: Arc<[u8]>) -> Result<Self, Diagnostic> {
        Ok(Self {
            stage,
            reference: Artifact::from_bytes(stage_name(stage), &bytes)?,
            bytes,
        })
    }
    pub fn stage(&self) -> StageName {
        self.stage
    }
    pub fn reference(&self) -> &Artifact {
        &self.reference
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    /// Call against registered bytes immediately before consuming or staging the subject.
    pub fn verify(&self, bytes: &[u8]) -> Result<(), Diagnostic> {
        self.reference
            .verify(bytes)
            .map_err(|e| error("subject.mismatch", self.stage, e.detail))?;
        if bytes != self.bytes() {
            return Err(error(
                "subject.mismatch",
                self.stage,
                "registered bytes differ from immutable identity subject",
            ));
        }
        Ok(())
    }
}

/// The five subjects are private candidates, not an eligible verdict or a publication grant.
#[derive(Clone, Debug)]
pub struct IdentityPipeline {
    model: Model,
    source: ParsedRecord,
    subjects: [Subject; 5],
    stages: [Stage; 7],
}
impl IdentityPipeline {
    pub fn new(source: &[u8]) -> Result<Self, Diagnostic> {
        Self::with_model(source, Model::um16()?)
    }
    pub fn with_model(source: &[u8], model: Model) -> Result<Self, Diagnostic> {
        let source = parse_record(Kind::Program, source)?;
        // Separate stage identities survive these deliberately identity-only passes.
        let preopt = source.clone();
        require_identity(&source, &preopt, StageName::Preopt)?;
        let postopt = preopt.clone();
        require_identity(&preopt, &postopt, StageName::Postopt)?;
        let target = postopt.clone();
        require_identity(&postopt, &target, StageName::Target)?;
        let Record::Program(program) = target.record() else {
            return Err(error(
                "encode.profile",
                StageName::Target,
                "expected Program",
            ));
        };
        let binary: Arc<[u8]> = emit(program)?.into();
        let raw: Arc<[u8]> = source.raw_bytes().into();
        let subjects = [
            Subject::new(StageName::Source, raw.clone())?,
            Subject::new(StageName::Preopt, raw.clone())?,
            Subject::new(StageName::Postopt, raw.clone())?,
            Subject::new(StageName::Target, raw)?,
            Subject::new(StageName::Binary, binary)?,
        ];
        let stages = std::array::from_fn(|i| Stage {
            name: STAGES[i],
            artifact: subjects.get(i).map(|s| s.reference.clone()),
            exclusion: match i {
                5 => Some(CIRCUIT_EXCLUSION.into()),
                6 => Some(FAULTS_EXCLUSION.into()),
                _ => None,
            },
        });
        Ok(Self {
            model,
            source,
            subjects,
            stages,
        })
    }
    /// Import existing stage bytes without allowing even a semantically equivalent rewrite.
    pub fn from_subjects(model: Model, bytes: [&[u8]; 5]) -> Result<Self, Diagnostic> {
        let pipeline = Self::with_model(bytes[0], model)?;
        pipeline.verify_subjects(bytes)?;
        Ok(pipeline)
    }
    pub fn model(&self) -> &Model {
        &self.model
    }
    pub fn source(&self) -> &ParsedRecord {
        &self.source
    }
    pub fn subjects(&self) -> &[Subject; 5] {
        &self.subjects
    }
    pub fn stages(&self) -> &[Stage; 7] {
        &self.stages
    }
    pub fn binary(&self) -> &[u8] {
        self.subjects[4].bytes()
    }
    pub fn subject(&self, stage: StageName) -> Option<&Subject> {
        self.subjects.iter().find(|s| s.stage == stage)
    }
    pub fn verify_subjects(&self, bytes: [&[u8]; 5]) -> Result<(), Diagnostic> {
        for (subject, bytes) in self.subjects.iter().zip(bytes) {
            subject.verify(bytes)?;
        }
        Ok(())
    }
    /// Bind a complete wire Request to all seven immutable dispositions and this model.
    pub fn bind_request(&self, request: &Request) -> Result<(), Diagnostic> {
        request.bind_model(
            self.model.reference(),
            [CIRCUIT_EXCLUSION, FAULTS_EXCLUSION],
        )?;
        for (expected, actual) in self.stages.iter().zip(&request.stages) {
            if expected != actual {
                return Err(error(
                    "subject.mismatch",
                    expected.name,
                    "request stage differs from immutable identity pipeline",
                ));
            }
        }
        Ok(())
    }
}
