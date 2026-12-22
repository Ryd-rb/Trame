//! The host interns structural facts. The guest decides signatures, effects,
//! import binding, call targets and per-arm linear consumption. Nothing in
//! the arena is exposed across the process boundary.
use crate::{
    Limits, Linked, Result,
    bundle::Bundle,
    reader::{self, Source},
    reject, unresolved, vm,
};
use std::collections::{BTreeMap, BTreeSet};
use trame_systems_ir_provisional::{arithmetic::Int, ir::*};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    pub module: std::sync::Arc<str>,
    pub digest: String,
    pub name: String,
}
#[derive(Debug, Clone)]
pub struct Symbol {
    pub origin: Origin,
    pub linked: String,
    /// Imports point to a definition. All other symbols point to themselves.
    pub definition: usize,
    /// Inclusive fixed point across calls and spawns.
    pub effects: u64,
}
#[derive(Debug, Clone)]
pub struct Site {
    pub function: usize,
    pub block: usize,
    /// Step ordinal, or the number of steps for the terminator.
    pub ordinal: usize,
    pub name: String,
    pub byte: u32,
    pub inputs: Vec<u64>,
    pub outputs: Vec<u64>,
    /// Defined symbol ordinal for call, spawn or global.
    pub target: Option<usize>,
    pub effect: u64,
}
#[derive(Debug)]
pub struct Graph {
    /// Source module and declaration order, imports included.
    pub symbols: Vec<Symbol>,
    pub sites: Vec<Site>,
    /// Nested type payloads use exact tuple identities, never hashes.
    pub tuples: Vec<Vec<u64>>,
}

fn invariant() -> crate::Error {
    unresolved("bridge.index", "inconsistent guest and IR indices")
}
fn too_large() -> crate::Error {
    unresolved("graph.capacity", "arena or symbol limit")
}
fn integer(t: Int) -> u64 {
    1 + 2 * u64::from(t.width.trailing_zeros() - 3) + u64::from(t.signed)
}

#[derive(Default)]
struct Pool {
    names: BTreeMap<String, u64>,
    tuples: BTreeMap<Vec<u64>, u64>,
}
impl Pool {
    fn name(&mut self, s: &str) -> u64 {
        let id = self.names.len() as u64 + 1;
        *self.names.entry(s.into()).or_insert(id)
    }
    fn tuple(&mut self, types: &[u64]) -> u64 {
        let id = self.tuples.len() as u64;
        *self.tuples.entry(types.to_vec()).or_insert(id)
    }
    fn ty(&mut self, t: &Type) -> Result<u64> {
        Ok(match t {
            Type::Int(i) => integer(*i),
            Type::Bool => 11,
            Type::Ptr => 12,
            Type::Cell(i) => 32 + integer(*i),
            Type::Task(ts) => self.signature(ts)? * 256 + 64,
            Type::Tx(ts) => self.signature(ts)? * 256 + 65,
            Type::Rx(ts) => self.signature(ts)? * 256 + 66,
            Type::Ticket(_) => return Err(reject("effect.denied", "no device in closed profile")),
        })
    }
    fn signature(&mut self, ts: &[Type]) -> Result<u64> {
        let ids = ts.iter().map(|t| self.ty(t)).collect::<Result<Vec<_>>>()?;
        Ok(self.tuple(&ids))
    }
    fn operation(&mut self, op: &Op) -> Result<(u64, u64)> {
        Ok(match op {
            Op::Simple(name) => {
                let tags = [
                    "add", "sub", "mul", "addw", "subw", "mulw", "div", "rem", "and", "or", "xor",
                    "inv", "shl", "lsr", "asr", "eq", "lt", "le", "select", "off", "pos", "join",
                    "post", "take", "read", "write", "cas",
                ];
                let codes = [
                    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 21, 22, 23, 30,
                    32, 33, 35, 36, 37,
                ];
                let idx = tags.iter().position(|&n| n == name).ok_or_else(invariant)?;
                (codes[idx], 0)
            }
            Op::Cast(t) => (19, integer(*t)),
            Op::Bits(t) => (20, integer(*t)),
            Op::Load(t) => (24, self.ty(t)?),
            Op::Store(t) => (25, self.ty(t)?),
            Op::Stack(a) => (26, *a),
            Op::Global(n) => (27, self.name(n)),
            Op::Call(n) => (28, self.name(n)),
            Op::Spawn(n) => (29, self.name(n)),
            Op::Channel(ts) => (31, self.signature(ts)?),
            Op::Cell(i) => (34, integer(*i)),
            Op::Alloc(_)
            | Op::Free(_)
            | Op::Map(_)
            | Op::Addr(_)
            | Op::Submit(..)
            | Op::Finish(_)
            | Op::IoRead(..)
            | Op::IoWrite(..) => (38, 0),
        })
    }
}

