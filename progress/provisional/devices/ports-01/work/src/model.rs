use crate::{MODEL, Result, contracts};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub device: String,
    pub port: String,
    pub write: bool,
    pub width: u16,
    pub value: u128,
}
impl Port {
    pub fn new(device: &str, port: &str, write: bool, width: u16, value: u128) -> Self {
        Self {
            device: device.into(),
            port: port.into(),
            write,
            width,
            value,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Port(Port),
    Submit {
        id: u64,
        buffer: u64,
        offset: usize,
        len: usize,
        inbound: bool,
    },
    Timeout(u64),
    CancelRequest(u64),
    Complete {
        id: u64,
        status: u16,
        bytes: Vec<u8>,
        count: usize,
    },
    Cancelled(u64),
    Visible(u64),
    Finish(u64),
    Fault {
        revision: String,
        port: String,
        bit: u8,
        before: u128,
        after: u128,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub tick: u64,
    pub event: Event,
}
#[derive(Clone, Debug)]
pub struct Buffer {
    pub bytes: Vec<u8>,
    pub initialized: Vec<bool>,
}
#[derive(Clone, Debug)]
struct Loan {
    buffer: u64,
    offset: usize,
    len: usize,
    inbound: bool,
    complete: Option<(u16, usize)>,
    visible: bool,
    cancel_requested: bool,
}
#[derive(Clone, Debug)]
pub struct FaultModel {
    pub revision: String,
    pub allowed: BTreeSet<(String, u8)>,
}
impl FaultModel {
    pub fn inject(&self, host: &mut Host, port: &str, bit: u8, tick: u64) -> Result<()> {
        if host.last_tick().checked_add(1) != Some(tick) {
            return Err("fault.tick".into());
        }
        if !self.allowed.contains(&(port.into(), bit)) {
            return Err("fault.inapplicable-model".into());
        }
        let next = host.script.front_mut().ok_or("fault.no-transition")?;
        if next.write
            || format!("{}.{}", next.device, next.port) != port
            || u16::from(bit) >= next.width
        {
            return Err("fault.location".into());
        }
        let before = next.value;
        next.value ^= 1u128 << bit;
        let after = next.value;
        host.faults.push(Row {
            tick,
            event: Event::Fault {
                revision: self.revision.clone(),
                port: port.into(),
                bit,
                before,
                after,
            },
        });
        Ok(())
    }
}
/// All authority, inputs and schedules are supplied explicitly. Never accesses a device.
pub struct Host {
    pub model: &'static str,
    grants: BTreeSet<String>,
    script: VecDeque<Port>,
    buffers: BTreeMap<u64, Buffer>,
    loans: BTreeMap<u64, Loan>,
    next: u64,
    pub normal: Vec<Row>,
    pub faults: Vec<Row>,
    pub external: VecDeque<Event>,
}
impl Host {
    pub fn last_tick(&self) -> u64 {
        self.normal
            .last()
            .map_or(0, |r| r.tick)
            .max(self.faults.last().map_or(0, |r| r.tick))
    }
    pub fn new(grants: &[&str], script: Vec<Port>) -> Self {
        Self {
            model: MODEL,
            grants: grants.iter().map(|s| (*s).into()).collect(),
            script: script.into(),
            buffers: BTreeMap::new(),
            loans: BTreeMap::new(),
            next: 1,
            normal: vec![],
            faults: vec![],
            external: VecDeque::new(),
        }
    }
    pub fn buffer(&mut self, id: u64, bytes: Vec<u8>, initialized: Vec<bool>) -> Result<()> {
        if bytes.is_empty()
            || bytes.len() > 4096
            || bytes.len() != initialized.len()
            || self.buffers.contains_key(&id)
        {
            return Err("buffer.shape-or-identity".into());
        }
        self.buffers.insert(id, Buffer { bytes, initialized });
        Ok(())
    }
    pub fn port(
        &mut self,
        device: &str,
        port: &str,
        write: bool,
        width: u16,
        value: Option<u128>,
        tick: u64,
    ) -> Result<u128> {
        if tick <= self.last_tick() || write != value.is_some() {
            return Err("port.tick-or-value-shape".into());
        }
        if self.model != MODEL || !self.grants.contains(device) {
            return Err("capability.missing-or-model".into());
        }
        let registry = contracts();
        let (direction, ty) = registry
            .get(&format!("{device}_v1"))
            .and_then(|c| c.ports.get(port))
            .ok_or("port.unbound")?;
        if *direction != write || ty.width != width {
            return Err("port.direction-or-width".into());
        }
        let expected = self.script.front().ok_or("port.unscheduled")?;
        let actual = Port::new(device, port, write, width, value.unwrap_or(expected.value));
        if &actual != expected || (width < 128 && actual.value >= (1u128 << width)) {
            return Err("port.order-or-value".into());
        }
        let answer = actual.value;
        self.script.pop_front();
        self.normal.push(Row {
            tick,
            event: Event::Port(actual),
        });
        Ok(answer)
    }
    pub fn script_done(&self) -> bool {
        self.script.is_empty()
    }
    pub fn submit(
        &mut self,
        buffer: u64,
        offset: usize,
        len: usize,
        inbound: bool,
        tick: u64,
    ) -> Result<u64> {
        if tick <= self.last_tick() {
            return Err("transition.tick".into());
        }
        if !self.grants.contains("dma") || self.model != MODEL {
            return Err("capability.dma".into());
        }
        let b = self.buffers.get(&buffer).ok_or("buffer.missing")?;
        let end = offset
            .checked_add(len)
            .filter(|e| *e <= b.bytes.len())
            .ok_or("loan.bounds")?;
        if len == 0
            || self
                .loans
                .values()
                .any(|l| l.buffer == buffer && offset < l.offset + l.len && l.offset < end)
        {
            return Err("loan.conflict-or-empty".into());
        }
        if !inbound && b.initialized[offset..end].iter().any(|v| !v) {
            return Err("loan.uninitialized-outbound".into());
        }
        let id = self.next;
        self.next = self.next.checked_add(1).ok_or("ticket.exhausted")?;
        self.loans.insert(
            id,
            Loan {
                buffer,
                offset,
                len,
                inbound,
                complete: None,
                visible: false,
                cancel_requested: false,
            },
        );
        self.normal.push(Row {
            tick,
            event: Event::Submit {
                id,
                buffer,
                offset,
                len,
                inbound,
            },
        });
        Ok(id)
    }
    pub fn transition(&mut self, event: Event, tick: u64) -> Result<()> {
        if tick <= self.last_tick() {
            return Err("transition.tick".into());
        }
        let id = match &event {
            Event::Timeout(id)
            | Event::CancelRequest(id)
            | Event::Cancelled(id)
            | Event::Visible(id) => *id,
            Event::Complete { id, .. } => *id,
            _ => return Err("external.kind".into()),
        };
        let l = self.loans.get_mut(&id).ok_or("ticket.stale")?;
        match &event {
            Event::Timeout(_) => (),
            Event::CancelRequest(_) if l.complete.is_none() && !l.cancel_requested => {
                l.cancel_requested = true
            }
            Event::Cancelled(_) if l.cancel_requested && l.complete.is_none() => {
                l.complete = Some((2, 0))
            }
            Event::Visible(_) if l.complete.is_some() && !l.visible => l.visible = true,
            Event::Complete {
                status,
                bytes,
                count,
                ..
            } if l.complete.is_none() => {
                if *count > l.len
                    || (l.inbound && bytes.len() != *count)
                    || (!l.inbound && !bytes.is_empty())
                {
                    return Err("completion.count-or-payload".into());
                }
                if l.inbound {
                    let b = self.buffers.get_mut(&l.buffer).unwrap();
                    b.bytes[l.offset..l.offset + count].copy_from_slice(bytes);
                    b.initialized[l.offset..l.offset + count].fill(true);
                }
                l.complete = Some((*status, *count));
            }
            _ => return Err("completion.order".into()),
        }
        self.normal.push(Row { tick, event });
        Ok(())
    }
    pub fn finish(&mut self, id: u64, tick: u64) -> Result<(u16, usize)> {
        if tick <= self.last_tick() {
            return Err("transition.tick".into());
        }
        let l = self.loans.get(&id).ok_or("ticket.stale")?;
        let answer = l
            .complete
            .filter(|_| l.visible)
            .ok_or("finish.not-complete-and-visible")?;
        self.loans.remove(&id);
        self.normal.push(Row {
            tick,
            event: Event::Finish(id),
        });
        Ok(answer)
    }
    /// Full-byte access remains excluded until finish, including after timeout/completion.
    pub fn cpu_read(&self, buffer: u64, offset: usize, len: usize) -> Result<&[u8]> {
        let b = self.buffers.get(&buffer).ok_or("buffer.missing")?;
        let end = offset
            .checked_add(len)
            .filter(|e| *e <= b.bytes.len())
            .ok_or("cpu.bounds")?;
        if self
            .loans
            .values()
            .any(|l| l.buffer == buffer && offset < l.offset + l.len && l.offset < end)
        {
            return Err("cpu.device-outstanding".into());
        }
        if b.initialized[offset..end].iter().any(|v| !v) {
            return Err("cpu.uninitialized".into());
        }
        Ok(&b.bytes[offset..end])
    }
    pub fn handoff(&self, buffer: u64, offset: usize, len: usize) -> Result<()> {
        self.cpu_read(buffer, offset, len).map(|_| ())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Prediction {
    OutOfRange,
    Unavailable,
    Bounded { microjoules: u64, uncertainty: u64 },
}
pub fn energy(temperature: i32, calibrated: Option<(i32, i32, u64, u64)>) -> Prediction {
    match calibrated {
        Some((lo, hi, value, error)) if lo <= temperature && temperature <= hi => {
            Prediction::Bounded {
                microjoules: value,
                uncertainty: error,
            }
        }
        Some(_) => Prediction::OutOfRange,
        None => Prediction::Unavailable,
    }
}
