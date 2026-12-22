//! Resolve every operand to a frame slot or to its exact 128-bit
//! representation. Layout assigns each source site a positive byte span.
//! Fix all PC-relative edges only after every span has a final position.
use super::{Int, Result, Type, hash, invariant, pack::Encoder, type_code, unknown};
use num_traits::ToPrimitive;
use std::collections::BTreeMap;
use trame_systems_ir_provisional::ir::{Binding, Decl, Edge, Module, Op, Term, Value};
use trame_wire::compact::{self, value};

pub type Branch = fn(Option<u8>, i32) -> std::result::Result<Vec<u8>, String>;
pub type Origins = BTreeMap<String, (String, String)>;
pub type Name = [String; 3];
pub fn wrapper(name: &Name) -> bool {
    name[0] == "host" && name[1] == "host" && matches!(name[2].as_str(), "entry" | "fuel")
}
pub const LOCAL: usize = 48;
pub const STAGE: usize = 4096;
pub const ARITY: usize = 16;
pub const WIDTH: usize = 16;
pub const OPS: [&str; 25] = [
    "add", "sub", "mul", "addw", "subw", "mulw", "div", "rem", "and", "or", "xor", "inv", "shl",
    "lsr", "eq", "lt", "le", "asr", "cast", "bits", "select", "off", "pos", "load", "store",
];

#[derive(Clone, Debug)]
pub struct Site {
    pub name: Name,
    pub start: usize,
    pub end: usize,
}
pub struct Image {
    pub(crate) code: Vec<u8>,
    pub(crate) sites: Vec<Site>,
    pub(crate) inputs: Vec<Type>,
    pub(crate) outputs: Vec<Type>,
    pub(crate) source: String,
}
impl Image {
    pub fn bytes(&self) -> &[u8] {
        &self.code
    }
    pub fn sites(&self) -> &[Site] {
        &self.sites
    }
    pub fn manifest(&self) -> Result<Vec<u8>> {
        let rows: Vec<_> = self
            .sites
            .iter()
            .map(|s| value!([s.name[0], s.name[1], s.name[2], s.start, s.end]))
            .collect();
        compact::to_vec(&value!({"abi":"rivo.sys-x64/1","base":"0000000000010000",
            "code":hash(&self.code),"entry":0,"format":"rivo.sys-image/1",
            "sites":rows,"source":self.source}))
        .map_err(|_| unknown("sys.size", "image manifest"))
    }
}
enum Target {
    Entry(String),
    Block(usize, String),
    Address(usize),
    Next,
    Fuel,
    End,
}
#[derive(Clone, Copy)]
enum Kind {
    Call,
    Jump,
    IfZero,
}
struct Patch {
    at: usize,
    after: usize,
    kind: Kind,
    target: Target,
}

type Env = BTreeMap<String, (usize, u8)>;
fn bind(env: &mut Env, fields: &[Binding]) -> Result<()> {
    for (name, t) in fields {
        if env.len() >= 240 {
            return Err(unknown("sys.locals", "more than 240 locals in a block"));
        }
        let entry = (LOCAL + WIDTH * env.len(), type_code(t)?);
        if env.insert(name.clone(), entry).is_some() {
            return Err(invariant());
        }
    }
    Ok(())
}
fn arity(n: usize) -> Result<u8> {
    if n > ARITY {
        return Err(unknown("sys.arity", "too many staged values"));
    }
    Ok(n as u8)
}

