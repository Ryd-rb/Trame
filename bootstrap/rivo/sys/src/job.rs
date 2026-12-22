//! Invocation grants are byte prefixes. Represent initialization per byte
//! during execution and expose the compact prefix only when lossless.
use super::{Error, Image, Int, Result, Type, invariant, reject, unknown};
use num_bigint::BigInt;
use num_traits::ToPrimitive;
use trame_wire::compact::{self, Value, value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Fuel,
    Overflow,
    DivisionByZero,
    Shift,
    Cast,
    Identity,
    Bounds,
    Alignment,
    Grant,
    Uninitialized,
    Boolean,
    Profile,
    Depth,
}
pub type Step<T> = std::result::Result<T, Fault>;
impl Fault {
    fn label(self) -> Result<&'static str> {
        Ok(match self {
            Self::Fuel => "fuel",
            Self::Overflow => "overflow",
            Self::DivisionByZero => "division-by-zero",
            Self::Shift => "shift",
            Self::Cast => "cast",
            Self::Identity => "identity",
            Self::Bounds => "bounds",
            Self::Alignment => "alignment",
            Self::Grant => "grant",
            Self::Uninitialized => "uninitialized",
            Self::Boolean => "boolean",
            Self::Profile => return Err(invariant()),
            Self::Depth => return Err(unknown("sys.depth", "monitor call stack exhausted")),
        })
    }
}
pub fn integer(t: Int, bits: u128) -> BigInt {
    t.wrap(BigInt::from(bits))
}
pub fn bits(t: Int, n: BigInt) -> Step<u128> {
    Int {
        signed: false,
        width: t.width,
    }
    .wrap(n)
    .to_u128()
    .ok_or(Fault::Profile)
}
pub fn pointer(id: u64, offset: u64) -> u128 {
    u128::from(id) | (u128::from(offset) << 64)
}
pub fn raw_pointer(ptr: u128) -> (usize, u64) {
    (ptr as u64 as usize, (ptr >> 64) as u64)
}

fn shape() -> Error {
    reject(
        "job.shape",
        "expected exact rivo.job/1 and typed invocation",
    )
}
pub(crate) fn record(bytes: &[u8]) -> Result<Value> {
    if bytes.len() > compact::LIMIT {
        return Err(unknown("sys.size", "compact record exceeds 4 MiB"));
    }
    if !bytes.starts_with(b"!1 ") {
        return Err(reject("sys.transport", "expected !1 record"));
    }
    super::budget::bounded(bytes)?;
    compact::parse(bytes).map_err(|e| {
        if e.code == "transport.size" || e.code == "transport.depth" {
            unknown("sys.size", e.detail)
        } else {
            reject("sys.transport", e.detail)
        }
    })
}
pub(crate) fn hex(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 2);
    for &b in data {
        const DIGIT: &[u8] = b"0123456789abcdef";
        out.push(DIGIT[(b >> 4) as usize] as char);
        out.push(DIGIT[(b & 15) as usize] as char);
    }
    out
}
pub(crate) fn decode(s: &str) -> Result<Vec<u8>> {
    let digit = |b| match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        _ => Err(shape()),
    };
    let (pairs, end) = s.as_bytes().as_chunks::<2>();
    if !end.is_empty() {
        return Err(shape());
    }
    pairs
        .iter()
        .map(|&[a, b]| Ok((digit(a)? << 4) | digit(b)?))
        .collect()
}

pub struct Buffer {
    pub bytes: Vec<u8>,
    pub ready: Vec<bool>,
    original: Vec<u8>,
    pub read: usize,
    pub write: usize,
}

impl Buffer {
    fn parse(row: &Value, total: &mut usize) -> Result<Self> {
        let [n, initial, r, w] = row.as_array().ok_or_else(shape)?.as_slice() else {
            return Err(shape());
        };
        let size = |n: &Value| usize::try_from(n.as_u64().ok_or_else(shape)?).map_err(|_| shape());
        let (cap, read, write) = (size(n)?, size(r)?, size(w)?);
        if cap > compact::LIMIT - *total {
            return Err(unknown("job.capacity", "aggregate storage exceeds 4 MiB"));
        }
        *total += cap;
        let original = decode(initial.as_str().ok_or_else(shape)?)?;
        if read > cap || write > cap || original.len() > cap {
            return Err(reject("job.grant", "invalid prefix length"));
        }
        let mut bytes = vec![0; cap];
        let mut ready = vec![false; cap];
        bytes[..original.len()].copy_from_slice(&original);
        ready[..original.len()].fill(true);
        Ok(Self {
            bytes,
            ready,
            original,
            read,
            write,
        })
    }
    fn publish(&self, commit: bool) -> Result<Value> {
        let end = self
            .ready
            .iter()
            .position(|&v| !v)
            .unwrap_or(self.ready.len());
        if self.ready[end..].iter().any(|&v| v) {
            return Err(unknown(
                "result.sparse",
                "initialization cannot be represented by one prefix",
            ));
        }
        let bytes = if commit {
            &self.bytes[..end]
        } else {
            &self.original
        };
        Ok(value!([
            self.bytes.len(),
            hex(bytes),
            self.read,
            self.write
        ]))
    }
}

