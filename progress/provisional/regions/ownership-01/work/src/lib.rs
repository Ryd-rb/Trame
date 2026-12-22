//! Provisional, bounded-exact UM-S ordinary-memory checker components.
//! No API in this crate authorizes execution or release of arbitrary UM-S code.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Unsupported(&'static str),
    Invalid(&'static str),
    Violation(&'static str),
}
pub type Result<T> = std::result::Result<T, Error>;

/// Reduced dyadic in [0,1]. Exponents above 63 remain unsupported, never rounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Share {
    numerator: u64,
    exponent: u8,
}
impl Share {
    pub const ZERO: Self = Self {
        numerator: 0,
        exponent: 0,
    };
    pub const ONE: Self = Self {
        numerator: 1,
        exponent: 0,
    };
    pub fn from_decimal(numerator: &str, exponent: &str) -> Result<Self> {
        fn natural(s: &str) -> Result<u64> {
            if s.is_empty()
                || (s.len() > 1 && s.starts_with('0'))
                || !s.bytes().all(|b| b.is_ascii_digit())
            {
                return Err(Error::Invalid("noncanonical decimal"));
            }
            s.parse()
                .map_err(|_| Error::Unsupported("decimal capacity"))
        }
        let n = natural(numerator)?;
        let e = natural(exponent)?;
        if e > 63 {
            return Err(Error::Unsupported("dyadic exponent"));
        }
        Self::new(n, e as u8)
    }
    pub fn new(numerator: u64, exponent: u8) -> Result<Self> {
        if exponent > 63 {
            return Err(Error::Unsupported("dyadic exponent"));
        }
        if numerator > (1_u64 << exponent)
            || (numerator == 0 && exponent != 0)
            || (exponent != 0 && numerator.is_multiple_of(2))
        {
            return Err(Error::Invalid("noncanonical share"));
        }
        Ok(Self {
            numerator,
            exponent,
        })
    }
    fn scaled(self, exponent: u8) -> u128 {
        u128::from(self.numerator) << (exponent - self.exponent)
    }
    fn normalize(mut n: u128, mut e: u8) -> Self {
        if n == 0 {
            return Self::ZERO;
        }
        while e > 0 && n.is_multiple_of(2) {
            n /= 2;
            e -= 1;
        }
        Self {
            numerator: n as u64,
            exponent: e,
        }
    }
    pub fn add_exact(self, rhs: Self) -> Result<Self> {
        let e = self.exponent.max(rhs.exponent);
        let n = self.scaled(e) + rhs.scaled(e);
        if n > 1_u128 << e {
            return Err(Error::Violation("share exceeds one"));
        }
        Ok(Self::normalize(n, e))
    }
    pub fn subtract(self, rhs: Self) -> Result<Self> {
        let e = self.exponent.max(rhs.exponent);
        let n = self
            .scaled(e)
            .checked_sub(rhs.scaled(e))
            .ok_or(Error::Violation("insufficient share"))?;
        Ok(Self::normalize(n, e))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Holder {
    Actor(u64),
    Transit(u64),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pointer {
    pub allocation: u64,
    pub offset: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarType {
    Bool,
    Integer(u16),
}
impl ScalarType {
    fn width(self) -> Result<u64> {
        match self {
            Self::Bool => Ok(1),
            Self::Integer(w @ (8 | 16 | 32 | 64 | 128)) => Ok(u64::from(w / 8)),
            Self::Integer(_) => Err(Error::Invalid("integer width")),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub start: u64,
    pub end: u64,
}
impl Range {
    pub fn new(start: u64, end: u64) -> Result<Self> {
        if start > end {
            return Err(Error::Invalid("reversed range"));
        }
        Ok(Self { start, end })
    }
    fn overlaps(self, rhs: Self) -> bool {
        self.start < self.end && rhs.start < rhs.end && self.start < rhs.end && rhs.start < self.end
    }
}
#[derive(Clone, Debug)]
struct Allocation {
    base: u64,
    bytes: Vec<Option<u8>>,
    holdings: Vec<BTreeMap<Holder, Share>>,
    live: bool,
    pool: Option<String>,
    disposer: u64,
}
#[derive(Clone, Debug)]
struct Access {
    event: usize,
    allocation: u64,
    range: Range,
    write: bool,
}
#[derive(Clone, Debug)]
struct Transfer {
    allocation: u64,
    range: Range,
    share: Share,
    recipient: u64,
    publication: usize,
}
/// State is encapsulated: callers cannot mutate allocation liveness, shares or HB edges.
#[derive(Clone, Debug, Default)]
pub struct Ledger {
    allocations: BTreeMap<u64, Allocation>,
    next_allocation: u64,
    next_channel: u64,
    pending: BTreeMap<u64, Transfer>,
    parents: Vec<Vec<usize>>,
    actor_last: BTreeMap<u64, usize>,
    accesses: Vec<Access>,
}
impl Ledger {
    /// Integer bytes are already two's-complement little-endian bit representations.
    /// Signedness affects arithmetic, not memory validity or alignment.
    pub fn store_typed(
        &mut self,
        actor: u64,
        p: Pointer,
        ty: ScalarType,
        bytes: &[u8],
    ) -> Result<()> {
        let width = ty.width()?;
        if bytes.len() as u64 != width || (ty == ScalarType::Bool && bytes[0] > 1) {
            return Err(Error::Invalid("scalar representation"));
        }
        self.store(actor, p, width, bytes)
    }
    pub fn load_typed(&mut self, actor: u64, p: Pointer, ty: ScalarType) -> Result<Vec<u8>> {
        let width = ty.width()?;
        let bytes = self.load(actor, p, width, width)?;
        if ty == ScalarType::Bool && bytes[0] > 1 {
            return Err(Error::Violation("invalid Boolean encoding"));
        }
        Ok(bytes)
    }
    /// Bounds are an explicit supported-model limit, not a memory-safety exemption.
    pub fn allocate(
        &mut self,
        actor: u64,
        size: u64,
        alignment: u64,
        base: u64,
        pool: Option<String>,
        initialized: Option<u8>,
    ) -> Result<Pointer> {
        if size == 0 || !alignment.is_power_of_two() || !base.is_multiple_of(alignment) {
            return Err(Error::Invalid("allocation layout"));
        }
        if size > 65536 || self.allocations.len() >= 1024 {
            return Err(Error::Unsupported("ledger capacity"));
        }
        base.checked_add(size)
            .ok_or(Error::Violation("target address wraps"))?;
        for a in self.allocations.values().filter(|a| a.live) {
            if (Range {
                start: base,
                end: base + size,
            })
            .overlaps(Range {
                start: a.base,
                end: a.base + a.bytes.len() as u64,
            }) {
                return Err(Error::Violation("physical alias needs explicit mapping"));
            }
        }
        let id = self.next_allocation;
        self.next_allocation = id
            .checked_add(1)
            .ok_or(Error::Unsupported("identity space"))?;
        self.allocations.insert(
            id,
            Allocation {
                base,
                bytes: vec![initialized; size as usize],
                holdings: vec![BTreeMap::from([(Holder::Actor(actor), Share::ONE)]); size as usize],
                live: true,
                pool,
                disposer: actor,
            },
        );
        Ok(Pointer {
            allocation: id,
            offset: 0,
        })
    }
    fn allocation(&self, id: u64) -> Result<&Allocation> {
        let a = self
            .allocations
            .get(&id)
            .ok_or(Error::Violation("unknown allocation identity"))?;
        if !a.live {
            return Err(Error::Violation("retired allocation identity"));
        }
        Ok(a)
    }
    fn bounds(&self, id: u64, range: Range) -> Result<()> {
        let a = self.allocation(id)?;
        if range.start > range.end || range.end > a.bytes.len() as u64 {
            return Err(Error::Violation("out of bounds"));
        }
        Ok(())
    }
    pub fn offset(&self, p: Pointer, displacement: i128) -> Result<Pointer> {
        let a = self.allocation(p.allocation)?;
        if p.offset > a.bytes.len() as u64 {
            return Err(Error::Violation("invalid base pointer"));
        }
        let n = i128::from(p.offset)
            .checked_add(displacement)
            .ok_or(Error::Violation("offset overflow"))?;
        if n < 0 || n > a.bytes.len() as i128 {
            return Err(Error::Violation("pointer bounds"));
        }
        Ok(Pointer {
            offset: n as u64,
            ..p
        })
    }
    fn event(&mut self, actor: u64, extra: Option<usize>) -> usize {
        let id = self.parents.len();
        let mut parents: Vec<_> = self.actor_last.get(&actor).copied().into_iter().collect();
        parents.extend(extra);
        self.parents.push(parents);
        self.actor_last.insert(actor, id);
        id
    }
    fn before(&self, earlier: usize, later: usize) -> bool {
        let mut todo = vec![later];
        let mut seen = BTreeSet::new();
        while let Some(n) = todo.pop() {
            if n == earlier {
                return true;
            }
            if seen.insert(n) {
                todo.extend(self.parents[n].iter().copied());
            }
        }
        false
    }
    fn move_share(
        &mut self,
        id: u64,
        range: Range,
        from: Holder,
        to: Holder,
        q: Share,
    ) -> Result<()> {
        self.bounds(id, range)?;
        if from == to || q == Share::ZERO {
            return Err(Error::Invalid("empty or self transfer"));
        }
        let a = self.allocations.get_mut(&id).expect("validated allocation");
        // Validate every byte before changing any byte.
        for row in &a.holdings[range.start as usize..range.end as usize] {
            row.get(&from).copied().unwrap_or(Share::ZERO).subtract(q)?;
            row.get(&to).copied().unwrap_or(Share::ZERO).add_exact(q)?;
        }
        for row in &mut a.holdings[range.start as usize..range.end as usize] {
            let left = row.get(&from).copied().unwrap_or(Share::ZERO).subtract(q)?;
            let right = row.get(&to).copied().unwrap_or(Share::ZERO).add_exact(q)?;
            if left == Share::ZERO {
                row.remove(&from);
            } else {
                row.insert(from, left);
            }
            row.insert(to, right);
        }
        Ok(())
    }
    /// Publication loses sender rights immediately; receipt is a separate ordered event.
    pub fn publish(
        &mut self,
        sender: u64,
        recipient: u64,
        id: u64,
        range: Range,
        q: Share,
    ) -> Result<u64> {
        let channel = self.next_channel;
        let next = channel
            .checked_add(1)
            .ok_or(Error::Unsupported("channel space"))?;
        self.move_share(
            id,
            range,
            Holder::Actor(sender),
            Holder::Transit(channel),
            q,
        )?;
        let publication = self.event(sender, None);
        self.pending.insert(
            channel,
            Transfer {
                allocation: id,
                range,
                share: q,
                recipient,
                publication,
            },
        );
        self.next_channel = next;
        Ok(channel)
    }
    pub fn receive(&mut self, recipient: u64, channel: u64) -> Result<()> {
        let t = self
            .pending
            .get(&channel)
            .cloned()
            .ok_or(Error::Violation("stale transfer instance"))?;
        if recipient != t.recipient {
            return Err(Error::Violation("wrong transfer recipient"));
        }
        self.move_share(
            t.allocation,
            t.range,
            Holder::Transit(channel),
            Holder::Actor(recipient),
            t.share,
        )?;
        self.event(recipient, Some(t.publication));
        self.pending.remove(&channel);
        Ok(())
    }
    fn access(
        &mut self,
        actor: u64,
        p: Pointer,
        width: u64,
        alignment: u64,
        write: bool,
    ) -> Result<Range> {
        if width == 0 || !alignment.is_power_of_two() {
            return Err(Error::Invalid("access layout"));
        }
        let end = p
            .offset
            .checked_add(width)
            .ok_or(Error::Violation("access overflow"))?;
        let range = Range {
            start: p.offset,
            end,
        };
        self.bounds(p.allocation, range)?;
        let a = self.allocation(p.allocation)?;
        let address = a
            .base
            .checked_add(p.offset)
            .ok_or(Error::Violation("address overflow"))?;
        address
            .checked_add(width)
            .ok_or(Error::Violation("address overflow"))?;
        if !address.is_multiple_of(alignment) {
            return Err(Error::Violation("unaligned access"));
        }
        for index in range.start as usize..range.end as usize {
            let share = a.holdings[index]
                .get(&Holder::Actor(actor))
                .copied()
                .unwrap_or(Share::ZERO);
            if (write && share != Share::ONE) || (!write && share == Share::ZERO) {
                return Err(Error::Violation("access permission"));
            }
            if !write && a.bytes[index].is_none() {
                return Err(Error::Violation("uninitialized read"));
            }
        }
        let predecessor = self.actor_last.get(&actor).copied();
        for previous in &self.accesses {
            if previous.allocation == p.allocation
                && previous.range.overlaps(range)
                && (previous.write || write)
                && !predecessor.is_some_and(|last| self.before(previous.event, last))
            {
                return Err(Error::Violation("unordered conflicting access"));
            }
        }
        let event = self.event(actor, None);
        self.accesses.push(Access {
            event,
            allocation: p.allocation,
            range,
            write,
        });
        Ok(range)
    }
    pub fn store(&mut self, actor: u64, p: Pointer, alignment: u64, bytes: &[u8]) -> Result<()> {
        let range = self.access(actor, p, bytes.len() as u64, alignment, true)?;
        let a = self
            .allocations
            .get_mut(&p.allocation)
            .expect("validated allocation");
        for (index, value) in (range.start as usize..range.end as usize).zip(bytes) {
            a.bytes[index] = Some(*value);
        }
        Ok(())
    }
    pub fn load(&mut self, actor: u64, p: Pointer, alignment: u64, width: u64) -> Result<Vec<u8>> {
        let range = self.access(actor, p, width, alignment, false)?;
        Ok(
            self.allocation(p.allocation)?.bytes[range.start as usize..range.end as usize]
                .iter()
                .map(|b| b.expect("validated initialization"))
                .collect(),
        )
    }
    pub fn free(&mut self, actor: u64, p: Pointer, pool: &str) -> Result<()> {
        let a = self.allocation(p.allocation)?;
        if p.offset != 0 || a.disposer != actor || a.pool.as_deref() != Some(pool) {
            return Err(Error::Violation("disposal authority"));
        }
        if a.holdings
            .iter()
            .any(|row| row.get(&Holder::Actor(actor)) != Some(&Share::ONE))
        {
            return Err(Error::Violation("whole allocation recovery required"));
        }
        let last = self.actor_last.get(&actor).copied();
        if self.accesses.iter().any(|a| {
            a.allocation == p.allocation && !last.is_some_and(|last| self.before(a.event, last))
        }) {
            return Err(Error::Violation("reclamation lacks quiescence"));
        }
        self.allocations
            .get_mut(&p.allocation)
            .expect("validated allocation")
            .live = false;
        self.event(actor, None);
        Ok(())
    }
    pub fn check_conservation(&self) -> Result<()> {
        for a in self.allocations.values().filter(|a| a.live) {
            for row in &a.holdings {
                let mut total = Share::ZERO;
                for share in row.values() {
                    total = total.add_exact(*share)?;
                }
                if total != Share::ONE {
                    return Err(Error::Violation("share conservation"));
                }
            }
        }
        Ok(())
    }
}

/// Symbolic endpoint a*k+b; bounded arithmetic errors are unresolved/unsupported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Affine {
    pub k: i64,
    pub constant: i64,
}
impl Affine {
    pub const K: Self = Self { k: 1, constant: 0 };
    pub const fn constant(constant: i64) -> Self {
        Self { k: 0, constant }
    }
    fn at(self, k: u16) -> i128 {
        i128::from(self.k) * i128::from(k) + i128::from(self.constant)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeparationGoal {
    pub subject: Vec<u8>,
    pub allocation: u64,
    pub left: [Affine; 2],
    pub right: [Affine; 2],
    pub domain: (u16, u16),
}
/// A checked linear combination of the four membership inequalities.
/// Their forms are i-left.start, left.end-i-1, i-right.start, right.end-i-1.
#[derive(Clone, Debug)]
pub struct SeparationProof {
    pub goal: SeparationGoal,
    pub weights: [u32; 4],
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofStatus {
    Closed,
    Open(&'static str),
    Invalid(&'static str),
}
pub fn check_separation(goal: &SeparationGoal, proof: Option<&SeparationProof>) -> ProofStatus {
    if goal.domain.0 > goal.domain.1 {
        return ProofStatus::Invalid("empty domain");
    }
    // Validate range layout and admitted allocation bounds independently of evidence.
    for k in [goal.domain.0, goal.domain.1] {
        for range in [goal.left, goal.right] {
            if range[0].at(k) < 0 || range[0].at(k) > range[1].at(k) || range[1].at(k) > 2048 {
                return ProofStatus::Invalid("range outside allocation");
            }
        }
    }
    let Some(proof) = proof else {
        return ProofStatus::Open("separation evidence missing");
    };
    if &proof.goal != goal {
        return ProofStatus::Invalid("stale goal binding");
    }
    let [a, b, c, d] = proof.weights.map(i128::from);
    if a - b + c - d != 0 {
        return ProofStatus::Invalid("common-offset coefficient remains");
    }
    for k in [goal.domain.0, goal.domain.1] {
        let value = -a * goal.left[0].at(k) + b * (goal.left[1].at(k) - 1)
            - c * goal.right[0].at(k)
            + d * (goal.right[1].at(k) - 1);
        if value >= 0 {
            return ProofStatus::Invalid("combination is not contradictory");
        }
    }
    ProofStatus::Closed
}
pub fn overlap_witness(goal: &SeparationGoal, k: u16, offset: u64) -> bool {
    if k < goal.domain.0 || k > goal.domain.1 {
        return false;
    }
    [goal.left, goal.right]
        .iter()
        .all(|r| r[0].at(k) <= i128::from(offset) && i128::from(offset) < r[1].at(k))
}
/// Separating ranges never closes the independent lifetime or access obligations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryReport {
    separation: ProofStatus,
    lifetime: ProofStatus,
    access: ProofStatus,
}
impl MemoryReport {
    pub fn complete(&self) -> bool {
        [&self.separation, &self.lifetime, &self.access]
            .iter()
            .all(|s| **s == ProofStatus::Closed)
    }
    pub fn obligations(&self) -> [&ProofStatus; 3] {
        [&self.separation, &self.lifetime, &self.access]
    }
}
/// A state snapshot is evidence only for that snapshot, not an entire program lifetime.
/// A missing snapshot cannot be replaced with a producer success flag.
pub fn assess_snapshot(
    goal: &SeparationGoal,
    proof: Option<&SeparationProof>,
    snapshot: Option<(&Ledger, u64)>,
) -> MemoryReport {
    let (lifetime, access) = match snapshot {
        None => (
            ProofStatus::Open("lifetime evidence missing"),
            ProofStatus::Open("access evidence missing"),
        ),
        Some((ledger, actor)) => match ledger.allocation(goal.allocation) {
            Err(_) => (
                ProofStatus::Invalid("allocation is not live"),
                ProofStatus::Open("no live access grant"),
            ),
            Ok(a) => {
                if a.bytes.len() != 2048 {
                    return MemoryReport {
                        separation: check_separation(goal, proof),
                        lifetime: ProofStatus::Invalid("allocation length differs from goal"),
                        access: ProofStatus::Open("goal allocation mismatch"),
                    };
                }
                let access = if a
                    .holdings
                    .iter()
                    .all(|row| row.get(&Holder::Actor(actor)) == Some(&Share::ONE))
                {
                    ProofStatus::Closed
                } else {
                    ProofStatus::Open("exclusive grant missing")
                };
                (ProofStatus::Closed, access)
            }
        },
    };
    MemoryReport {
        separation: check_separation(goal, proof),
        lifetime,
        access,
    }
}

/// Every syntactic arm contributes dependencies, including failure/recovery arms.
#[derive(Clone, Debug)]
pub enum Operation {
    Local,
    Service(String),
    Call(String),
    Branch(Vec<Operation>, Vec<Operation>),
}
#[derive(Clone, Debug)]
pub struct Function {
    pub name: String,
    pub body: Vec<Operation>,
}
pub fn dependency_closure(
    functions: &[Function],
    roots: &[String],
    available: &BTreeSet<String>,
) -> Result<BTreeSet<String>> {
    fn scan(
        ops: &[Operation],
        calls: &mut Vec<String>,
        services: &mut BTreeSet<String>,
        depth: usize,
    ) -> Result<()> {
        if depth > 128 {
            return Err(Error::Unsupported("dependency nesting"));
        }
        for op in ops {
            match op {
                Operation::Local => {}
                Operation::Service(s) => {
                    services.insert(s.clone());
                }
                Operation::Call(f) => calls.push(f.clone()),
                Operation::Branch(a, b) => {
                    scan(a, calls, services, depth + 1)?;
                    scan(b, calls, services, depth + 1)?;
                }
            }
        }
        Ok(())
    }
    let mut index = BTreeMap::new();
    for f in functions {
        if index.insert(f.name.clone(), f).is_some() {
            return Err(Error::Invalid("duplicate function"));
        }
    }
    let mut edges = BTreeMap::new();
    for f in functions {
        let mut calls = Vec::new();
        let mut services = BTreeSet::new();
        scan(&f.body, &mut calls, &mut services, 0)?;
        if calls.iter().any(|c| !index.contains_key(c)) {
            return Err(Error::Invalid("missing linked function"));
        }
        edges.insert(f.name.clone(), (calls, services));
    }
    if roots.is_empty() {
        return Err(Error::Invalid("missing entry/startup roots"));
    }
    let mut todo = roots.to_vec();
    let mut seen = BTreeSet::new();
    let mut services = BTreeSet::new();
    while let Some(f) = todo.pop() {
        if !seen.insert(f.clone()) {
            continue;
        }
        let (calls, required) = edges
            .get(&f)
            .ok_or(Error::Invalid("missing dependency root"))?;
        todo.extend(calls.iter().cloned());
        services.extend(required.iter().cloned());
    }
    if !services.is_subset(available) {
        return Err(Error::Violation(
            "unavailable memory service on linked path",
        ));
    }
    Ok(services)
}

/// Deliberately restricted executable split-fixture IR. This is not a UM-S decoder.
#[derive(Clone, Debug)]
pub struct SplitProgram {
    pub input_mask: u16,
    pub failure_stores: Vec<(u16, u8)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitTrace {
    pub ranges: Vec<Range>,
    pub stores: Vec<(u16, u8)>,
    pub invalid: bool,
    pub taken: bool,
}
impl SplitProgram {
    pub fn execute(&self, original: u16) -> SplitTrace {
        let k = original & self.input_mask;
        let taken = k <= 2048;
        if taken {
            SplitTrace {
                ranges: vec![
                    Range {
                        start: 0,
                        end: u64::from(k),
                    },
                    Range {
                        start: u64::from(k),
                        end: 2048,
                    },
                ],
                stores: vec![],
                invalid: false,
                taken,
            }
        } else {
            SplitTrace {
                ranges: vec![],
                stores: self.failure_stores.clone(),
                invalid: true,
                taken,
            }
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitFailure {
    pub stage: usize,
    pub input: u16,
    pub reason: &'static str,
}
/// Exact finite proof for every declared fixture stage, not sampled execution.
pub fn verify_split_stages(
    stages: &[SplitProgram],
) -> std::result::Result<Vec<[u32; 2]>, SplitFailure> {
    if stages.is_empty() {
        return Err(SplitFailure {
            stage: 0,
            input: 0,
            reason: "missing stages",
        });
    }
    let mut coverage = vec![[0, 0]; stages.len()];
    for input in 0..=u16::MAX {
        let expected_valid = input <= 2048;
        for (stage, program) in stages.iter().enumerate() {
            let t = program.execute(input);
            if !t.stores.is_empty() {
                return Err(SplitFailure {
                    stage,
                    input,
                    reason: "forbidden store, even if restored",
                });
            }
            if t.invalid == expected_valid || t.taken != expected_valid {
                return Err(SplitFailure {
                    stage,
                    input,
                    reason: "InvalidSplit contract violation: original input",
                });
            }
            let expected = if expected_valid {
                vec![
                    Range {
                        start: 0,
                        end: u64::from(input),
                    },
                    Range {
                        start: u64::from(input),
                        end: 2048,
                    },
                ]
            } else {
                vec![]
            };
            if t.ranges != expected {
                return Err(SplitFailure {
                    stage,
                    input,
                    reason: "range/grant mismatch",
                });
            }
            coverage[stage][usize::from(t.taken)] += 1;
        }
    }
    Ok(coverage)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PutEvent {
    Decision { tick: u64, taken: bool },
    Store { tick: u64, offset: u64, value: u8 },
    Exit { tick: u64, status: u16 },
}
pub fn execute_put(
    ledger: &mut Ledger,
    actor: u64,
    p: Pointer,
    i: u64,
    x: u8,
    inclusive: bool,
) -> Result<Vec<PutEvent>> {
    let inside = if inclusive { i <= 2048 } else { i < 2048 };
    let mut events = vec![PutEvent::Decision {
        tick: 2,
        taken: inside,
    }];
    if inside {
        let q = ledger.offset(p, i128::from(i))?;
        ledger.store(actor, q, 1, &[x])?;
        events.push(PutEvent::Store {
            tick: 5,
            offset: i,
            value: x,
        });
        events.push(PutEvent::Exit { tick: 6, status: 0 });
    } else {
        events.push(PutEvent::Exit { tick: 3, status: 1 });
    }
    Ok(events)
}
