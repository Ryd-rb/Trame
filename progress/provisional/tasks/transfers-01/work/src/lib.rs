//! Bounded reference components, not a UM-S decoder or a certification authority.
pub mod scheduler;
use std::collections::{BTreeMap, BTreeSet};
pub use trame_regions_provisional::{Error, Pointer, Range, Result, Share};
use trame_regions_provisional::{Holder, Ledger};

pub type Id = u64;
const DEVICE_BASE: Id = 1 << 63;
const LIMIT: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub allocation: Id,
    pub range: Range,
    pub share: Share,
}
#[derive(Clone, Debug)]
struct Task {
    result_widths: Vec<u16>,
    parent: Option<Id>,
    completed: bool,
    joined: bool,
    results: Vec<u128>,
    grants: Vec<Grant>,
}
#[derive(Clone, Debug)]
struct Channel {
    widths: Vec<u16>,
    sender: Id,
    receiver: Id,
    payload: Option<Vec<u128>>,
    transit: Vec<Id>,
    publication: Option<usize>,
    taken: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    In,
    Out,
}
#[derive(Clone, Debug)]
struct Ticket {
    owner: Id,
    device: Id,
    actor: Id,
    pointer: Pointer,
    length: u64,
    direction: Direction,
    completion: Option<(u16, u64, usize)>,
    visible: Option<usize>,
    finished: bool,
    cancel_requested: bool,
}
#[derive(Clone, Debug)]
struct Cell {
    width: u16,
    value: u128,
    release: usize,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryEffect {
    pub allocation: Id,
    pub offset: u64,
    pub width: u64,
    pub bytes: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub tick: u64,
    pub actor: Id,
    pub kind: &'static str,
    pub instance: Option<Id>,
    pub parents: Vec<usize>,
    pub memory: Option<MemoryEffect>,
    pub values: Vec<u128>,
    pub grants: Vec<Grant>,
}
/// No public mutable ledger or raw device actor access. Every failed operation rolls back.
#[derive(Clone, Debug)]
pub struct Runtime {
    ledger: Ledger,
    tasks: BTreeMap<Id, Task>,
    channels: BTreeMap<Id, Channel>,
    cells: BTreeMap<Id, Cell>,
    tickets: BTreeMap<Id, Ticket>,
    next: Id,
    live: bool,
    events: Vec<Event>,
    last: BTreeMap<Id, usize>,
    holdings: BTreeMap<(Id, Holder), Vec<Share>>,
    pending: BTreeMap<Id, (Grant, Id)>,
}
impl Default for Runtime {
    fn default() -> Self {
        Self {
            ledger: Ledger::default(),
            tasks: BTreeMap::from([(
                0,
                Task {
                    result_widths: vec![],
                    parent: None,
                    completed: false,
                    joined: false,
                    results: vec![],
                    grants: vec![],
                },
            )]),
            channels: BTreeMap::new(),
            cells: BTreeMap::new(),
            tickets: BTreeMap::new(),
            next: 1,
            live: true,
            events: vec![],
            last: BTreeMap::new(),
            holdings: BTreeMap::new(),
            pending: BTreeMap::new(),
        }
    }
}
impl Runtime {
    fn transaction<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let mut next = self.clone();
        let result = f(&mut next)?;
        next.ledger.check_conservation()?;
        *self = next;
        Ok(result)
    }
    fn fresh(&mut self) -> Result<Id> {
        if self.next >= LIMIT as u64 {
            return Err(Error::Unsupported("runtime identity capacity"));
        }
        let id = self.next;
        self.next += 1;
        Ok(id)
    }
    fn active(&self, actor: Id) -> Result<()> {
        if !self.live || !self.tasks.get(&actor).is_some_and(|t| !t.completed) {
            return Err(Error::Violation("task is not active in this group"));
        }
        Ok(())
    }
    fn event(
        &mut self,
        actor: Id,
        kind: &'static str,
        instance: Option<Id>,
        extra: Option<usize>,
    ) -> usize {
        let mut parents: Vec<_> = self.last.get(&actor).copied().into_iter().collect();
        parents.extend(extra);
        parents.sort_unstable();
        parents.dedup();
        let index = self.events.len();
        self.events.push(Event {
            tick: index as u64 + 1,
            actor,
            kind,
            instance,
            parents,
            memory: None,
            values: vec![],
            grants: vec![],
        });
        self.last.insert(actor, index);
        index
    }
    pub fn events(&self) -> &[Event] {
        &self.events
    }
    /// Diagnostic identities of device instances whose grants overlap this access.
    pub fn blocking_tickets(&self, p: Pointer, width: u64) -> Result<Vec<Id>> {
        let end = p
            .offset
            .checked_add(width)
            .ok_or(Error::Violation("diagnostic access range overflow"))?;
        Ok(self
            .tickets
            .iter()
            .filter_map(|(id, t)| {
                (!t.finished
                    && t.pointer.allocation == p.allocation
                    && width != 0
                    && p.offset < t.pointer.offset + t.length
                    && t.pointer.offset < end)
                    .then_some(*id)
            })
            .collect())
    }
    pub fn happens_before(&self, before: usize, after: usize) -> bool {
        if before >= self.events.len() || after >= self.events.len() {
            return false;
        }
        let mut todo = vec![after];
        let mut seen = BTreeSet::new();
        while let Some(at) = todo.pop() {
            if at == before {
                return true;
            }
            if seen.insert(at) {
                todo.extend(self.events[at].parents.iter().copied());
            }
        }
        false
    }
    fn transfer(&mut self, from: Id, to: Id, grants: &[Grant]) -> Result<()> {
        for g in grants {
            let h = self.publish_grant(from, to, g)?;
            self.receive_grant(to, h)?;
        }
        Ok(())
    }
    fn move_inventory(
        &mut self,
        allocation: Id,
        range: Range,
        from: Holder,
        to: Holder,
        share: Share,
    ) -> Result<()> {
        if range.start == range.end {
            return Ok(());
        }
        let key = (allocation, from);
        let mut source = self
            .holdings
            .get(&key)
            .cloned()
            .ok_or(Error::Violation("missing resource inventory"))?;
        if range.start > range.end || range.end > source.len() as u64 {
            return Err(Error::Violation("inventory range"));
        }
        let destination_key = (allocation, to);
        let mut destination = self
            .holdings
            .get(&destination_key)
            .cloned()
            .unwrap_or_else(|| vec![Share::ZERO; source.len()]);
        for i in range.start as usize..range.end as usize {
            source[i] = source[i].subtract(share)?;
            destination[i] = destination[i].add_exact(share)?;
        }
        if source.iter().all(|q| *q == Share::ZERO) {
            self.holdings.remove(&key);
        } else {
            self.holdings.insert(key, source);
        }
        if destination.iter().any(|q| *q != Share::ZERO) {
            self.holdings.insert(destination_key, destination);
        }
        Ok(())
    }
    fn publish_grant(&mut self, from: Id, to: Id, grant: &Grant) -> Result<Id> {
        // A device's own ordered return is the only permitted publication of its grant.
        if from < DEVICE_BASE
            && grant.range.start <= grant.range.end
            && !self
                .blocking_tickets(
                    Pointer {
                        allocation: grant.allocation,
                        offset: grant.range.start,
                    },
                    grant.range.end - grant.range.start,
                )?
                .is_empty()
        {
            return Err(Error::Violation(
                "insufficient share: outstanding device grant; inspect blocking_tickets",
            ));
        }
        let id = self
            .ledger
            .publish(from, to, grant.allocation, grant.range, grant.share)?;
        self.move_inventory(
            grant.allocation,
            grant.range,
            Holder::Actor(from),
            Holder::Transit(id),
            grant.share,
        )?;
        self.pending.insert(id, (grant.clone(), to));
        Ok(id)
    }
    fn receive_grant(&mut self, to: Id, id: Id) -> Result<()> {
        let (g, recipient) = self
            .pending
            .get(&id)
            .cloned()
            .ok_or(Error::Violation("missing transfer inventory"))?;
        if recipient != to {
            return Err(Error::Violation("inventory recipient"));
        }
        self.ledger.receive(to, id)?;
        self.move_inventory(
            g.allocation,
            g.range,
            Holder::Transit(id),
            Holder::Actor(to),
            g.share,
        )?;
        self.pending.remove(&id);
        Ok(())
    }
    pub fn allocate(
        &mut self,
        actor: Id,
        size: u64,
        base: u64,
        initialized: Option<u8>,
    ) -> Result<Pointer> {
        self.transaction(|s| {
            s.active(actor)?;
            if actor != 0 {
                return Err(Error::Unsupported(
                    "child allocation disposal transfer is not implemented",
                ));
            }
            let p = s
                .ledger
                .allocate(actor, size, 1, base, Some("pool".into()), initialized)?;
            s.holdings.insert(
                (p.allocation, Holder::Actor(actor)),
                vec![Share::ONE; size as usize],
            );
            s.event(actor, "allocate", Some(p.allocation), None);
            s.events.last_mut().unwrap().memory = Some(MemoryEffect {
                allocation: p.allocation,
                offset: 0,
                width: size,
                bytes: initialized.map_or_else(Vec::new, |v| vec![v; size as usize]),
            });
            Ok(p)
        })
    }
    pub fn store(&mut self, actor: Id, p: Pointer, bytes: &[u8]) -> Result<()> {
        self.transaction(|s| {
            s.active(actor)?;
            if !s.blocking_tickets(p, bytes.len() as u64)?.is_empty() {
                return Err(Error::Violation(
                    "access permission: outstanding device grant; inspect blocking_tickets",
                ));
            }
            s.ledger.store(actor, p, 1, bytes)?;
            s.event(actor, "store", Some(p.allocation), None);
            s.events.last_mut().unwrap().memory = Some(MemoryEffect {
                allocation: p.allocation,
                offset: p.offset,
                width: bytes.len() as u64,
                bytes: bytes.to_vec(),
            });
            Ok(())
        })
    }
    pub fn load(&mut self, actor: Id, p: Pointer, width: u64) -> Result<Vec<u8>> {
        self.transaction(|s| {
            s.active(actor)?;
            if !s.blocking_tickets(p, width)?.is_empty() {
                return Err(Error::Violation(
                    "access permission: outstanding device grant; inspect blocking_tickets",
                ));
            }
            let bytes = s.ledger.load(actor, p, 1, width)?;
            s.event(actor, "load", Some(p.allocation), None);
            s.events.last_mut().unwrap().memory = Some(MemoryEffect {
                allocation: p.allocation,
                offset: p.offset,
                width,
                bytes: bytes.clone(),
            });
            Ok(bytes)
        })
    }
    pub fn free(&mut self, actor: Id, p: Pointer) -> Result<()> {
        self.transaction(|s| {
            s.active(actor)?;
            s.ledger.free(actor, p, "pool")?;
            s.holdings.retain(|(id, _), _| *id != p.allocation);
            s.event(actor, "free", Some(p.allocation), None);
            Ok(())
        })
    }
    pub fn spawn(&mut self, parent: Id, grants: &[Grant], result_widths: &[u16]) -> Result<Id> {
        self.transaction(|s| {
            s.active(parent)?;
            Self::schema(result_widths)?;
            let child = s.fresh()?;
            s.transfer(parent, child, grants)?;
            s.tasks.insert(
                child,
                Task {
                    result_widths: result_widths.to_vec(),
                    parent: Some(parent),
                    completed: false,
                    joined: false,
                    results: vec![],
                    grants: vec![],
                },
            );
            let e = s.event(parent, "spawn", Some(child), None);
            s.events[e].grants = grants.to_vec();
            s.last.insert(child, e);
            Ok(child)
        })
    }
    pub fn channel(&mut self, sender: Id, receiver: Id, widths: &[u16]) -> Result<Id> {
        self.transaction(|s| {
            s.active(sender)?;
            s.active(receiver)?;
            Self::schema(widths)?;
            let id = s.fresh()?;
            s.channels.insert(
                id,
                Channel {
                    widths: widths.to_vec(),
                    sender,
                    receiver,
                    payload: None,
                    transit: vec![],
                    publication: None,
                    taken: false,
                },
            );
            s.event(sender, "channel", Some(id), None);
            Ok(id)
        })
    }
    pub fn post(
        &mut self,
        sender: Id,
        channel: Id,
        payload: Vec<u128>,
        grants: &[Grant],
    ) -> Result<()> {
        self.transaction(|s| {
            s.active(sender)?;
            let c = s
                .channels
                .get(&channel)
                .ok_or(Error::Violation("unknown channel instance"))?;
            if c.sender != sender || c.payload.is_some() || c.taken {
                return Err(Error::Violation("transmitter consumed or wrong owner"));
            }
            if !Self::tuple(&c.widths, &payload) {
                return Err(Error::Invalid("channel tuple type"));
            }
            let receiver = c.receiver;
            let mut transit = vec![];
            for g in grants {
                transit.push(s.publish_grant(sender, receiver, g)?);
            }
            let e = s.event(sender, "post", Some(channel), None);
            s.events[e].values = payload.clone();
            s.events[e].grants = grants.to_vec();
            let c = s.channels.get_mut(&channel).unwrap();
            c.payload = Some(payload);
            c.transit = transit;
            c.publication = Some(e);
            Ok(())
        })
    }
    pub fn take(&mut self, receiver: Id, channel: Id) -> Result<Vec<u128>> {
        self.transaction(|s| {
            s.active(receiver)?;
            let c = s
                .channels
                .get(&channel)
                .cloned()
                .ok_or(Error::Violation("unknown channel instance"))?;
            if c.receiver != receiver || c.taken {
                return Err(Error::Violation("receiver consumed or wrong owner"));
            }
            let payload = c
                .payload
                .ok_or(Error::Violation("receive disabled until matching post"))?;
            for h in c.transit {
                s.receive_grant(receiver, h)?;
            }
            s.channels.get_mut(&channel).unwrap().taken = true;
            s.event(receiver, "take", Some(channel), c.publication);
            s.events.last_mut().unwrap().values = payload.clone();
            Ok(payload)
        })
    }
    fn linear_outstanding(&self, actor: Id) -> bool {
        self.channels.values().any(|c| {
            (c.sender == actor && c.payload.is_none()) || (c.receiver == actor && !c.taken)
        }) || self
            .tickets
            .values()
            .any(|t| t.owner == actor && !t.finished)
            || self
                .tasks
                .values()
                .any(|t| t.parent == Some(actor) && !t.joined)
    }
    pub fn complete(&mut self, actor: Id, results: Vec<u128>, grants: Vec<Grant>) -> Result<()> {
        self.transaction(|s| {
            s.active(actor)?;
            if actor == 0 || s.linear_outstanding(actor) {
                return Err(Error::Violation("unconsumed group handle at task exit"));
            }
            // Validate and escrow declared outgoing grants now, rather than trusting a producer flag.
            if !Self::tuple(&s.tasks[&actor].result_widths, &results) {
                return Err(Error::Invalid("task result tuple type"));
            }
            // Keep resources in an inaccessible transit holder until join.
            let escrow = DEVICE_BASE + actor;
            s.transfer(actor, escrow, &grants)?;
            if s.holdings.keys().any(|(_, h)| *h == Holder::Actor(actor)) {
                return Err(Error::Violation("ordinary resource lost at task exit"));
            }
            let task = s.tasks.get_mut(&actor).unwrap();
            task.completed = true;
            task.results = results;
            task.grants = grants;
            s.event(actor, "complete", Some(actor), None);
            s.events.last_mut().unwrap().values = s.tasks[&actor].results.clone();
            s.events.last_mut().unwrap().grants = s.tasks[&actor].grants.clone();
            Ok(())
        })
    }
    pub fn join(&mut self, parent: Id, child: Id) -> Result<Vec<u128>> {
        self.transaction(|s| {
            s.active(parent)?;
            let t = s
                .tasks
                .get(&child)
                .cloned()
                .ok_or(Error::Violation("unknown task handle"))?;
            if t.parent != Some(parent) || !t.completed || t.joined {
                return Err(Error::Violation("join disabled, consumed, or wrong owner"));
            }
            s.transfer(DEVICE_BASE + child, parent, &t.grants)?;
            s.tasks.get_mut(&child).unwrap().joined = true;
            s.event(parent, "join", Some(child), s.last.get(&child).copied());
            s.events.last_mut().unwrap().values = t.results.clone();
            s.events.last_mut().unwrap().grants = t.grants;
            Ok(t.results)
        })
    }
    fn fits(width: u16, value: u128) -> bool {
        matches!(width, 8 | 16 | 32 | 64 | 128) && (width == 128 || value < (1u128 << width))
    }
    fn schema(widths: &[u16]) -> Result<()> {
        if widths.len() > LIMIT {
            return Err(Error::Unsupported("tuple capacity"));
        }
        if widths.iter().any(|w| !Self::fits(*w, 0)) {
            return Err(Error::Invalid("tuple integer type"));
        }
        Ok(())
    }
    fn tuple(widths: &[u16], values: &[u128]) -> bool {
        widths.len() == values.len() && widths.iter().zip(values).all(|(w, v)| Self::fits(*w, *v))
    }
    pub fn cell(&mut self, actor: Id, width: u16, value: u128) -> Result<Id> {
        self.transaction(|s| {
            s.active(actor)?;
            if !Self::fits(width, value) {
                return Err(Error::Invalid("atomic integer representation"));
            }
            let id = s.fresh()?;
            let e = s.event(actor, "cell", Some(id), None);
            s.events[e].values = vec![value];
            s.cells.insert(
                id,
                Cell {
                    width,
                    value,
                    release: e,
                },
            );
            Ok(id)
        })
    }
    pub fn atomic_read(&mut self, actor: Id, cell: Id) -> Result<u128> {
        self.transaction(|s| {
            s.active(actor)?;
            let c = s
                .cells
                .get(&cell)
                .cloned()
                .ok_or(Error::Violation("unknown group cell"))?;
            s.event(actor, "atomic-read", Some(cell), Some(c.release));
            s.events.last_mut().unwrap().values = vec![c.value];
            Ok(c.value)
        })
    }
    pub fn atomic_write(&mut self, actor: Id, cell: Id, value: u128) -> Result<()> {
        self.transaction(|s| {
            s.active(actor)?;
            let c = s
                .cells
                .get(&cell)
                .ok_or(Error::Violation("unknown group cell"))?;
            if !Self::fits(c.width, value) {
                return Err(Error::Invalid("atomic value out of range"));
            }
            let e = s.event(actor, "atomic-write", Some(cell), None);
            s.events[e].values = vec![value];
            let c = s.cells.get_mut(&cell).unwrap();
            c.value = value;
            c.release = e;
            Ok(())
        })
    }
    pub fn cas(&mut self, actor: Id, cell: Id, old: u128, new: u128) -> Result<(u128, bool)> {
        self.transaction(|s| {
            s.active(actor)?;
            let c = s
                .cells
                .get(&cell)
                .cloned()
                .ok_or(Error::Violation("unknown group cell"))?;
            if !Self::fits(c.width, old) || !Self::fits(c.width, new) {
                return Err(Error::Invalid("atomic value out of range"));
            }
            let success = c.value == old;
            let e = s.event(actor, "cas", Some(cell), Some(c.release));
            s.events[e].values = vec![old, new, c.value, u128::from(success)];
            if success {
                let c = s.cells.get_mut(&cell).unwrap();
                c.value = new;
                c.release = e;
            }
            Ok((c.value, success))
        })
    }
    pub fn submit(
        &mut self,
        owner: Id,
        device: Id,
        direction: Direction,
        p: Pointer,
        length: u64,
    ) -> Result<Id> {
        self.transaction(|s| {
            s.active(owner)?;
            if device >= DEVICE_BASE || length == 0 {
                return Err(Error::Invalid("device or range"));
            }
            let end = p
                .offset
                .checked_add(length)
                .ok_or(Error::Violation("DMA range overflow"))?;
            if direction == Direction::Out {
                s.ledger.load(owner, p, 1, length)?;
            }
            let id = s.fresh()?;
            let actor = DEVICE_BASE + id;
            s.transfer(
                owner,
                actor,
                &[Grant {
                    allocation: p.allocation,
                    range: Range::new(p.offset, end)?,
                    share: Share::ONE,
                }],
            )?;
            s.tickets.insert(
                id,
                Ticket {
                    owner,
                    device,
                    actor,
                    pointer: p,
                    length,
                    direction,
                    completion: None,
                    visible: None,
                    finished: false,
                    cancel_requested: false,
                },
            );
            let e = s.event(owner, "submit", Some(id), None);
            s.events[e].memory = Some(MemoryEffect {
                allocation: p.allocation,
                offset: p.offset,
                width: length,
                bytes: vec![],
            });
            s.last.insert(actor, e);
            Ok(id)
        })
    }
    /// External transition of the declared development device model. Payload is an exact prefix.
    pub fn device_complete(
        &mut self,
        device: Id,
        ticket: Id,
        status: u16,
        count: u64,
        written: &[u8],
    ) -> Result<()> {
        self.transaction(|s| {
            let t = s
                .tickets
                .get(&ticket)
                .cloned()
                .ok_or(Error::Violation("stale completion instance"))?;
            if t.device != device || t.completion.is_some() || t.finished || count > t.length {
                return Err(Error::Violation("mismatched or repeated completion"));
            }
            if (t.direction == Direction::In && written.len() as u64 != count)
                || (t.direction == Direction::Out && !written.is_empty())
            {
                return Err(Error::Invalid(
                    "completion writes do not match count/direction",
                ));
            }
            if !written.is_empty() {
                s.ledger.store(t.actor, t.pointer, 1, written)?;
            }
            let e = s.event(t.actor, "device-completion", Some(ticket), None);
            s.events[e].values = vec![u128::from(status), u128::from(count)];
            if t.direction == Direction::In {
                s.events[e].memory = Some(MemoryEffect {
                    allocation: t.pointer.allocation,
                    offset: t.pointer.offset,
                    width: count,
                    bytes: written.to_vec(),
                });
            }
            s.tickets.get_mut(&ticket).unwrap().completion = Some((status, count, e));
            Ok(())
        })
    }
    pub fn timeout(&mut self, owner: Id, ticket: Id) -> Result<()> {
        self.transaction(|s| {
            s.active(owner)?;
            let t = s
                .tickets
                .get(&ticket)
                .ok_or(Error::Violation("unknown ticket"))?;
            if t.owner != owner || t.finished {
                return Err(Error::Violation("ticket owner or consumed"));
            }
            s.event(owner, "timeout", Some(ticket), None);
            Ok(())
        })
    }
    pub fn request_cancel(&mut self, owner: Id, ticket: Id) -> Result<()> {
        self.transaction(|s| {
            s.active(owner)?;
            let t = s
                .tickets
                .get_mut(&ticket)
                .ok_or(Error::Violation("unknown ticket"))?;
            if t.owner != owner || t.finished || t.completion.is_some() || t.cancel_requested {
                return Err(Error::Violation("cancellation request owner or state"));
            }
            t.cancel_requested = true;
            s.event(owner, "cancel-request", Some(ticket), None);
            Ok(())
        })
    }
    /// External confirmed quiescence, including any prefix actually written before cancellation.
    pub fn device_cancel(
        &mut self,
        device: Id,
        ticket: Id,
        status: u16,
        count: u64,
        written: &[u8],
    ) -> Result<()> {
        self.transaction(|s| {
            if !s.tickets.get(&ticket).is_some_and(|t| t.cancel_requested) {
                return Err(Error::Violation("cancellation not requested"));
            }
            s.device_complete(device, ticket, status, count, written)?;
            s.events.last_mut().unwrap().kind = "device-cancellation";
            Ok(())
        })
    }
    /// Development-model cache synchronization, enabled only by matched completion/quiescence.
    pub fn synchronize(&mut self, owner: Id, ticket: Id) -> Result<()> {
        self.transaction(|s| {
            s.active(owner)?;
            let t = s
                .tickets
                .get(&ticket)
                .cloned()
                .ok_or(Error::Violation("unknown ticket"))?;
            if t.owner != owner || t.finished {
                return Err(Error::Violation("ticket owner or consumed"));
            }
            let (_, _, e) = t
                .completion
                .ok_or(Error::Violation("device still pending"))?;
            let visibility = s.event(t.actor, "visibility", Some(ticket), Some(e));
            s.tickets.get_mut(&ticket).unwrap().visible = Some(visibility);
            Ok(())
        })
    }
    pub fn finish(&mut self, owner: Id, ticket: Id) -> Result<(u16, u64)> {
        self.transaction(|s| {
            s.active(owner)?;
            let t = s
                .tickets
                .get(&ticket)
                .cloned()
                .ok_or(Error::Violation("unknown ticket"))?;
            if t.owner != owner || t.finished || t.visible.is_none() {
                return Err(Error::Violation(
                    "pending grant, missing visibility, wrong owner or consumed ticket",
                ));
            }
            let (status, count, _) = t
                .completion
                .ok_or(Error::Violation("device still pending"))?;
            s.transfer(
                t.actor,
                owner,
                &[Grant {
                    allocation: t.pointer.allocation,
                    range: Range::new(t.pointer.offset, t.pointer.offset + t.length)?,
                    share: Share::ONE,
                }],
            )?;
            s.tickets.get_mut(&ticket).unwrap().finished = true;
            s.event(owner, "finish", Some(ticket), t.visible);
            s.events.last_mut().unwrap().values = vec![u128::from(status), u128::from(count)];
            Ok((status, count))
        })
    }
    pub fn exit_group(&mut self) -> Result<()> {
        self.transaction(|s| {
            s.active(0)?;
            if s.linear_outstanding(0)
                || s.tasks.values().any(|t| t.parent.is_some() && !t.joined)
                || s.holdings.keys().any(|(_, h)| *h != Holder::Actor(0))
            {
                return Err(Error::Violation(
                    "group lifetime has outstanding handles or ordinary grants",
                ));
            }
            s.event(0, "group-exit", None, None);
            s.live = false;
            s.cells.clear();
            Ok(())
        })
    }
}