pub struct Job {
    pub buffers: Vec<Buffer>,
    pub args: Vec<u128>,
    pub fuel: u64,
}
impl Job {
    pub fn parse(image: &Image, raw: &[u8]) -> Result<Self> {
        let root = record(raw)?;
        if root.as_object().is_none_or(|o| o.len() != 4)
            || root["format"].as_str() != Some("rivo.job/1")
        {
            return Err(shape());
        }
        let fuel = root["fuel"].as_u64().ok_or_else(shape)?;
        let rows = root["buffers"].as_array().ok_or_else(shape)?;
        if rows.len() > 1024 || fuel > 65536 {
            return Err(unknown(
                "job.limit",
                "buffer count or fuel exceeds the monitor profile",
            ));
        }
        let mut total = 0;
        let buffers = rows
            .iter()
            .map(|v| Buffer::parse(v, &mut total))
            .collect::<Result<Vec<_>>>()?;
        let inputs = root["args"].as_array().ok_or_else(shape)?;
        if inputs.len() != image.inputs.len() {
            return Err(reject("job.arity", "wrong entry argument count"));
        }
        let mut args = Vec::new();
        for (v, t) in inputs.iter().zip(&image.inputs) {
            let slot = match (v.as_array().ok_or_else(shape)?.as_slice(), t) {
                ([k, n], Type::Int(t)) if k.as_str() == Some("int") => {
                    let s = n.as_str().ok_or_else(shape)?;
                    if s.len() > 40 {
                        return Err(reject("job.integer", "out of range"));
                    }
                    let n = t.decimal(s).map_err(|e| reject("job.integer", e.0))?;
                    bits(*t, n).map_err(|_| invariant())?
                }
                ([k, n], Type::Bool) if k.as_str() == Some("bool") => {
                    u128::from(n.as_bool().ok_or_else(shape)?)
                }
                ([k, i, pos], Type::Ptr) if k.as_str() == Some("ptr") => {
                    let index = i.as_u64().ok_or_else(shape)?;
                    let offset = pos.as_u64().ok_or_else(shape)?;
                    let valid = usize::try_from(index)
                        .ok()
                        .and_then(|i| buffers.get(i))
                        .is_some_and(|b| offset <= b.bytes.len() as u64);
                    if !valid {
                        return Err(reject("job.pointer", "ungranted index or position"));
                    }
                    pointer(index, offset)
                }
                _ => return Err(shape()),
            };
            args.push(slot)
        }
        Ok(Self {
            buffers,
            args,
            fuel,
        })
    }
    pub fn finish(
        &self,
        image: &Image,
        trace: &[usize],
        outcome: Step<Vec<u128>>,
    ) -> Result<Vec<u8>> {
        let (status, returns) = match outcome {
            Err(e) => (e.label()?, vec![]),
            Ok(words) => {
                if words.len() != image.outputs.len() {
                    return Err(invariant());
                }
                let mut out = Vec::new();
                for (&v, t) in words.iter().zip(&image.outputs) {
                    out.push(match t {
                        Type::Bool if v <= 1 => value!(["bool", v != 0]),
                        Type::Ptr => {
                            let (id, offset) = raw_pointer(v);
                            if self
                                .buffers
                                .get(id)
                                .is_none_or(|b| offset > b.bytes.len() as u64)
                            {
                                return Err(invariant());
                            }
                            value!(["ptr", id, offset])
                        }
                        Type::Int(t) if t.width == 128 || v >> t.width == 0 => {
                            value!(["int", integer(*t, v).to_string()])
                        }
                        _ => return Err(invariant()),
                    })
                }
                ("ok", out)
            }
        };
        let buffers = self
            .buffers
            .iter()
            .map(|b| b.publish(status == "ok"))
            .collect::<Result<Vec<_>>>()?;
        if trace.len() * 4
            + buffers.len() * 5
            + returns
                .iter()
                .map(|r| r.as_array().map_or(0, |row| 1 + row.len()))
                .sum::<usize>()
            + 7
            > 250_000
        {
            return Err(unknown(
                "result.limit",
                "trace exceeds compact value budget",
            ));
        }
        let rows = trace
            .iter()
            .map(|&i| image.sites.get(i).map(|s| &s.name).ok_or_else(invariant))
            .collect::<Result<Vec<_>>>()?;
        if rows
            .iter()
            .flat_map(|row| row.iter())
            .map(String::len)
            .sum::<usize>()
            > compact::LIMIT
        {
            return Err(unknown("result.limit", "trace exceeds 4 MiB"));
        }
        compact::to_vec(
            &value!({"buffers":buffers,"format":"rivo.result/1","returns":returns,
            "status":status,"ticks":trace.len(),"trace":rows}),
        )
        .map_err(|e| unknown("result.limit", e.detail))
    }
}
