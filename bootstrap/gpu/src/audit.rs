//! An independent, deliberately small postcondition on the binary. Input
//! must also pass the Vulkan SDK validator (typing, ID uniqueness, dominance
//! and instruction grammar). No emitter state or lowering trace is consumed.
//! Each word access must implement the same unsigned-bound lemma, even on a
//! path never taken in any test. Unknown memory operations fail closed.
use crate::{Binding, Entry, Resource, Stage};
use spirv::{Decoration as D, GLOp, Op, StorageClass as Class};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
mod stages;
mod translation;
pub use translation::{Correspondence, translation};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    pub descriptors: usize,
    pub word_accesses: usize,
    pub samples: usize,
    pub shifts: usize,
    pub guarded_conversions: usize,
}
type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Copy)]
struct Instruction<'a> {
    op: Op,
    a: &'a [u32],
}
fn decode(bytes: &[u32]) -> Result<Vec<Instruction<'_>>> {
    let [spirv::MAGIC_NUMBER, 0x00010300, _, bound, 0, tail @ ..] = bytes else {
        return Err("expected SPIR-V 1.3".into());
    };
    if *bound > 500_000 || bytes.len() > 4_194_304 {
        return Err("binary resource bound".into());
    }
    let mut stream = tail;
    let mut list = Vec::new();
    while let Some(&first) = stream.first() {
        let n = (first >> 16) as usize;
        let op = Op::from_u32(first & 65535).ok_or("unknown operation")?;
        let a = stream.get(1..n).ok_or("invalid instruction size")?;
        list.push(Instruction { op, a });
        stream = &stream[n..];
    }
    Ok(list)
}

