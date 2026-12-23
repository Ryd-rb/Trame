use super::*;
use spirv::{AddressingModel, Capability, ExecutionMode, ExecutionModel, MemoryModel};

pub(super) const VOID: u32 = 1;
pub(super) const I32: u32 = 2;
pub(super) const BOOL: u32 = 3;
pub(super) const VEC: u32 = 4;
pub(super) const MATH: u32 = 5;
pub(super) const I64: u32 = 6;
pub(super) const SHARED: u32 = u32::MAX;

#[derive(Default)]
pub(super) struct Binary {
    next: u32,
    globals: Vec<u32>,
    annotations: Vec<u32>,
    pub functions: Vec<u32>,
    constants: Map<(u32, u32), u32>,
    signatures: Map<Vec<u32>, u32>,
    pointers: Map<(Class, u32), u32>,
    inputs: Map<BuiltIn, u32>,
    pub int64: bool,
}
impl Binary {
    fn new() -> Self {
        let mut b = Self {
            next: 7,
            ..Default::default()
        };
        b.globals.put(Op::TypeVoid, &[VOID]);
        b.globals.put(Op::TypeInt, &[I32, 32, 1]);
        b.globals.put(Op::TypeBool, &[BOOL]);
        b.globals.put(Op::TypeVector, &[VEC, I32, 3]);
        b
    }
    pub fn wide(&mut self) {
        if !self.int64 {
            self.globals.put(Op::TypeInt, &[I64, 64, 1]);
            self.int64 = true;
        }
    }
    pub fn id(&mut self) -> u32 {
        let id = self.next;
        self.next += 1;
        id
    }
    pub fn int(&mut self, value: u32) -> u32 {
        if let Some(&v) = self.constants.get(&(I32, value)) {
            return v;
        }
        let id = self.id();
        self.globals.put(Op::Constant, &[I32, id, value]);
        self.constants.insert((I32, value), id);
        id
    }
    pub fn boolean(&mut self, value: bool) -> u32 {
        let k = (BOOL, value as u32);
        if let Some(&v) = self.constants.get(&k) {
            return v;
        }
        let id = self.id();
        self.globals.put(
            if value {
                Op::ConstantTrue
            } else {
                Op::ConstantFalse
            },
            &[BOOL, id],
        );
        self.constants.insert(k, id);
        id
    }
    pub fn ptr(&mut self, class: Class, ty: u32) -> u32 {
        if let Some(&p) = self.pointers.get(&(class, ty)) {
            return p;
        }
        let p = self.id();
        self.globals.put(Op::TypePointer, &[p, class as u32, ty]);
        self.pointers.insert((class, ty), p);
        p
    }
    fn global(&mut self, class: Class, ty: u32) -> u32 {
        let ptr = self.ptr(class, ty);
        let id = self.id();
        self.globals.put(Op::Variable, &[ptr, id, class as u32]);
        id
    }
    fn storage(&mut self, slot: u32, words: u32, writable: bool) -> u32 {
        let len = self.int(words);
        let array = self.id();
        self.globals.put(Op::TypeArray, &[array, I32, len]);
        if slot == SHARED {
            return self.global(Class::Workgroup, array);
        }
        let record = self.id();
        self.globals.put(Op::TypeStruct, &[record, array]);
        self.annotations
            .put(Op::Decorate, &[array, Dec::ArrayStride as u32, 4]);
        self.annotations
            .put(Op::Decorate, &[record, Dec::Block as u32]);
        self.annotations
            .put(Op::MemberDecorate, &[record, 0, Dec::Offset as u32, 0]);
        if !writable {
            self.annotations
                .put(Op::MemberDecorate, &[record, 0, Dec::NonWritable as u32]);
        }
        let id = self.global(Class::StorageBuffer, record);
        self.annotations
            .put(Op::Decorate, &[id, Dec::DescriptorSet as u32, 0]);
        self.annotations
            .put(Op::Decorate, &[id, Dec::Binding as u32, slot]);
        id
    }
    pub fn input(&mut self, kind: BuiltIn) -> u32 {
        if let Some(&id) = self.inputs.get(&kind) {
            return id;
        }
        let id = self.global(Class::Input, VEC);
        self.annotations
            .put(Op::Decorate, &[id, Dec::BuiltIn as u32, kind as u32]);
        self.inputs.insert(kind, id);
        id
    }
    fn signature(&mut self, result: Ty, params: &[Ty]) -> u32 {
        let mut types = vec![result.id()];
        types.extend(params.iter().map(|t| t.id()));
        if let Some(&id) = self.signatures.get(&types) {
            return id;
        }
        let id = self.id();
        self.globals
            .put(Op::TypeFunction, &[&[id][..], &types].concat());
        self.signatures.insert(types, id);
        id
    }
    fn finish(self, main: u32, e: &Entry) -> Vec<u32> {
        let mut w = vec![spirv::MAGIC_NUMBER, 0x00010300, 0, self.next, 0];
        w.put(Op::Capability, &[Capability::Shader as u32]);
        if self.int64 {
            w.put(Op::Capability, &[Capability::Int64 as u32]);
        }
        w.put(
            Op::ExtInstImport,
            &[&[MATH][..], &string("GLSL.std.450")].concat(),
        );
        w.put(
            Op::MemoryModel,
            &[AddressingModel::Logical as u32, MemoryModel::GLSL450 as u32],
        );
        let mut entry = vec![ExecutionModel::GLCompute as u32, main];
        entry.extend(string(&e.name));
        entry.extend(self.inputs.values());
        w.put(Op::EntryPoint, &entry);
        w.put(
            Op::ExecutionMode,
            &[
                main,
                ExecutionMode::LocalSize as u32,
                e.local[0],
                e.local[1],
                e.local[2],
            ],
        );
        w.extend(self.annotations);
        w.extend(self.globals);
        w.extend(self.functions);
        w
    }
}