struct Builder<'a> {
    code: Vec<u8>,
    sites: Vec<Site>,
    fixups: Vec<Patch>,
    entries: BTreeMap<String, usize>,
    blocks: BTreeMap<(usize, String), usize>,
    guest: Encoder<'a>,
    branch: Branch,
}
impl Builder<'_> {
    fn instr(&mut self, tag: u8, operand: u64) -> Result<()> {
        self.guest.put(&mut self.code, tag, 0, 0, operand)
    }
    fn jump(&mut self, kind: Kind, target: Target) -> usize {
        let at = self.code.len();
        let size = if matches!(kind, Kind::IfZero) { 6 } else { 5 };
        let after = at + size;
        self.code.resize(after, 0);
        let i = self.fixups.len();
        self.fixups.push(Patch {
            at,
            after,
            kind,
            target,
        });
        i
    }
    fn finish(&mut self, name: Name) -> Result<()> {
        if self.code.len() > compact::LIMIT || self.sites.len() >= 16386 {
            return Err(unknown(
                "sys.size",
                "image exceeds 4 MiB or 16384 source sites",
            ));
        }
        let start = self.sites.last().map_or(0, |s| s.end);
        if start >= self.code.len() {
            return Err(invariant());
        }
        self.sites.push(Site {
            name,
            start,
            end: self.code.len(),
        });
        Ok(())
    }
    fn guard(&mut self) -> Result<()> {
        self.instr(132, 0)?;
        self.jump(Kind::IfZero, Target::Fuel);
        Ok(())
    }
    fn arguments(&mut self, env: &Env, args: &[Value]) -> Result<u8> {
        arity(args.len())?;
        let mut first = 0;
        for (i, v) in args.iter().enumerate() {
            let (ty, addr, bits) = match v {
                Value::Local(name) => {
                    let &(offset, t) = env.get(name).ok_or_else(invariant)?;
                    (t, Some(offset), 0)
                }
                Value::Bool(v) => (0, None, u128::from(*v)),
                Value::Int(t, v) => {
                    let bits = Int {
                        signed: false,
                        width: t.width,
                    }
                    .wrap(v.clone())
                    .to_u128()
                    .ok_or_else(invariant)?;
                    (type_code(&Type::Int(*t))?, None, bits)
                }
            };
            if i == 0 {
                first = ty
            }
            for offset in [0, 8] {
                if let Some(at) = addr {
                    self.instr(134, (at + offset) as u64)?
                } else {
                    self.instr(136, (bits >> (offset * 8)) as u64)?
                }
                self.instr(135, (STAGE + i * WIDTH + offset) as u64)?;
            }
        }
        Ok(first)
    }
    fn edge(&mut self, f: usize, env: &Env, e: &Edge) -> Result<()> {
        self.arguments(env, &e.args)?;
        self.instr(133, 0)?;
        self.instr(128, e.args.len() as u64)?;
        self.jump(Kind::Jump, Target::Block(f, e.target.clone()));
        Ok(())
    }
    fn term(&mut self, f: usize, env: &Env, t: &Term) -> Result<()> {
        self.guard()?;
        match t {
            Term::Ret(args) => {
                self.arguments(env, args)?;
                self.instr(133, 0)?;
                self.instr(130, args.len() as u64)?;
                self.instr(138, 0)?;
            }
            Term::Go(e) => self.edge(f, env, e)?,
            Term::If(cond, yes, no) => {
                self.arguments(env, std::slice::from_ref(cond))?;
                self.instr(137, 0)?;
                let fix = self.jump(Kind::IfZero, Target::Next);
                self.edge(f, env, yes)?;
                self.fixups[fix].target = Target::Address(self.code.len());
                self.edge(f, env, no)?;
            }
            Term::TryAlloc(..) => {
                return Err(unknown("sys.allocate", "no allocator in this profile"));
            }
        }
        Ok(())
    }
    fn step(&mut self, env: &mut Env, s: &trame_systems_ir_provisional::ir::Step) -> Result<()> {
        self.guard()?;
        let first = self.arguments(env, &s.args)?;
        let dst = (LOCAL + WIDTH * env.len()) as u64;
        bind(env, &s.out)?;
        if let Op::Call(name) = &s.op {
            self.instr(133, 0)?;
            self.guest.put(
                &mut self.code,
                129,
                arity(s.args.len())?,
                arity(s.out.len())?,
                dst,
            )?;
            self.jump(Kind::Call, Target::Entry(name.clone()));
        } else {
            let op = match &s.op {
                Op::Simple(op) => op.as_str(),
                Op::Cast(_) => "cast",
                Op::Bits(_) => "bits",
                Op::Load(_) => "load",
                Op::Store(_) => "store",
                _ => return Err(unknown("sys.op", "unsupported service or resource")),
            };
            let tag = OPS
                .iter()
                .position(|&n| n == op)
                .ok_or_else(|| unknown("sys.op", op))? as u8
                + 1;
            let out = match &s.op {
                Op::Store(t) => type_code(t)?,
                _ => type_code(&s.out.first().ok_or_else(invariant)?.1)?,
            };
            self.guest.put(&mut self.code, tag, first, out, dst)?;
            self.instr(133, 0)?;
        }
        self.jump(Kind::Jump, Target::Next);
        Ok(())
    }
    fn fix(&mut self, fuel: usize) -> Result<()> {
        // Share conditional and unconditional jump encoding with the M2
        // packet. The system-only call encoding is in the Trame emitter.
        let mut branches = BTreeMap::new();
        for p in &self.fixups {
            let dest = match &p.target {
                Target::Entry(name) => *self.entries.get(name).ok_or_else(invariant)?,
                Target::Block(f, name) => {
                    *self.blocks.get(&(*f, name.clone())).ok_or_else(invariant)?
                }
                Target::Address(i) => *i,
                Target::Next => p.after,
                Target::Fuel => fuel,
                Target::End => self.code.len(),
            };
            let d = i32::try_from(dest as i64 - p.after as i64)
                .map_err(|_| unknown("sys.rel32", "branch range"))?;
            let mut call = Vec::new();
            let bytes = if matches!(p.kind, Kind::Call) {
                self.guest.put(&mut call, 131, 0, 0, u64::from(d as u32))?;
                &call
            } else {
                let cc = matches!(p.kind, Kind::IfZero).then_some(4);
                let key = (cc, d);
                if let std::collections::btree_map::Entry::Vacant(slot) = branches.entry(key) {
                    let b = (self.branch)(cc, d).map_err(|e| unknown("sys.branch", e))?;
                    let opcode: &[u8] = if cc.is_some() { &[0x0f, 0x84] } else { &[0xe9] };
                    if !b.starts_with(opcode) || !b.ends_with(&d.to_le_bytes()) {
                        return Err(invariant());
                    }
                    slot.insert(b);
                }
                &branches[&key]
            };
            if bytes.len() != p.after - p.at {
                return Err(invariant());
            }
            self.code[p.at..p.after].copy_from_slice(bytes);
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) fn lower(
    m: &Module,
    origins: &Origins,
    manifest: &[u8],
    branch: Branch,
) -> Result<Image> {
    using(m, origins, manifest, branch, Encoder::new()?)
}
pub(crate) fn using(
    m: &Module,
    origins: &Origins,
    manifest: &[u8],
    branch: Branch,
    guest: Encoder<'_>,
) -> Result<Image> {
    let mut b = Builder {
        code: vec![],
        sites: vec![],
        fixups: vec![],
        entries: BTreeMap::new(),
        blocks: BTreeMap::new(),
        guest,
        branch,
    };
    b.instr(0, 0)?;
    b.jump(Kind::Call, Target::Entry(m.entry.clone()));
    b.jump(Kind::Jump, Target::End);
    b.finish(["host".into(), "host".into(), "entry".into()])?;
    for (id, decl) in m.decls.iter().enumerate() {
        let Decl::Function(f) = decl else {
            return Err(unknown("sys.kind", "only closed procedure definitions"));
        };
        arity(f.inputs.len())?;
        arity(f.outputs.len())?;
        for t in f.inputs.iter().chain(&f.outputs) {
            type_code(t)?;
        }
        let (module, source_name) = origins.get(&f.name).ok_or_else(invariant)?;
        let label = |s: &str| {
            let name = [module.clone(), source_name.clone(), s.to_owned()];
            if wrapper(&name) {
                return Err(unknown(
                    "sys.name",
                    "source collides with reserved wrapper site",
                ));
            }
            Ok(name)
        };
        if b.entries.insert(f.name.clone(), b.code.len()).is_some() {
            return Err(invariant());
        }
        for block in &f.blocks {
            if b.blocks
                .insert((id, block.name.clone()), b.code.len())
                .is_some()
            {
                return Err(invariant());
            }
            arity(block.params.len())?;
            let mut env = Env::new();
            bind(&mut env, &block.params)?;
            for s in &block.steps {
                b.step(&mut env, s)?;
                b.finish(label(&s.site)?)?;
            }
            b.term(id, &env, &block.term)?;
            b.finish(label(&block.site)?)?;
        }
    }
    let fuel = b.code.len();
    b.instr(0, 1)?;
    b.finish(["host".into(), "host".into(), "fuel".into()])?;
    b.fix(fuel)?;
    let entry = m.function(&m.entry).map_err(|_| invariant())?;
    Ok(Image {
        code: b.code,
        sites: b.sites,
        source: hash(manifest),
        inputs: entry.inputs.clone(),
        outputs: entry.outputs.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use trame_systems_ir_provisional::ir::{Contract, Contracts};

    fn vector(cc: Option<u8>, n: i32) -> std::result::Result<Vec<u8>, String> {
        match (cc, n) {
            (None, 67) => Ok(vec![0xe9, 67, 0, 0, 0]),
            (Some(4), 49) => Ok(vec![0x0f, 0x84, 49, 0, 0, 0]),
            _ => Err(format!("no vector for {cc:?} {n}")),
        }
    }

    fn echo() -> (Module, Origins) {
        let module=Module::decode(b"!s1 (name One entry echo decls [[fn echo [u8] [u8] echo_c [[entry [[x u8]] [] [done ret [x]]]]]])").unwrap();
        let contract = Contract {
            inputs: vec![Type::integer("u8")],
            outputs: vec![Type::integer("u8")],
            ..Contract::default()
        };
        module
            .validate(&Contracts::from([("echo_c".to_owned(), contract)]))
            .unwrap();
        (
            module,
            Origins::from([("echo".into(), ("One".into(), "echo".into()))]),
        )
    }

    #[test]
    fn exact_identity_uses_both_slot_halves_and_one_tick() {
        let (m, o) = echo();
        let image = lower(&m, &o, b"immutable test manifest", vector).unwrap();
        assert_eq!(image.bytes().len(), 84);
        assert_eq!(
            image
                .sites()
                .iter()
                .map(|s| (s.start, s.end))
                .collect::<Vec<_>>(),
            [(0, 17), (17, 77), (77, 84)]
        );
        assert_eq!(image.inputs, image.outputs);
        let expected = concat!(
            "48c70700000000e805000000e943000000",
            "48837f10000f8431000000",
            "488b873000000048898700100000",
            "488b873800000048898708100000",
            "48ff4f1048ff4720b882000000ba010000000f0bc3",
            "48c70701000000"
        );
        assert_eq!(
            image
                .bytes()
                .iter()
                .map(|x| format!("{x:02x}"))
                .collect::<String>(),
            expected
        );
        let v = compact::parse(&image.manifest().unwrap()).unwrap();
        assert_eq!(v["sites"][1], value!(["One", "echo", "done", 17, 77]));
        assert_eq!(v["code"].as_str(), Some(hash(image.bytes()).as_str()));
        assert_eq!(
            v["source"].as_str(),
            Some(hash(b"immutable test manifest").as_str())
        );
    }

    #[test]
    fn no_displacement_or_response_repair() {
        let (m, o) = echo();
        assert!(lower(&m, &o, b"", |_, _| Ok(vec![0; 5])).is_err());
        assert!(lower(&m, &o, b"", |_, _| Err("no service".into())).is_err());
        assert!(lower(&m, &Origins::new(), b"", vector).is_err());
    }

    #[test]
    fn run_all_words_and_both_fuel_outcomes() {
        use crate::Fault;
        let (m, o) = echo();
        let image = lower(&m, &o, b"", vector).unwrap();
        for n in 0..=255 {
            for fuel in [0_u64, 1] {
                let input = value!({"args":[["int",n.to_string()]],"buffers":[],"format":"rivo.job/1","fuel":fuel});
                let run = image.run(&compact::to_vec(&input).unwrap()).unwrap();
                let (returns, trace, status) = if fuel != 0 {
                    (
                        value!([["int", n.to_string()]]),
                        value!([["One", "echo", "done"]]),
                        "ok",
                    )
                } else {
                    (value!([]), value!([]), "fuel")
                };
                assert_eq!(run.fault, (fuel == 0).then_some((1, Fault::Fuel)));
                assert_eq!(run.events.len(), fuel as usize);
                assert_eq!(
                    run.result,
                    compact::to_vec(
                        &value!({"buffers":[],"format":"rivo.result/1","returns":returns,
                    "status":status,"ticks":fuel,"trace":trace})
                    )
                    .unwrap()
                );
            }
        }
        for args in [
            "[int '256']",
            "[int '-1']",
            "[int '00']",
            "[int 1]",
            "[bool +]",
            "[ptr 0 0]",
            "",
        ] {
            let job = format!("!1 (args [{args}] buffers [] format rivo.job/1 fuel 1)");
            assert!(image.run(job.as_bytes()).is_err())
        }
        for job in [
            "!1 (args [[int '1']] buffers [] format rivo.job/1 fuel 1 extra ~)",
            "!1 (args [[int '1']] buffers [] format rivo.job/1 fuel 1 fuel 0)",
            "!1 (args [[int '1']] buffers [[1 'FF' 0 0]] format rivo.job/1 fuel 1)",
            "!1 (args [[int '1']] buffers [[1 'aa' 2 0]] format rivo.job/1 fuel 1)",
            "!1 (args [[int '1']] buffers [[0 'aa' 0 0]] format rivo.job/1 fuel 1)",
        ] {
            assert!(image.run(job.as_bytes()).is_err())
        }
        let err = image
            .run(b"!1 (args [[int '1']] buffers [] format rivo.job/1 fuel 65537)")
            .unwrap_err();
        assert_eq!(err.status, crate::Status::Unresolved);
    }

    #[test]
    fn damaged_wrapper_fuel_and_staging_do_not_execute() {
        let (m, o) = echo();
        let mut image = lower(&m, &o, b"", vector).unwrap();
        for offset in 0..image.code.len() {
            image.code[offset] ^= 1;
            assert!(image.inspect().is_err(), "accepted byte {offset}");
            image.code[offset] ^= 1;
        }
        let tail = image.code.pop().unwrap();
        assert!(image.inspect().is_err());
        image.code.push(tail);
        image.sites[1].start += 1;
        assert!(image.inspect().is_err());
    }
}