// One slot per linear definition. Branch arms use independent availability
// bits, so a transfer on one arm cannot hide a leak or replay on the other.
type Locals<'a> = BTreeMap<&'a str, (u64, Option<usize>)>;
#[derive(Default)]
struct Moves {
    slots: usize,
    records: Vec<[u64; 3]>,
}
impl Moves {
    fn bind<'a>(
        &mut self,
        env: &mut Locals<'a>,
        bind: &'a Binding,
        t: u64,
        site: u64,
    ) -> Result<()> {
        let slot = if t >= 64 {
            let idx = self.slots;
            self.slots += 1;
            self.records.push([idx as u64, 4, site]);
            Some(idx)
        } else {
            None
        };
        if env.insert(&bind.0, (t, slot)).is_some() {
            return Err(invariant());
        }
        Ok(())
    }
    fn args(&mut self, env: &Locals<'_>, args: &[Value], mask: u64, site: u64) -> Result<Vec<u64>> {
        args.iter()
            .map(|v| {
                Ok(match v {
                    Value::Local(n) => {
                        let &(t, slot) = env.get(n.as_str()).ok_or_else(invariant)?;
                        if let Some(idx) = slot {
                            self.records.push([idx as u64, mask, site])
                        }
                        t
                    }
                    Value::Int(t, _) => integer(*t),
                    Value::Bool(_) => 11,
                })
            })
            .collect()
    }
    fn term(&mut self, env: &Locals<'_>, term: &Term, site: u64) -> Result<Vec<u64>> {
        let values = match term {
            Term::Ret(v) => self.args(env, v, 3, site)?,
            Term::Go(e) => self.args(env, &e.args, 3, site)?,
            Term::If(cond, a, b) => {
                let types = self.args(env, std::slice::from_ref(cond), 3, site)?;
                self.args(env, &a.args, 1, site)?;
                self.args(env, &b.args, 2, site)?;
                types
            }
            Term::TryAlloc(..) => return Err(reject("effect.denied", "no pool in closed profile")),
        };
        self.records.push([0, 0, site]);
        Ok(values)
    }
}

