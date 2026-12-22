use super::*;
use spirv::{AddressingModel, Capability, Dim, ImageFormat, MemoryModel};

pub(super) trait Instructions {
    fn put(&mut self, op: Op, args: &[u32]);
}
impl Instructions for Vec<u32> {
    fn put(&mut self, op: Op, args: &[u32]) {
        self.push(((args.len() + 1) as u32) << 16 | op as u32);
        self.extend_from_slice(args);
    }
}
pub(super) fn string(s: &str) -> Vec<u32> {
    let mut bytes = s.as_bytes().to_vec();
    bytes.resize((s.len() + 1).next_multiple_of(4), 0);
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect()
}

#[derive(Default)]
pub(super) struct Binary {
    pub next: u32,
    pub math: u32,
    pub code: Vec<u32>,
    pub entry: Vec<u32>,
    pub modes: Vec<u32>,
    annotations: Vec<u32>,
    globals: Vec<u32>,
    functions: Map<Vec<u32>, u32>,
    types: Map<Ty, u32>,
    ptrs: Map<(u32, u32), u32>,
    literals: Map<(Ty, u32), Term>,
}
impl Binary {
    pub fn new() -> Self {
        Self {
            next: 2,
            math: 1,
            ..Self::default()
        }
    }
    pub fn id(&mut self) -> u32 {
        let i = self.next;
        self.next += 1;
        i
    }
    pub fn ty(&mut self, t: Ty) -> u32 {
        if let Some(&v) = self.types.get(&t) {
            return v;
        }
        let v = self.id();
        match t {
            Ty::Void => self.globals.put(Op::TypeVoid, &[v]),
            Ty::Bool => self.globals.put(Op::TypeBool, &[v]),
            Ty::Int => self.globals.put(Op::TypeInt, &[v, 32, 1]),
            Ty::Float => self.globals.put(Op::TypeFloat, &[v, 32]),
            Ty::V2 | Ty::V3 | Ty::V4 => {
                let f = self.ty(Ty::Float);
                self.globals.put(Op::TypeVector, &[v, f, t.lanes() as u32]);
            }
            Ty::Sampled => {
                let f = self.ty(Ty::Float);
                let image = self.id();
                self.globals.put(
                    Op::TypeImage,
                    &[
                        image,
                        f,
                        Dim::Dim2D as u32,
                        0,
                        0,
                        0,
                        1,
                        ImageFormat::Unknown as u32,
                    ],
                );
                self.globals.put(Op::TypeSampledImage, &[v, image]);
            }
        }
        self.types.insert(t, v);
        v
    }
    pub fn signature(&mut self, result: Ty, params: &[Ty]) -> u32 {
        let mut types = vec![self.ty(result)];
        for &p in params {
            types.push(self.ty(p));
        }
        if let Some(&n) = self.functions.get(&types) {
            return n;
        }
        let n = self.id();
        self.globals
            .put(Op::TypeFunction, &[&[n][..], &types].concat());
        self.functions.insert(types, n);
        n
    }
    pub fn ptr(&mut self, class: Class, to: u32) -> u32 {
        let key = (class as u32, to);
        if let Some(&id) = self.ptrs.get(&key) {
            return id;
        }
        let id = self.id();
        self.globals.put(Op::TypePointer, &[id, class as u32, to]);
        self.ptrs.insert(key, id);
        id
    }
    pub fn constant(&mut self, ty: Ty, bits: u32) -> Term {
        if let Some(&t) = self.literals.get(&(ty, bits)) {
            return t;
        }
        let t = self.ty(ty);
        let id = self.id();
        if ty == Ty::Bool {
            self.globals.put(
                if bits == 0 {
                    Op::ConstantFalse
                } else {
                    Op::ConstantTrue
                },
                &[t, id],
            );
        } else {
            self.globals.put(Op::Constant, &[t, id, bits]);
        }
        let out = Term { ty, id };
        self.literals.insert((ty, bits), out);
        out
    }
    fn global(&mut self, class: Class, ty: u32) -> u32 {
        let ptr = self.ptr(class, ty);
        let id = self.id();
        self.globals.put(Op::Variable, &[ptr, id, class as u32]);
        id
    }
    pub fn binding(&mut self, slot: u32, resource: Resource) -> u32 {
        let id = match resource {
            Resource::Image => {
                let ty = self.ty(Ty::Sampled);
                self.global(Class::UniformConstant, ty)
            }
            Resource::Words(size) => {
                let array = self.id();
                let word = self.ty(Ty::Int);
                let len = self.constant(Ty::Int, size).id;
                self.globals.put(Op::TypeArray, &[array, word, len]);
                self.annotations
                    .put(Op::Decorate, &[array, Dec::ArrayStride as u32, 4]);
                let record = self.id();
                self.globals.put(Op::TypeStruct, &[record, array]);
                self.annotations
                    .put(Op::Decorate, &[record, Dec::Block as u32]);
                self.annotations
                    .put(Op::MemberDecorate, &[record, 0, Dec::Offset as u32, 0]);
                self.annotations
                    .put(Op::MemberDecorate, &[record, 0, Dec::NonWritable as u32]);
                self.global(Class::StorageBuffer, record)
            }
        };
        self.annotations
            .put(Op::Decorate, &[id, Dec::DescriptorSet as u32, 0]);
        self.annotations
            .put(Op::Decorate, &[id, Dec::Binding as u32, slot]);
        id
    }
    pub fn port(&mut self, class: Class, ty: Ty, semantic: Option<Built>, flat: bool) -> u32 {
        let t = self.ty(ty);
        let id = self.global(class, t);
        let (key, value) = match semantic {
            Some(b) => (Dec::BuiltIn, b as u32),
            None => (Dec::Location, 0),
        };
        self.annotations.put(Op::Decorate, &[id, key as u32, value]);
        if flat {
            self.annotations.put(Op::Decorate, &[id, Dec::Flat as u32]);
        }
        id
    }
    pub fn finish(self) -> Vec<u32> {
        // SPIR-V 1.3, tool identifier zero, exact exclusive ID bound.
        let mut module = vec![spirv::MAGIC_NUMBER, 0x00010300, 0, self.next, 0];
        module.put(Op::Capability, &[Capability::Shader as u32]);
        module.put(
            Op::ExtInstImport,
            &[&[self.math][..], &string("GLSL.std.450")].concat(),
        );
        module.put(
            Op::MemoryModel,
            &[AddressingModel::Logical as u32, MemoryModel::GLSL450 as u32],
        );
        for section in [
            self.entry,
            self.modes,
            self.annotations,
            self.globals,
            self.code,
        ] {
            module.extend(section);
        }
        module
    }
}
