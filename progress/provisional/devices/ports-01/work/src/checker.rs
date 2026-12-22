//! Independent modeled event checker. Does not call Host or source evaluator.
//! This is protocol replay, not an independent UM-S compiler/proof kernel.
use crate::{
    Result,
    model::{Buffer, Event, Port, Row},
};
use std::collections::{BTreeMap, BTreeSet};

pub struct Checked {
    pub buffers: BTreeMap<u64, Buffer>,
    pub outstanding: usize,
}
/// Fixed alarm fixture: normal read is zero; environment permits zero or one listed
/// gpio.input flip. The branch tests bit 7. A new empty model makes it unreachable.
/// No claim about any broader input/environment domain follows from this check.
pub fn alarm_coverage(allowed: &[(String, u8)]) -> Result<()> {
    if allowed
        .iter()
        .any(|(port, bit)| port == "gpio.input" && *bit == 7)
    {
        Ok(())
    } else {
        Err("coverage.unreachable-alarm-remove-branch".into())
    }
}
/// Independently bind an injected state bit to the subsequent read and model revision.
pub fn check_fault(
    witness: &Row,
    revision: &str,
    allowed: &[(String, u8)],
    observed: &Row,
) -> Result<()> {
    let Event::Fault {
        revision: subject,
        port,
        bit,
        before,
        after,
    } = &witness.event
    else {
        return Err("check.not-fault".into());
    };
    let Event::Port(read) = &observed.event else {
        return Err("check.not-read".into());
    };
    if subject != revision
        || !allowed.contains(&(port.clone(), *bit))
        || witness.tick == 0
        || witness.tick >= observed.tick
        || read.write
        || format!("{}.{}", read.device, read.port) != *port
        || u16::from(*bit) >= read.width
        || before ^ (1u128 << bit) != *after
        || read.value != *after
    {
        return Err("check.fault-model-or-state".into());
    }
    Ok(())
}
pub fn check(
    rows: &[Row],
    ports: &[Port],
    grants: &[&str],
    mut buffers: BTreeMap<u64, Buffer>,
) -> Result<Checked> {
    // Distinct representation: per-byte ticket ownership and separate ticket metadata.
    let mut owned: BTreeMap<(u64, usize), u64> = BTreeMap::new();
    let mut tickets = BTreeMap::new();
    let mut used = BTreeSet::new();
    let mut finished = BTreeMap::new();
    let mut cancelled = BTreeSet::new();
    let mut visible = BTreeSet::new();
    let mut last = 0;
    let mut io = 0;
    for row in rows {
        if row.tick <= last {
            return Err("check.tick-order".into());
        }
        last = row.tick;
        match &row.event {
            Event::Port(p) => {
                let signature = match (p.device.as_str(), p.port.as_str()) {
                    ("gpio", "input") => (false, 32),
                    ("gpio", "output") => (true, 32),
                    ("uart", "status") => (false, 8),
                    ("uart", "tx") => (true, 8),
                    ("timer", "counter") => (false, 64),
                    ("spi", "tx") => (true, 8),
                    ("spi", "status" | "rx") => (false, 8),
                    ("i2c", "control" | "address" | "tx") => (true, 8),
                    ("i2c", "status") => (false, 8),
                    ("adc", "control" | "channel") => (true, 8),
                    ("adc", "status") => (false, 8),
                    ("adc", "sample") => (false, 16),
                    _ => return Err("check.port".into()),
                };
                if !grants.contains(&p.device.as_str())
                    || signature != (p.write, p.width)
                    || p.value >= (1u128 << p.width)
                    || ports.get(io) != Some(p)
                {
                    return Err("check.port-contract".into());
                }
                io += 1;
            }
            Event::Submit {
                id,
                buffer,
                offset,
                len,
                inbound,
            } => {
                if !grants.contains(&"dma") || !used.insert(*id) || *id == 0 || *len == 0 {
                    return Err("check.submit".into());
                }
                let b = buffers.get(buffer).ok_or("check.buffer")?;
                if b.bytes.len() != b.initialized.len() {
                    return Err("check.buffer-shape".into());
                }
                let end = offset
                    .checked_add(*len)
                    .filter(|e| *e <= b.bytes.len())
                    .ok_or("check.bounds")?;
                for i in *offset..end {
                    if owned.insert((*buffer, i), *id).is_some() || (!inbound && !b.initialized[i])
                    {
                        return Err("check.loan".into());
                    }
                }
                tickets.insert(*id, (*buffer, *offset, *len, *inbound));
            }
            Event::Timeout(id) => {
                if !tickets.contains_key(id) {
                    return Err("check.stale".into());
                }
            }
            Event::CancelRequest(id) => {
                if !tickets.contains_key(id) || finished.contains_key(id) || !cancelled.insert(*id)
                {
                    return Err("check.cancel".into());
                }
            }
            Event::Cancelled(id) => {
                if !tickets.contains_key(id)
                    || !cancelled.contains(id)
                    || finished.insert(*id, (2, 0)).is_some()
                {
                    return Err("check.cancellation".into());
                }
            }
            Event::Complete {
                id,
                status,
                bytes,
                count,
            } => {
                let (buffer, start, size, input) = tickets.get(id).ok_or("check.stale")?;
                if count > size
                    || (*input && bytes.len() != *count)
                    || (!input && !bytes.is_empty())
                    || finished.insert(*id, (*status, *count)).is_some()
                {
                    return Err("check.completion".into());
                }
                if *input {
                    let b = buffers.get_mut(buffer).ok_or("check.buffer")?;
                    for (i, byte) in bytes.iter().enumerate() {
                        b.bytes[start + i] = *byte;
                        b.initialized[start + i] = true;
                    }
                }
            }
            Event::Visible(id) => {
                if !tickets.contains_key(id) || !finished.contains_key(id) || !visible.insert(*id) {
                    return Err("check.visibility".into());
                }
            }
            Event::Finish(id) => {
                if !visible.contains(id) || !finished.contains_key(id) {
                    return Err("check.premature-recovery".into());
                }
                let (buffer, start, len, _) = tickets.remove(id).ok_or("check.reused-ticket")?;
                for i in start..start + len {
                    if owned.remove(&(buffer, i)) != Some(*id) {
                        return Err("check.ownership".into());
                    }
                }
            }
            Event::Fault { .. } => return Err("check.fault-in-normal-ledger".into()),
        }
    }
    if io != ports.len() {
        return Err("check.missing-ports".into());
    }
    Ok(Checked {
        buffers,
        outstanding: tickets.len(),
    })
}