struct Arena {
    words: Vec<u64>,
    graph: Graph,
    decl_end: usize,
}
fn label(decl: &Decl) -> &str {
    match decl {
        Decl::Function(f) => &f.name,
        Decl::Static(n, ..) | Decl::Import(n, ..) => n,
    }
}
impl Arena {
    fn new(bundle: &Bundle, sources: &[Source], limit: Limits) -> Result<Self> {
        let mut pool = Pool::default();
        pool.tuple(&[]);
        let mut moves = Moves::default();
        let mut graph = Graph {
            symbols: vec![],
            sites: vec![],
            tuples: vec![],
        };
        let mut words = vec![0; 8];
        let mut registry = BTreeMap::new();
        let mut signatures = vec![];
        for (n, c) in &bundle.contracts {
            registry.insert(n.as_str(), signatures.len() + 1);
            signatures.push([pool.signature(&c.inputs)?, pool.signature(&c.outputs)?]);
        }
        let mut used = BTreeSet::new();
        for (owner, source) in sources.iter().enumerate() {
            let unit = &bundle.units[owner];
            let module: std::sync::Arc<str> = unit.name.as_str().into();
            for decl in &source.ir.decls {
                let (kind, contract, ins, outs) = match decl {
                    Decl::Function(f) => (
                        1,
                        Some(&f.contract),
                        pool.signature(&f.inputs)?,
                        pool.signature(&f.outputs)?,
                    ),
                    Decl::Static(..) => (3, None, 0, 0),
                    Decl::Import(_, k, c) => {
                        (if *k == Kind::Procedure { 2 } else { 4 }, Some(c), 0, 0)
                    }
                };
                let sig = contract
                    .and_then(|n| {
                        used.insert(n.as_str());
                        registry.get(n.as_str())
                    })
                    .copied()
                    .unwrap_or(0);
                let name = label(decl);
                graph.symbols.push(Symbol {
                    origin: Origin {
                        module: module.clone(),
                        digest: unit.hash.clone(),
                        name: name.into(),
                    },
                    linked: String::new(),
                    definition: graph.symbols.len(),
                    effects: 0,
                });
                words.extend([
                    kind,
                    owner as u64,
                    pool.name(name),
                    sig as u64,
                    ins,
                    outs,
                    0,
                    owner as u64,
                ]);
            }
        }
        let decl_end = words.len();
        if decl_end > limit.words {
            return Err(too_large());
        }
        let mut function = 0;
        for source in sources {
            let mut offsets = source.offsets.iter().copied();
            for decl in &source.ir.decls {
                let current = function;
                function += 1;
                let Decl::Function(f) = decl else { continue };
                for (block, b) in f.blocks.iter().enumerate() {
                    let mut env = Locals::new();
                    for bind in &b.params {
                        moves.bind(&mut env, bind, pool.ty(&bind.1)?, words.len() as u64)?
                    }
                    for ordinal in 0..=b.steps.len() {
                        let at = words.len() as u64;
                        let byte = offsets.next().ok_or_else(invariant)?;
                        let (name, (op, q), inputs, outputs) = if let Some(s) = b.steps.get(ordinal)
                        {
                            let inputs = moves.args(&env, &s.args, 3, at)?;
                            let mut outputs = vec![];
                            for bind in &s.out {
                                let t = pool.ty(&bind.1)?;
                                moves.bind(&mut env, bind, t, at)?;
                                outputs.push(t);
                            }
                            (&s.site, pool.operation(&s.op)?, inputs, outputs)
                        } else {
                            (&b.site, (0, 0), moves.term(&env, &b.term, at)?, vec![])
                        };
                        let get = |v: &[u64], i: usize| v.get(i).copied().unwrap_or(0);
                        words.extend([
                            (8 + 8 * current) as u64,
                            op,
                            q,
                            inputs.len() as u64,
                            outputs.len() as u64,
                            get(&inputs, 0),
                            get(&inputs, 1),
                            get(&inputs, 2),
                            get(&outputs, 0),
                            get(&outputs, 1),
                            pool.tuple(&inputs),
                            pool.tuple(&outputs),
                            pool.tuple(inputs.get(1..).unwrap_or_default()),
                            u64::from(byte),
                            0,
                            0,
                        ]);
                        graph.sites.push(Site {
                            function: current,
                            block,
                            ordinal,
                            name: name.clone(),
                            byte,
                            inputs,
                            outputs,
                            target: None,
                            effect: 0,
                        });
                        if words.len() > limit.words {
                            return Err(too_large());
                        }
                    }
                }
            }
            if offsets.next().is_some() {
                return Err(invariant());
            }
        }
        if registry.keys().any(|k| !used.contains(k)) {
            return Err(reject("contract.extra", "unused manifest signature"));
        }
        let site_end = words.len();
        let move_end = site_end + 3 * moves.records.len();
        let marks = move_end + 2 * signatures.len();
        let slots = marks + sources.len();
        let need = slots + moves.slots;
        if need > limit.words {
            return Err(too_large());
        }
        for [slot, action, site] in moves.records {
            words.extend([slots as u64 + slot, action, site])
        }
        for pair in signatures {
            words.extend(pair)
        }
        words.resize(need, 0);
        words[slots - 1] = 1;
        for row in words[8..decl_end].as_chunks_mut::<8>().0 {
            if row[3] != 0 {
                row[3] = move_end as u64 + 2 * (row[3] - 1)
            }
            row[7] += marks as u64;
        }
        words[..5].copy_from_slice(&[
            decl_end as u64,
            site_end as u64,
            move_end as u64,
            limit.effects,
            need as u64,
        ]);
        graph.tuples.resize(pool.tuples.len(), vec![]);
        for (v, id) in pool.tuples {
            graph.tuples[id as usize] = v
        }
        Ok(Self {
            words,
            graph,
            decl_end,
        })
    }
    fn diagnostic(&self, code: u64, at: usize) -> crate::Error {
        let tag = match code {
            43 => "contract.unbound",
            44 => "contract.signature",
            45 => "import.missing",
            46 => "import.ambiguous",
            47 => "import.order",
            48 => "module.disconnected",
            49 | 52 => "effect.denied",
            51 => "operation.signature",
            54 => "linear.move",
            55 => "linear.leak",
            _ => return unresolved("graph.machine", format!("status {code} at {at}")),
        };
        let detail = if at < self.decl_end {
            let Some(s) = at
                .checked_sub(8)
                .and_then(|i| self.graph.symbols.get(i / 8))
            else {
                return invariant();
            };
            format!("{} {}", s.origin.module, s.origin.name)
        } else {
            let Some(s) = self.graph.sites.get((at - self.decl_end) / 16) else {
                return invariant();
            };
            let f = &self.graph.symbols[s.function].origin;
            format!("{} {} {} byte {}", f.module, f.name, s.name, s.byte)
        };
        reject(tag, detail)
    }
    fn run(&mut self, limit: &mut Limits) -> Result<()> {
        let mut bytes = encode(&self.words);
        let ((code, at), ticks) = execute(&mut bytes, self.words.len(), limit.fuel)?;
        limit.fuel -= ticks;
        if code != 0 {
            return Err(self.diagnostic(code, at as usize));
        }
        let data = bytes.as_chunks::<8>().0;
        let target = |word: usize| -> Result<Option<usize>> {
            let address = u64::from_le_bytes(data[word]) as usize;
            if address == 0 {
                return Ok(None);
            }
            if address < 8 || address >= self.decl_end || !address.is_multiple_of(8) {
                return Err(invariant());
            }
            Ok(Some((address - 8) / 8))
        };
        for (i, s) in self.graph.symbols.iter_mut().enumerate() {
            s.definition = target(8 + i * 8 + 6)?.ok_or_else(invariant)?;
        }
        for s in &mut self.graph.symbols {
            s.effects = u64::from_le_bytes(data[8 + s.definition * 8 + 7]);
        }
        for (i, s) in self.graph.sites.iter_mut().enumerate() {
            let row = self.decl_end + 16 * i;
            s.target = target(row + 14)?;
            s.effect = u64::from_le_bytes(data[row + 15]);
        }
        Ok(())
    }
}

