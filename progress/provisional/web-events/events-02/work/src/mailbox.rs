//! Structural input mailbox decoding. Instance/generation checks remain at admission.
use crate::{App, Error, Result, Trigger};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Record {
    Init,
    Suspend,
    Resume,
    Dispose,
    Route {
        index: usize,
        bad: bool,
        payload: Vec<u8>,
    },
    Completion {
        capability: usize,
        ticket: u32,
        status: u16,
    },
}
pub fn decode(app: &App, tag: u32, bytes: &[u8]) -> Result<Record> {
    let bad = || Error("invalid mailbox tag, length or payload".into());
    if bytes.len() < 8 || bytes.len() as u64 > u64::from(app.bounds.input) {
        return Err(bad());
    }
    let read = |o| u32::from_le_bytes(bytes[o..o + 4].try_into().expect("bounded header"));
    if read(0) != tag || u64::from(read(4)) + 8 != bytes.len() as u64 {
        return Err(bad());
    }
    let p = &bytes[8..];
    if (1..=4).contains(&tag) {
        if !p.is_empty() {
            return Err(bad());
        }
        return Ok(match tag {
            1 => Record::Init,
            2 => Record::Suspend,
            3 => Record::Resume,
            _ => Record::Dispose,
        });
    }
    if (256..65536).contains(&tag) {
        let index = ((tag - 256) / 2) as usize;
        let route = app.routes.get(index).ok_or_else(bad)?;
        let is_bad = tag % 2 == 1;
        let valid = if is_bad {
            route.bad.is_some() && p.is_empty()
        } else {
            match route.trigger {
                Trigger::Hex | Trigger::Decimal => p.len() == 2,
                Trigger::Activate => p.is_empty(),
                Trigger::Toggle => p.len() == 1 && p[0] <= 1,
            }
        };
        if !valid {
            return Err(bad());
        }
        return Ok(Record::Route {
            index,
            bad: is_bad,
            payload: p.to_vec(),
        });
    }
    if tag >= 65536 {
        let capability = (tag - 65536) as usize;
        if capability >= app.capabilities.len() || p.len() != 6 {
            return Err(bad());
        }
        let ticket = u32::from_le_bytes(p[..4].try_into().expect("bounded ticket"));
        let status = u16::from_le_bytes(p[4..].try_into().expect("bounded status"));
        if ticket == 0 || status > 5 {
            return Err(bad());
        }
        return Ok(Record::Completion {
            capability,
            ticket,
            status,
        });
    }
    Err(bad())
}
