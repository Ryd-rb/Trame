//! Independent decoder for the compute storage and command ABI. As with the
//! graphics audit, spirv-val must establish typing, dominance and unique IDs.
//! Accept neither arbitrary pointer operations nor unbounded indirect stores.
use super::{Entry, Layout, Result};
use spirv::{Decoration as D, Op, StorageClass as C};
use std::collections::{BTreeMap as Map, BTreeSet as Set};

#[derive(Default)]
struct Facts {
    numbers: Map<u32, u32>,
    arrays: Map<u32, (u32, u32)>,
    structures: Map<u32, u32>,
    pointers: Map<u32, (u32, u32)>,
    vars: Map<u32, (u32, u32)>,
    dec: Set<Vec<u32>>,
    members: Set<Vec<u32>>,
    slot: Map<u32, usize>,
    guards: Map<u32, (Op, u32, u32)>,
    selects: Map<u32, (u32, u32, u32)>,
    targets: Map<u32, (usize, u32)>,
    signed: Set<u32>,
}
impl Facts {
    fn constant(&self, id: u32) -> Result<u32> {
        self.numbers
            .get(&id)
            .copied()
            .ok_or("expected constant".into())
    }
    fn guarded(&self, id: u32, op: Op, limit: u32) -> bool {
        let Some(&(test, n, z)) = self.selects.get(&id) else {
            return false;
        };
        matches!(self.guards.get(&test),Some(&(kind,x,b)) if kind==op && x==n && self.constant(b)==Ok(limit) && self.constant(z)==Ok(0))
    }
    fn store(&self, dst: u32, value: u32, atomic: bool, l: &Layout, e: &Entry) -> Result<()> {
        if let Some(&(class, _)) = self.vars.get(&dst)
            && !atomic
            && (class == C::Function as u32 || class == C::Private as u32)
        {
            return Ok(());
        }
        let &(slot, index) = self.targets.get(&dst).ok_or("unmodeled compute write")?;
        if slot == usize::MAX {
            return Ok(());
        }
        if let Some(s) = l.storage.get(slot) {
            if s.writable && e.writes.contains(&s.name) {
                return Ok(());
            }
            return Err("write through read-only binding".into());
        }
        let offset = self.constant(index)?;
        if offset == l.private_words() - 1 && atomic {
            return Ok(());
        }
        if !e.single || atomic {
            return Err("invalid command write".into());
        }
        if offset < l.draw_base() {
            let max = l.launches[(offset / 3) as usize].max[(offset % 3) as usize];
            if !self.guarded(value, Op::ULessThanEqual, max) {
                return Err("unbounded dispatch dimension".into());
            }
        } else if e.name != "TrameDraw" || offset >= l.draw_base() + 4 * l.passes {
            return Err("invalid draw argument writer".into());
        } else {
            match (offset - l.draw_base()) % 4 {
                0 if self
                    .constant(value)
                    .is_ok_and(|v| (3..=65535).contains(&v) && v.is_multiple_of(3)) => {}
                1 if self
                    .selects
                    .get(&value)
                    .and_then(|(g, _, _)| self.guards.get(g))
                    .and_then(|(_, _, b)| self.numbers.get(b))
                    .is_some_and(|&n| {
                        n > 0 && n <= 65536 && self.guarded(value, Op::ULessThanEqual, n)
                    }) => {}
                2 | 3 if self.constant(value) == Ok(0) => {}
                _ => return Err("invalid draw record".into()),
            }
        }
        Ok(())
    }
}
/// Check the exact module against independently supplied reflection.
pub fn check(words: &[u32], layout: &Layout, e: &Entry) -> Result<()> {
    layout.check()?;
    let [spirv::MAGIC_NUMBER, 0x00010300, _, bound, 0, tail @ ..] = words else {
        return Err("expected SPIR-V 1.3".into());
    };
    let mut stream = tail;
    if *bound > 1_000_000 || words.len() > 4_194_304 {
        return Err("compute binary bound".into());
    }
    let mut f = Facts::default();
    let mut expected = Map::new();
    for (i, s) in layout.storage.iter().enumerate() {
        if e.reads.contains(&s.name) || e.writes.contains(&s.name) {
            expected.insert(i, (s.words, e.writes.contains(&s.name)));
        }
    }
    let private = layout.storage.len();
    expected.insert(private, (layout.private_words(), true));
    let mut sizes = Map::new();
    let mut main = None;
    let mut local = false;
    let mut shared = false;
    while let Some(&head) = stream.first() {
        let n = (head >> 16) as usize;
        let a = stream.get(1..n).ok_or("invalid instruction size")?;
        stream = &stream[n..];
        let op = Op::from_u32(head & 65535).ok_or("unknown operation")?;
        match (op, a) {
            (Op::EntryPoint, [5, id, tail @ ..]) if main.is_none() => {
                let bytes = tail
                    .iter()
                    .flat_map(|x| x.to_le_bytes())
                    .collect::<Vec<_>>();
                let end = bytes.iter().position(|&b| b == 0).ok_or("entry name")?;
                if &bytes[..end] != e.name.as_bytes() {
                    return Err("wrong kernel name".into());
                }
                main = Some(*id);
            }
            (Op::ExecutionMode, [id, 17, x, y, z])
                if Some(*id) == main && !local && [*x, *y, *z] == e.local =>
            {
                local = true
            }
            (Op::TypeInt, [id, 32, 1]) => {
                f.signed.insert(*id);
            }
            (Op::TypeInt, [_, 64, 1]) => {}
            (Op::Constant, [ty, id, bits]) if f.signed.contains(ty) => {
                f.numbers.insert(*id, *bits);
            }
            (Op::TypePointer, [id, c, ty]) => {
                f.pointers.insert(*id, (*c, *ty));
            }
            (Op::TypeArray, [id, ty, size]) => {
                f.arrays.insert(*id, (*ty, *size));
            }
            (Op::TypeStruct, [id, member]) => {
                f.structures.insert(*id, *member);
            }
            (Op::Decorate, [id, k, slot]) if *k == D::Binding as u32 => {
                f.slot.insert(*id, *slot as usize);
            }
            (Op::Decorate, [_, k, ..])
                if [D::BuiltIn, D::DescriptorSet, D::Block, D::ArrayStride]
                    .iter()
                    .any(|d| *d as u32 == *k) =>
            {
                f.dec.insert(a.to_vec());
            }
            (Op::MemberDecorate, [_, 0, k, ..])
                if *k == D::Offset as u32 || *k == D::NonWritable as u32 =>
            {
                f.members.insert(a.to_vec());
            }
            (Op::Variable, [ptr, var, class]) => {
                let &(c, ty) = f.pointers.get(ptr).ok_or("invalid variable type")?;
                if c != *class {
                    return Err("storage mismatch".into());
                }
                f.vars.insert(*var, (c, ty));
                let (array, slot, len) = if c == C::StorageBuffer as u32 {
                    let slot = *f.slot.get(var).ok_or("storage slot")?;
                    let (len, writable) = expected
                        .remove(&slot)
                        .ok_or("unexpected or repeated descriptor")?;
                    let &array = f.structures.get(&ty).ok_or("storage block")?;
                    if !f.dec.contains(&vec![*var, D::DescriptorSet as u32, 0])
                        || !f.dec.contains(&vec![ty, D::Block as u32])
                        || !f.dec.contains(&vec![array, D::ArrayStride as u32, 4])
                        || !f.members.contains(&vec![ty, 0, D::Offset as u32, 0])
                        || f.members.contains(&vec![ty, 0, D::NonWritable as u32]) == writable
                    {
                        return Err("bad storage layout or permissions".into());
                    }
                    (array, slot, len)
                } else if c == C::Workgroup as u32 && !shared && e.shared_words > 0 {
                    shared = true;
                    (ty, usize::MAX, e.shared_words)
                } else if c == C::Input as u32 || c == C::Private as u32 || c == C::Function as u32
                {
                    continue;
                } else {
                    return Err("unexpected variable class".into());
                };
                let &(element, extent) = f.arrays.get(&array).ok_or("storage array")?;
                if !f.signed.contains(&element) || f.constant(extent)? != len {
                    return Err("storage extent".into());
                }
                sizes.insert(*var, (slot, len));
            }
            (Op::ULessThan | Op::ULessThanEqual, [_, id, x, y]) => {
                f.guards.insert(*id, (op, *x, *y));
            }
            (Op::Select, [_, id, p, x, y]) => {
                f.selects.insert(*id, (*p, *x, *y));
            }
            (Op::AccessChain, [_, id, var, indices @ ..]) => {
                let &(slot, len) = sizes.get(var).ok_or("non-storage address")?;
                let index = match indices {
                    [i] if slot == usize::MAX => *i,
                    [z, i] if slot != usize::MAX && f.constant(*z)? == 0 => *i,
                    _ => return Err("storage rank".into()),
                };
                if slot == private {
                    if f.constant(index)? >= len {
                        return Err("private command index".into());
                    }
                } else if !f.guarded(index, Op::ULessThan, len) {
                    return Err("unchecked storage index".into());
                }
                f.targets.insert(*id, (slot, index));
            }
            (Op::Store, [ptr, value]) => f.store(*ptr, *value, false, layout, e)?,
            (Op::Load, [_, _, ptr])
                if f.targets.get(ptr).is_some_and(|(slot, _)| *slot != private)
                    || f.vars.get(ptr).is_some_and(|(c, _)| {
                        *c == C::Input as u32 || *c == C::Private as u32 || *c == C::Function as u32
                    }) => {}
            (
                Op::AtomicOr
                | Op::AtomicAnd
                | Op::AtomicXor
                | Op::AtomicSMin
                | Op::AtomicSMax
                | Op::AtomicIAdd,
                [_, _, p, scope, sem, x],
            ) => {
                let &(slot, _) = f.targets.get(p).ok_or("atomic address")?;
                if f.constant(*scope)? != if slot == usize::MAX { 2 } else { 1 }
                    || f.constant(*sem)? != 0
                    || slot == private && op != Op::AtomicOr
                {
                    return Err("atomic scope or operation".into());
                }
                f.store(*p, *x, true, layout, e)?;
            }
            (Op::ControlBarrier, [exec, mem, sem])
                if f.constant(*exec)? == 2
                    && f.constant(*mem)? == 2
                    && f.constant(*sem)? == 0x148 => {}
            (
                Op::ShiftLeftLogical | Op::ShiftRightLogical | Op::ShiftRightArithmetic,
                [_, _, _, n],
            ) if f.guarded(*n, Op::ULessThanEqual, 31) => {}
            (Op::ExtInst, [_, _, _, 73, _]) => {}
            (
                Op::Capability
                | Op::ExtInstImport
                | Op::MemoryModel
                | Op::TypeVoid
                | Op::TypeBool
                | Op::TypeVector
                | Op::TypeFunction
                | Op::ConstantTrue
                | Op::ConstantFalse
                | Op::Function
                | Op::FunctionParameter
                | Op::FunctionEnd
                | Op::FunctionCall
                | Op::Label
                | Op::CompositeExtract
                | Op::BitCount
                | Op::SNegate
                | Op::Not
                | Op::LogicalNot
                | Op::IEqual
                | Op::INotEqual
                | Op::SLessThan
                | Op::SLessThanEqual
                | Op::SGreaterThan
                | Op::SGreaterThanEqual
                | Op::SConvert
                | Op::IAdd
                | Op::ISub
                | Op::IMul
                | Op::SDiv
                | Op::SRem
                | Op::BitwiseAnd
                | Op::BitwiseOr
                | Op::BitwiseXor
                | Op::LogicalAnd
                | Op::LogicalOr
                | Op::LogicalEqual
                | Op::LogicalNotEqual
                | Op::Phi
                | Op::SelectionMerge
                | Op::LoopMerge
                | Op::Branch
                | Op::BranchConditional
                | Op::Return
                | Op::ReturnValue
                | Op::Unreachable,
                _,
            ) => {}
            _ => return Err(format!("invalid or unsupported compute instruction {op:?}")),
        }
    }
    if !expected.is_empty() || main.is_none() || !local || shared != (e.shared_words != 0) {
        return Err("missing compute interface".into());
    }
    Ok(())
}