fn encode(words: &[u64]) -> Vec<u8> {
    words.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn execute(bytes: &mut [u8], words: usize, fuel: u64) -> Result<((u64, u64), u64)> {
    let mut regions = [vm::Region::owned(bytes, 8)?];
    let mut vm = vm::Machine::<false>::new(&mut regions, fuel)?;
    let table = vm.base(0)?;
    let result = vm::front::v_front_run(&mut vm, table, words as u64)?;
    Ok((result, vm.ticks()))
}

// Preserve all root names. Give dependencies short, deterministic aliases
// disjoint from the complete root namespace, even on a crafted prefix match.
fn export(mut sources: Vec<Source>, graph: &mut Graph) -> Result<Module> {
    let main = &sources.last().ok_or_else(invariant)?.ir;
    let mut linked = Module {
        name: main.name.clone(),
        entry: main.entry.clone(),
        decls: vec![],
    };
    let mut taken = main
        .decls
        .iter()
        .map(|d| label(d).to_owned())
        .collect::<BTreeSet<_>>();
    let mut serial = 0;
    for (i, s) in graph.symbols.iter_mut().enumerate() {
        if s.definition == i {
            if s.origin.module.as_ref() == main.name {
                s.linked = s.origin.name.clone()
            } else {
                loop {
                    let name = format!("rivo_{serial}");
                    serial += 1;
                    if taken.insert(name.clone()) {
                        s.linked = name;
                        break;
                    }
                }
            }
        }
    }
    for i in 0..graph.symbols.len() {
        let j = graph.symbols[i].definition;
        if i != j {
            graph.symbols[i].linked = graph.symbols[j].linked.clone()
        }
    }
    let mut sites = graph.sites.iter();
    for (i, d) in sources.drain(..).flat_map(|s| s.ir.decls).enumerate() {
        let alias = &graph.symbols[i].linked;
        match d {
            Decl::Import(..) => (),
            Decl::Static(_, layout, data) => {
                linked.decls.push(Decl::Static(alias.clone(), layout, data))
            }
            Decl::Function(mut f) => {
                f.name = alias.clone();
                for b in &mut f.blocks {
                    for step in &mut b.steps {
                        let site = sites.next().ok_or_else(invariant)?;
                        if site.function != i || site.name != step.site {
                            return Err(invariant());
                        }
                        match (&mut step.op, site.target) {
                            (Op::Call(n) | Op::Spawn(n) | Op::Global(n), Some(j)) => {
                                *n = graph.symbols[j].linked.clone()
                            }
                            (Op::Call(_) | Op::Spawn(_) | Op::Global(_), None) | (_, Some(_)) => {
                                return Err(invariant());
                            }
                            _ => (),
                        }
                    }
                    let term = sites.next().ok_or_else(invariant)?;
                    if term.function != i || term.name != b.site || term.target.is_some() {
                        return Err(invariant());
                    }
                }
                linked.decls.push(Decl::Function(f));
            }
        }
    }
    if sites.next().is_some() {
        return Err(invariant());
    }
    Ok(linked)
}
pub(crate) fn check(bundle: &Bundle, mut limit: Limits) -> Result<Linked> {
    let initial = limit.fuel;
    limit.words = limit.words.min(Limits::default().words);
    let sources = bundle
        .units
        .iter()
        .map(|u| reader::read(&u.name, &u.raw, &mut limit))
        .collect::<Result<Vec<_>>>()?;
    let mut arena = Arena::new(bundle, &sources, limit)?;
    arena.run(&mut limit)?;
    let module = export(sources, &mut arena.graph)?;
    // Differential veto. No result or output snapshot on disagreement.
    module
        .validate(&bundle.contracts)
        .map_err(|e| unresolved("control.disagreement", e.0))?;
    Ok(Linked {
        module,
        contracts: bundle.contracts.clone(),
        graph: arena.graph,
        ticks: initial - limit.fuel,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::installed::kernel;
    use num_traits::ToPrimitive;
    use trame_systems_ir_provisional::machine::{
        Allocation, Data, Effects, Machine, Pointer, Range,
    };

    #[test]
    fn typed_machine_matches_guest_status_ticks_and_all_words() {
        for (op, words, status) in [(1, 35, 0), (28, 35, 0), (23, 35, 51), (1, 34, 53)] {
            // One function and a single-site packet. The last three words
            // are the empty contract's tuple pair and root reachability.
            let mut rows = vec![16, 32, 32, 127, 35, 0, 0, 0, 1, 0, 1, 32, 0, 0, 0, 34];
            if op == 28 {
                rows.extend([8, op, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 41, 0, 0]);
            } else {
                rows.extend([8, op, 0, 2, 1, 1, 1, 0, 1, 0, 1, 2, 2, 41, 0, 0]);
            }
            rows.extend([0, 0, 1]);
            compare(&rows, words, status);
        }
    }

    fn compare(rows: &[u64], words: usize, status: u64) -> Vec<u8> {
        let (m, c) = kernel();
        let mut data = encode(rows);
        let range = Range {
            allocation: 1,
            start: 0,
            end: data.len() as u64,
        };
        let mut model = Machine::new(
            m,
            &c,
            vec![
                Data::Ptr(Pointer {
                    allocation: 1,
                    offset: 0,
                }),
                Data::integer("u64", words as u64).unwrap(),
            ],
            BTreeMap::from([(1, Allocation::owned(data.clone(), true, 8, 0).unwrap())]),
            Effects {
                reads: vec![range.clone()],
                writes: vec![range],
            },
        )
        .unwrap();
        model.run_isolated(5000).unwrap();
        let ((rc, at), ticks) = execute(&mut data, words, 5000).unwrap();
        assert_eq!(rc, status);
        assert_eq!(
            model.result(0).unwrap(),
            [
                Data::integer("u64", rc).unwrap(),
                Data::integer("u64", at).unwrap()
            ]
        );
        assert_eq!(ticks, model.tick());
        assert_eq!(model.allocation(1).unwrap().bytes(), data);
        assert!(execute(&mut encode(rows), words, ticks - 1).is_err());
        data
    }

    #[test]
    fn providers_alternative_moves_and_effect_summaries_match_model() {
        // Function in module 0, procedure import and caller in module 1.
        // The first site calls the provider. Its store is deliberately visited
        // later, so another pass must propagate the write to the caller.
        let mut packet = vec![
            32, 64, 76, 127, 81, 0, 0, 0, 1, 0, 1, 76, 0, 0, 0, 78, 2, 1, 1, 76, 0, 0, 0, 79, 1, 1,
            2, 76, 0, 0, 0, 79,
        ];
        packet.extend([24, 28, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 99, 0, 0]);
        packet.extend([8, 25, 1, 2, 0, 12, 1, 0, 0, 0, 1, 0, 2, 100, 0, 0]);
        packet.extend([80, 4, 32, 80, 1, 32, 80, 2, 32, 0, 0, 32]);
        packet.extend([0, 0, 0, 1, 0]);
        for (field, value, status) in [
            (0, 32, 0),
            (27, 0, 43),
            (28, 1, 44),
            (18, 3, 45),
            (26, 1, 46),
            (9, 1, 47),
            (16, 1, 48),
            (16, 4, 49),
            (71, 1, 54),
            (71, 0, 55),
            (3, 0, 52),
        ] {
            let mut words = packet.clone();
            words[field] = value;
            let result = compare(&words, words.len(), status);
            if status == 0 {
                let word = |i: usize| u64::from_le_bytes(result.as_chunks::<8>().0[i]);
                assert_eq!((word(22), word(46)), (8, 8));
                assert_eq!((word(15), word(31)), (2, 2));
            }
        }
        let mut cycle = vec![
            24, 72, 72, 127, 75, 0, 0, 0, 1, 0, 1, 72, 0, 0, 0, 74, 1, 0, 2, 72, 0, 0, 0, 74,
        ];
        cycle.extend([8, 28, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0]);
        cycle.extend([16, 28, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0]);
        cycle.extend([16, 25, 1, 2, 0, 12, 1, 0, 0, 0, 1, 0, 2, 33, 0, 0]);
        cycle.extend([0, 0, 1]);
        let result = compare(&cycle, cycle.len(), 0);
        for i in [15, 23] {
            assert_eq!(u64::from_le_bytes(result.as_chunks::<8>().0[i]), 2)
        }
    }

    #[test]
    fn flow_byte_cursor_and_tick_parity() {
        for raw in [
            "!s1 (name M entry f decls [[fn f [] [] c [[b [] [] [r ret []]]]]])",
            "!s1 (name M entry f decls [[fn f [] [] c [[b [] [] [r ret [x]]]]]])",
        ] {
            let model = trame_bootstrap::flow_model(raw.as_bytes(), 256, 250_000).unwrap();
            let scan = crate::flow(raw.as_bytes(), 256, 250_000).unwrap();
            let [Data::Int(_, rc), Data::Int(_, value)] = model.result(0).unwrap() else {
                panic!()
            };
            assert_eq!(
                (scan.status, scan.value, scan.ticks),
                (rc.to_u8().unwrap(), value.to_u64().unwrap(), model.tick())
            );
        }
    }

    #[test]
    fn all_integer_pairs_against_typed_control() {
        // Project the same decoded opcode and type tags as live inputs.
        // The oracle validates a separate complete source including the result.
        let types = [
            "u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64", "u128", "i128",
        ];
        let mut pool = Pool::default();
        let mut trials = 0;
        for a in types {
            for b in types {
                for op in [
                    "add", "sub", "mul", "addw", "subw", "mulw", "div", "rem", "and", "or", "xor",
                    "shl", "lsr", "asr", "eq", "lt", "le", "bits", "cast",
                ] {
                    let unary = matches!(op, "bits" | "cast");
                    let out = if matches!(op, "eq" | "lt" | "le") {
                        "bool"
                    } else if unary {
                        b
                    } else {
                        a
                    };
                    let (qualifier, args) = if unary {
                        (format!(" {b}"), format!("[{a} '0']"))
                    } else {
                        (String::new(), format!("[{a} '0'] [{b} '1']"))
                    };
                    let raw = format!(
                        "!s1 (name M entry f decls [[fn f [] [] c [[b [] [[s [[v {out}]] [{op}{qualifier}] [{args}]]] [r ret []]]]]])"
                    );
                    let module = Module::decode(raw.as_bytes()).unwrap();
                    let oracle =
                        module.validate(&Contracts::from([("c".into(), Contract::default())]));
                    let step = &module.function("f").unwrap().blocks[0].steps[0];
                    let (tag, q) = pool.operation(&step.op).unwrap();
                    let x = pool.ty(&step.out[0].1).unwrap();
                    let lhs = pool.ty(&Type::integer(a)).unwrap();
                    let rhs = if unary {
                        0
                    } else {
                        pool.ty(&Type::integer(b)).unwrap()
                    };
                    let mut packet = vec![16, 32, 32, 127, 35, 0, 0, 0, 1, 0, 1, 32, 0, 0, 0, 34];
                    packet.extend([
                        8,
                        tag,
                        q,
                        step.args.len() as u64,
                        1,
                        lhs,
                        rhs,
                        0,
                        x,
                        0,
                        1,
                        2,
                        2,
                        41,
                        0,
                        0,
                    ]);
                    packet.extend([0, 0, 1]);
                    let ((status, at), _) = execute(&mut encode(&packet), 35, 5000).unwrap();
                    assert_eq!(
                        (status, at),
                        if oracle.is_ok() { (0, 0) } else { (51, 16) },
                        "{raw} {oracle:?}"
                    );
                    trials += 1;
                }
            }
        }
        assert_eq!(trials, 1900);
    }
}
