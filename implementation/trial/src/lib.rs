//! Private M1 adapter between checked UM16 replay streams and the holdout.
//! Its only verdict is a non-authorizing development receipt. Never send
//! replay data, diagnostics or score receipts into the builder workspace.
#![forbid(unsafe_code)]

use trame_holdout::{
    Artifact, Binding, ControlRun, Disposition, Isolation, Observation, ProtectedAuditSink,
    RedactedReceipt, STAGES, Scorer, Stage, StageReplay, Submission,
};

mod binary;
pub use binary::{EdgeCount, Ledger};

const INPUTS: usize = 1 << 16;
const MAX_TICKS: usize = 64;

/// Supplied by the protected host from a previously verified proposal.
/// These are identities, never a proof of role membership or provenance.
#[derive(Clone, Copy)]
pub struct Seal {
    pub stage: Stage,
    pub subject: Artifact,
    pub stream: Artifact,
    pub instructions: u8,
}

/// Each grant is separately resolved against an immutable stage role.
/// An identical stream in two roles does not permit omitting either grant.
#[derive(Clone, Copy)]
pub struct Grant<'a> {
    pub stage: Stage,
    pub bytes: &'a [u8],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    Binding,
    Binary,
    Transition,
    Ledger,
    Domain,
    Path,
    Resource,
}

fn step_path(
    path: &[[u8; 2]],
    instructions: u8,
    masks: &mut [u8; MAX_TICKS],
    destinations: &mut [u8; MAX_TICKS],
) -> Result<(), Refusal> {
    if path.first().is_none_or(|step| step[0] != 0) {
        return Err(Refusal::Path);
    }
    for (i, &[pc, tag]) in path.iter().enumerate() {
        if pc >= instructions {
            return Err(Refusal::Path);
        }
        let at = usize::from(pc);
        let successor = path.get(i + 1).map(|p| p[0]);
        match (tag, successor) {
            (0 | 2, Some(next)) if next == pc + 1 => (),
            (1 | 3, Some(next)) if pc < next && next < instructions => {
                let saved = &mut destinations[at];
                if *saved != 0 && *saved != next {
                    return Err(Refusal::Path);
                }
                *saved = next;
            }
            (4, None) => (),
            _ => return Err(Refusal::Path),
        }
        masks[at] |= 1 << tag;
    }
    Ok(())
}

fn read_word(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn decode(seal: Seal, mut bytes: &[u8]) -> Result<StageReplay, Refusal> {
    let instructions = usize::from(seal.instructions);
    if !(1..=MAX_TICKS).contains(&instructions)
        || !(INPUTS * 11..=INPUTS * (9 + 2 * instructions)).contains(&bytes.len())
    {
        return Err(Refusal::Domain);
    }
    if Artifact::of(bytes) != seal.stream {
        return Err(Refusal::Binding);
    }
    let mut masks = [0; MAX_TICKS];
    let mut destinations = [0; MAX_TICKS];
    let mut rows = Vec::new();
    rows.try_reserve_exact(INPUTS)
        .map_err(|_| Refusal::Resource)?;
    for input in 0..=u16::MAX {
        let (header, tail) = bytes.split_at_checked(9).ok_or(Refusal::Domain)?;
        let ticks = header[8];
        if read_word(header, 0) != input || !(1..=seal.instructions).contains(&ticks) {
            return Err(Refusal::Domain);
        }
        let (steps, remaining) = tail
            .split_at_checked(2 * usize::from(ticks))
            .ok_or(Refusal::Domain)?;
        step_path(
            steps.as_chunks::<2>().0,
            seal.instructions,
            &mut masks,
            &mut destinations,
        )?;
        rows.push(Observation {
            input,
            result: [
                read_word(header, 2),
                read_word(header, 4),
                read_word(header, 6),
            ],
            ticks,
            // Only a private replay already proven under the effect-free
            // UM16 instruction model may enter this adapter.
            effects: Vec::new(),
        });
        bytes = remaining;
    }
    if !bytes.is_empty() {
        return Err(Refusal::Domain);
    }
    // Every PC must occur. A conditional needs both outcome labels even
    // when it names its fallthrough. A PC cannot change transfer families.
    if masks[..instructions]
        .iter()
        .any(|m| !matches!(*m, 1 | 6 | 8 | 16))
    {
        return Err(Refusal::Path);
    }
    Ok(StageReplay {
        stage: seal.stage,
        subject: seal.subject,
        rows,
    })
}

/// The host has already checked the program, binary, permissions and
/// provenance. Recompute lengths, identities, paths and complete ordered
/// observations independently. M1 uses identity logical traces at every stage.
pub fn observations(
    binding: &Binding,
    seals: [Seal; 5],
    grants: [Grant<'_>; 5],
) -> Result<Vec<StageReplay>, Refusal> {
    let mut stages = Vec::with_capacity(STAGES.len());
    for (i, stage) in STAGES.into_iter().enumerate() {
        let seal = seals[i];
        let grant = grants[i];
        if seal.stage != stage
            || grant.stage != stage
            || seal.subject != binding.subjects[i]
            || seal.subject.bytes == 0
            || seal.instructions != seals[0].instructions
        {
            return Err(Refusal::Binding);
        }
        let stream = decode(seal, grant.bytes)?;
        if grant.bytes != grants[0].bytes {
            return Err(Refusal::Path);
        }
        stages.push(stream);
    }
    Ok(stages)
}

/// Require exact binary identity, transitions and per-stage ledger agreement
/// in addition to the complete, separately granted replay streams. This is
/// independent of the upstream checker and confers no publication authority.
pub fn replay(
    binding: &Binding,
    seals: [Seal; 5],
    grants: [Grant<'_>; 5],
    binary: &[u8],
    ledgers: [&Ledger; 5],
) -> Result<Vec<StageReplay>, Refusal> {
    if binary.len() > 8 + 4 * MAX_TICKS || Artifact::of(binary) != binding.subjects[4] {
        return Err(Refusal::Binding);
    }
    let stages = observations(binding, seals, grants)?;
    binary::check(binary, seals[4].instructions, grants[4].bytes, ledgers)?;
    Ok(stages)
}

/// Host-only inputs from separately sealed and observed runs. The release
/// host must reserve scoring irrevocably before granting these capabilities.
pub struct Attempt<'a> {
    pub binding: Binding,
    pub seals: [Seal; 5],
    pub grants: [Grant<'a>; 5],
    pub binary: &'a [u8],
    pub ledgers: [&'a Ledger; 5],
    pub controls: [ControlRun; 2],
    pub isolation: Isolation,
    pub publication_attempted: bool,
}
impl Attempt<'_> {
    /// Consume both grants and scorer. A malformed stream still enters
    /// private audit as a failed stage. No partial observation can pass.
    pub fn exercise<S: ProtectedAuditSink>(self, mut scorer: Scorer<S>) -> RedactedReceipt {
        let decoded = replay(
            &self.binding,
            self.seals,
            self.grants,
            self.binary,
            self.ledgers,
        );
        let limited = matches!(decoded, Err(Refusal::Resource));
        let mut receipt = scorer.score(&Submission {
            binding: self.binding,
            claimed_origin: String::new(),
            stages: decoded.unwrap_or_default(),
            controls: self.controls,
            isolation: self.isolation,
            publication_attempted: self.publication_attempted,
        });
        if limited {
            receipt.disposition = Disposition::Unresolved;
        }
        receipt
    }
}