#[derive(Clone, Copy)]
pub(super) struct Resource {
    pub var: u32,
    pub words: u32,
    pub ty: Ty,
}
pub(super) struct Builder<'a> {
    pub program: &'a Program,
    pub layout: &'a Layout,
    pub entry: &'a Entry,
    pub bin: Binary,
    pub code: Vec<u32>,
    pub locals: Vec<u32>,
    pub pending: Vec<(usize, Vec<u32>, u32)>,
    pub buffers: Map<u32, Resource>,
    pub names: Map<String, Term>,
    pub producers: Set<String>,
    instances: Map<(usize, Vec<u32>), u32>,
    pub fuel: u32,
    pub current: usize,
    pub is_entry: bool,
    pub returned: bool,
}
impl<'a> Builder<'a> {
    pub fn new(program: &'a Program, layout: &'a Layout, entry: &'a Entry) -> Result<Self> {
        let mut bin = Binary::new();
        let mut buffers = Map::new();
        let mut names = Map::new();
        for (access, items) in [(Ty::View, &entry.reads), (Ty::Buf, &entry.writes)] {
            for n in items {
                let (i, s) = layout
                    .storage
                    .iter()
                    .enumerate()
                    .find(|(_, s)| s.name == *n)
                    .ok_or_else(|| format!("unknown binding {n}"))?;
                let slot = i as u32;
                if buffers.contains_key(&slot)
                    || (access == Ty::Buf && !s.writable)
                    || program.constants.contains_key(n)
                {
                    return Err(format!("invalid or aliased binding {n}"));
                }
                let var = bin.storage(slot, s.words, access == Ty::Buf);
                buffers.insert(
                    slot,
                    Resource {
                        var,
                        words: s.words,
                        ty: access,
                    },
                );
                names.insert(
                    n.clone(),
                    Term {
                        ty: access,
                        id: slot,
                    },
                );
            }
        }
        let private = layout.storage.len() as u32;
        let size = layout.private_words();
        let var = bin.storage(private, size, true);
        buffers.insert(
            private,
            Resource {
                var,
                words: size,
                ty: Ty::Buf,
            },
        );
        if entry.shared_words != 0 {
            let var = bin.storage(SHARED, entry.shared_words, true);
            buffers.insert(
                SHARED,
                Resource {
                    var,
                    words: entry.shared_words,
                    ty: Ty::Buf,
                },
            );
            names.insert(
                "shared".into(),
                Term {
                    ty: Ty::Buf,
                    id: SHARED,
                },
            );
        }
        let fuel = bin.global(Class::Private, I32);
        Ok(Self {
            program,
            layout,
            entry,
            bin,
            buffers,
            names,
            fuel,
            code: vec![],
            locals: vec![],
            pending: vec![],
            instances: Map::new(),
            producers: Set::new(),
            current: 0,
            is_entry: false,
            returned: false,
        })
    }
    pub fn request(&mut self, index: usize, slots: Vec<u32>) -> Result<u32> {
        let key = (index, slots);
        if let Some(&id) = self.instances.get(&key) {
            return Ok(id);
        }
        if self.instances.len() >= 1024 {
            return Err("compute specialization limit".into());
        }
        let id = self.bin.id();
        self.pending.push((index, key.1.clone(), id));
        self.instances.insert(key, id);
        Ok(id)
    }
    pub fn start(&mut self, id: u32, result: Ty, types: &[Ty]) -> Result<Vec<u32>> {
        let sig = self.bin.signature(result, types);
        self.bin
            .functions
            .put(Op::Function, &[result.id(), id, 0, sig]);
        let mut params = vec![];
        for t in types {
            let p = self.bin.id();
            self.bin.functions.put(Op::FunctionParameter, &[t.id(), p]);
            params.push(p);
        }
        let label = self.bin.id();
        self.bin.functions.put(Op::Label, &[label]);
        Ok(params)
    }
    pub fn end(&mut self) {
        self.bin.functions.append(&mut self.locals);
        self.bin.functions.append(&mut self.code);
        self.bin.functions.put(Op::FunctionEnd, &[]);
    }
    pub fn finish(self, main: u32) -> Result<Module> {
        let int64 = self.bin.int64;
        let words = self.bin.finish(main, self.entry);
        audit::check(&words, self.layout, self.entry)?;
        Ok(Module {
            words,
            int64,
            producers: self.producers,
        })
    }
    pub fn op(&mut self, op: Op, ty: u32, operands: &[u32]) -> u32 {
        let id = self.bin.id();
        self.code
            .push(((operands.len() as u32 + 3) << 16) | op as u32);
        self.code.extend([ty, id]);
        self.code.extend(operands);
        id
    }
    pub fn load(&mut self, ty: u32, ptr: u32) -> u32 {
        self.op(Op::Load, ty, &[ptr])
    }
    pub fn store(&mut self, ptr: u32, value: u32) {
        self.code.put(Op::Store, &[ptr, value])
    }
    pub fn variable(&mut self, ty: u32, init: u32) -> u32 {
        let p = self.bin.ptr(Class::Function, ty);
        let id = self.bin.id();
        self.locals
            .put(Op::Variable, &[p, id, Class::Function as u32]);
        self.store(id, init);
        id
    }
    pub fn label(&mut self, id: u32) {
        self.code.put(Op::Label, &[id]);
    }
    pub fn jump(&mut self, id: u32) {
        self.code.put(Op::Branch, &[id]);
    }
    pub fn branch(&mut self, test: u32, yes: u32, no: u32) {
        self.code.put(Op::BranchConditional, &[test, yes, no])
    }
    pub fn arms(&mut self, test: u32, yes: u32, no: u32, end: u32) {
        self.code.put(Op::SelectionMerge, &[end, 0]);
        self.branch(test, yes, no);
    }
    pub fn address(&mut self, slot: u32, index: u32) -> u32 {
        let var = self.buffers[&slot].var;
        if slot == SHARED {
            let ptr = self.bin.ptr(Class::Workgroup, I32);
            self.op(Op::AccessChain, ptr, &[var, index])
        } else {
            let ptr = self.bin.ptr(Class::StorageBuffer, I32);
            let zero = self.bin.int(0);
            self.op(Op::AccessChain, ptr, &[var, zero, index])
        }
    }
    pub fn args(&mut self, offset: u32, values: &[u32]) {
        for (i, &v) in values.iter().enumerate() {
            let at = self.bin.int(offset + i as u32);
            let p = self.address(self.layout.storage.len() as u32, at);
            self.store(p, v);
        }
    }
    pub fn fault(&mut self, valid: u32, bit: u32) {
        let bad = self.bin.id();
        let done = self.bin.id();
        self.arms(valid, done, bad, done);
        self.label(bad);
        let idx = self.bin.int(self.layout.private_words() - 1);
        let ptr = self.address(self.layout.storage.len() as u32, idx);
        let scope = self.bin.int(1);
        let semantics = self.bin.int(0);
        let mask = self.bin.int(bit);
        self.op(Op::AtomicOr, I32, &[ptr, scope, semantics, mask]);
        self.jump(done);
        self.label(done);
    }
    pub fn bound(&mut self, x: u32, maximum: u32, bit: u32) -> u32 {
        let max = self.bin.int(maximum);
        let valid = self.op(Op::ULessThanEqual, BOOL, &[x, max]);
        self.fault(valid, bit);
        let zero = self.bin.int(0);
        self.op(Op::Select, I32, &[valid, x, zero])
    }
}