#[derive(Default)]
struct Facts {
    ints: Set<u32>,
    floats: Set<u32>,
    float_bits: Map<u32, u32>,
    image_types: Set<u32>,
    combined: Set<u32>,
    slots: Map<u32, usize>,
    bools: Set<u32>,
    ptrs: Map<u32, (u32, u32)>,
    vars: Map<u32, (u32, u32)>,
    numbers: Map<u32, u32>,
    arrays: Map<u32, (u32, u32)>,
    blocks: Map<u32, u32>,
    decorations: Set<Vec<u32>>,
    members: Set<Vec<u32>>,
    guards: Map<u32, (u32, u32)>,
    loads: Set<u32>,
}
fn named_math(op: u32) -> bool {
    matches!(
        GLOp::from_u32(op),
        Some(
            GLOp::Ceil
                | GLOp::Cos
                | GLOp::Exp2
                | GLOp::FAbs
                | GLOp::FClamp
                | GLOp::Floor
                | GLOp::FMax
                | GLOp::FMin
                | GLOp::FMix
                | GLOp::Fract
                | GLOp::Length
                | GLOp::Pow
                | GLOp::RoundEven
                | GLOp::Sin
                | GLOp::SMax
                | GLOp::SMin
                | GLOp::SmoothStep
                | GLOp::Sqrt
                | GLOp::Step
        )
    )
}
impl Facts {
    fn gather(&mut self, ins: Instruction<'_>) -> Result<()> {
        use Op::*;
        match (ins.op, ins.a) {
            (Capability, [1]) | (MemoryModel, [0, 1]) => (),
            (ExtInstImport, [1, 0x4c534c47, 0x6474732e, 0x3035342e, 0]) => (),
            (ExtInst, [_, _, 1, op, ..]) if named_math(*op) => (),
            (TypeInt, [id, 32, 1]) => {
                self.ints.insert(*id);
            }
            (TypeBool, [id]) => {
                self.bools.insert(*id);
            }
            (TypeFloat, [id, 32]) => {
                self.floats.insert(*id);
            }
            (TypeVector, [_, scalar, 2..=4]) if self.floats.contains(scalar) => (),
            (TypeImage, [id, scalar, dim, 0, 0, 0, 1, format])
                if self.floats.contains(scalar)
                    && *dim == spirv::Dim::Dim2D as u32
                    && *format == spirv::ImageFormat::Unknown as u32 =>
            {
                self.image_types.insert(*id);
            }
            (TypeSampledImage, [id, image]) if self.image_types.contains(image) => {
                self.combined.insert(*id);
            }
            (TypeArray, [id, t, n]) => {
                self.arrays.insert(*id, (*t, *n));
            }
            (TypeStruct, [id, field]) => {
                self.blocks.insert(*id, *field);
            }
            (TypePointer, [id, c, t]) => {
                self.ptrs.insert(*id, (*c, *t));
            }
            (Variable, [t, id, c]) if self.ptrs.get(t).is_some_and(|(class, _)| class == c) => {
                self.vars.insert(*id, (*t, *c));
            }
            (Constant, [t, id, bits]) => {
                if self.ints.contains(t) {
                    self.numbers.insert(*id, *bits);
                } else if self.floats.contains(t) && f32::from_bits(*bits).is_finite() {
                    self.float_bits.insert(*id, *bits);
                } else {
                    return Err("unsupported numeric constant".into());
                }
            }
            (Decorate, a @ [_, tag, ..]) => {
                match (D::from_u32(*tag), a.len()) {
                    (Some(D::Block | D::Flat), 2)
                    | (
                        Some(
                            D::ArrayStride
                            | D::Binding
                            | D::DescriptorSet
                            | D::BuiltIn
                            | D::Location,
                        ),
                        3,
                    ) => (),
                    _ => return Err("unsupported decoration".into()),
                }
                if !self.decorations.insert(a.to_vec()) {
                    return Err("duplicate decoration".into());
                }
            }
            (MemberDecorate, a @ [_, 0, tag, ..]) => {
                if !matches!(
                    (D::from_u32(*tag), a.len()),
                    (Some(D::NonWritable), 3) | (Some(D::Offset), 4)
                ) || !self.members.insert(a.to_vec())
                {
                    return Err("unsupported member decoration".into());
                }
            }
            (
                EntryPoint
                | ExecutionMode
                | TypeVoid
                | TypeFunction
                | ConstantTrue
                | ConstantFalse
                | Function
                | FunctionParameter
                | FunctionEnd
                | FunctionCall
                | Label
                | Phi
                | SelectionMerge
                | Branch
                | BranchConditional
                | Return
                | ReturnValue
                | CompositeConstruct
                | CompositeExtract
                | VectorShuffle
                | Dot
                | ConvertFToS
                | ConvertSToF
                | FAdd
                | FDiv
                | FMul
                | FNegate
                | FOrdEqual
                | FOrdGreaterThan
                | FOrdGreaterThanEqual
                | FOrdLessThan
                | FOrdLessThanEqual
                | FOrdNotEqual
                | FSub
                | IAdd
                | IEqual
                | IMul
                | INotEqual
                | ISub
                | LogicalAnd
                | LogicalEqual
                | LogicalNot
                | LogicalNotEqual
                | LogicalOr
                | SGreaterThan
                | SGreaterThanEqual
                | SLessThan
                | SLessThanEqual
                | SNegate
                | ShiftLeftLogical
                | ShiftRightArithmetic
                | ShiftRightLogical
                | BitwiseAnd
                | BitwiseOr
                | BitwiseXor
                | ULessThan
                | Select
                | AccessChain
                | Load
                | Store
                | ImageSampleExplicitLod,
                _,
            ) => (),
            _ => return Err(format!("unmodeled binary operation or shape: {:?}", ins.op)),
        }
        Ok(())
    }
    fn descriptors(&mut self, expected: &[Resource]) -> Result<()> {
        let mut seen = Set::new();
        for (&id, &(ptr, class)) in &self.vars {
            let (_, inner) = self.ptrs[&ptr];
            match Class::from_u32(class) {
                Some(Class::Input | Class::Output) => continue,
                Some(Class::StorageBuffer | Class::UniformConstant) => (),
                _ => return Err("unexpected storage class".into()),
            }
            if !self
                .decorations
                .contains([id, D::DescriptorSet as u32, 0].as_slice())
            {
                return Err("descriptor set mismatch".into());
            }
            let mut slots = self
                .decorations
                .iter()
                .filter_map(|row| match row.as_slice() {
                    [v, kind, slot] if *v == id && *kind == D::Binding as u32 => {
                        Some(*slot as usize)
                    }
                    _ => None,
                });
            let slot = slots.next().ok_or("missing descriptor slot")?;
            if slots.next().is_some() || !seen.insert(slot) {
                return Err("duplicate slot".into());
            }
            self.slots.insert(id, slot);
            match expected.get(slot) {
                Some(Resource::Image)
                    if class == Class::UniformConstant as u32 && self.combined.contains(&inner) => {
                }
                Some(Resource::Words(count)) if class == Class::StorageBuffer as u32 => {
                    let &array = self.blocks.get(&inner).ok_or("not a single-member block")?;
                    let &(integer, len) = self.arrays.get(&array).ok_or("expected array")?;
                    if !self.ints.contains(&integer)
                        || self.numbers.get(&len) != Some(count)
                        || !(1..=16_777_216).contains(count)
                        || !self
                            .decorations
                            .contains([array, D::ArrayStride as u32, 4].as_slice())
                        || !self
                            .decorations
                            .contains([inner, D::Block as u32].as_slice())
                        || !self
                            .members
                            .contains([inner, 0, D::Offset as u32, 0].as_slice())
                        || !self
                            .members
                            .contains([inner, 0, D::NonWritable as u32].as_slice())
                    {
                        return Err(
                            "word block extent, type, stride, offset or write permission".into(),
                        );
                    }
                    self.guards.insert(id, (integer, len));
                }
                _ => return Err("descriptor kind or slot mismatch".into()),
            }
        }
        if seen.len() != expected.len() {
            return Err("incomplete descriptor map".into());
        }
        Ok(())
    }
    fn shift(&self, window: &[Instruction<'_>]) -> Result<()> {
        let [
            Instruction {
                op: Op::BitwiseAnd,
                a: [t, masked, _, limit],
            },
            Instruction {
                a: [out, _, _, count],
                ..
            },
        ] = window
        else {
            return Err("expected masked shift count".into());
        };
        if t != out
            || !self.ints.contains(t)
            || masked != count
            || self.numbers.get(limit) != Some(&31)
        {
            return Err("shift count is not masked to 0..31".into());
        }
        Ok(())
    }
    fn conversion(&self, window: &[Instruction<'_>]) -> Result<()> {
        let [
            Instruction {
                op: Op::FOrdGreaterThanEqual,
                a: [a, ge, x, lo],
            },
            Instruction {
                op: Op::FOrdLessThan,
                a: [b, lt, y, hi],
            },
            Instruction {
                op: Op::LogicalAnd,
                a: [c, ok, lower, upper],
            },
            Instruction {
                op: Op::Select,
                a: [f, safe, test, v, zero],
            },
            Instruction {
                op: Op::ConvertFToS,
                a: [t, _, value],
            },
        ] = window
        else {
            return Err("missing range check before signed conversion".into());
        };
        if !self.bools.contains(a)
            || a != b
            || a != c
            || x != y
            || x != v
            || ge != lower
            || lt != upper
            || self.float_bits.get(lo) != Some(&0xcf000000)
            || self.float_bits.get(hi) != Some(&0x4f000000)
            || !self.floats.contains(f)
            || ok != test
            || self.float_bits.get(zero) != Some(&0)
            || safe != value
            || !self.ints.contains(t)
        {
            return Err("float conversion lacks its own signed i32 guard".into());
        }
        Ok(())
    }
    fn sample(&self, window: &[Instruction<'_>]) -> Result<()> {
        let [
            Instruction {
                op: Op::Load,
                a: [ty, sampler, descriptor],
            },
            Instruction {
                op: Op::ImageSampleExplicitLod,
                a: [_, _, used, _, flags, _],
            },
        ] = window
        else {
            return Err("expected direct combined sampler and explicit LOD".into());
        };
        if sampler != used
            || !self.combined.contains(ty)
            || !matches!(self.vars.get(descriptor),Some((_,c)) if *c==Class::UniformConstant as u32)
            || *flags != spirv::ImageOperands::LOD.bits()
        {
            return Err("unsupported image sample".into());
        }
        Ok(())
    }
    fn access(&mut self, window: &[Instruction<'_>]) -> Result<()> {
        let [
            Instruction {
                op: Op::ULessThan,
                a: [flag, ok, index, bound],
            },
            Instruction {
                op: Op::Select,
                a: [word, chosen, test, actual, zero],
            },
            Instruction {
                op: Op::AccessChain,
                a: [ptr, addr, base, member, offset],
            },
            Instruction {
                op: Op::Load,
                a: [integer, read, from],
            },
            Instruction {
                op: Op::Select,
                a: [out, _, condition, value, otherwise],
            },
        ] = window
        else {
            return Err("missing guarded word load".into());
        };
        // For every bit pattern of the unsigned index, the selected index is
        // either < length or zero. All lengths are strictly positive. A
        // negative signed index maps to the upper half of the unsigned range.
        if self.guards.get(base) != Some(&(*word, *bound))
            || !self.bools.contains(flag)
            || self.ptrs.get(ptr) != Some(&(Class::StorageBuffer as u32, *word))
            || self.numbers.get(zero) != Some(&0)
            || member != zero
            || otherwise != zero
            || ok != test
            || ok != condition
            || index != actual
            || chosen != offset
            || addr != from
            || word != integer
            || word != out
            || read != value
            || !self.loads.insert(*addr)
        {
            return Err("storage address is not guarded by its own array bound".into());
        }
        Ok(())
    }
}
/// Check all storage operations of a validated SPIR-V module against the
/// actual linked descriptor extents. This is a bounded access proof under
/// SPIR-V semantics, not an assertion about sampling results or hardware.
pub fn check_storage(words: &[u32], expected: &[Resource]) -> Result<Report> {
    analyze(words, expected, None)
}

/// Recompute per-stage access from the final call graph and compare it to
/// the dependency sets consumed by the device linker.
pub fn check_module(words: &[u32], bindings: &[Binding], entries: &[Entry]) -> Result<Report> {
    let expected = bindings.iter().map(|b| b.resource).collect::<Vec<_>>();
    analyze(words, &expected, Some((bindings, entries)))
}
fn analyze(
    words: &[u32],
    expected: &[Resource],
    stages: Option<(&[Binding], &[Entry])>,
) -> Result<Report> {
    let list = decode(words)?;
    let mut facts = Facts::default();
    for &ins in &list {
        facts.gather(ins)?;
    }
    facts.descriptors(expected)?;
    if let Some((bindings, entries)) = stages {
        stages::interfaces(&list, &facts, bindings, entries)?;
    }
    let mut samples = 0;
    let mut shifts = 0;
    let mut guarded_conversions = 0;
    for (i, ins) in list.iter().enumerate() {
        match (ins.op, ins.a) {
            (Op::AccessChain, _) => {
                let start = i.checked_sub(2).ok_or("missing bound")?;
                facts.access(list.get(start..i + 3).ok_or("short storage sequence")?)?;
            }
            (Op::Load, [_, _, ptr])
                if facts.loads.contains(ptr)
                    || matches!(facts.vars.get(ptr),Some((_,c)) if *c==Class::Input as u32||*c==Class::UniformConstant as u32) =>
                {}
            (Op::Store, [ptr, _]) if matches!(facts.vars.get(ptr),Some((_,c)) if *c==Class::Output as u32) =>
                {}
            (Op::Load | Op::Store, _) => return Err("unmodeled memory reference".into()),
            (Op::ImageSampleExplicitLod, _) => {
                facts.sample(&list[i.saturating_sub(1)..=i])?;
                samples += 1;
            }
            (Op::ShiftRightLogical | Op::ShiftRightArithmetic | Op::ShiftLeftLogical, _) => {
                facts.shift(&list[i.saturating_sub(1)..=i])?;
                shifts += 1;
            }
            (Op::ConvertFToS, _) => {
                facts.conversion(&list[i.saturating_sub(4)..=i])?;
                guarded_conversions += 1;
            }
            _ => (),
        }
    }
    Ok(Report {
        descriptors: expected.len(),
        word_accesses: facts.loads.len(),
        samples,
        shifts,
        guarded_conversions,
    })
}
