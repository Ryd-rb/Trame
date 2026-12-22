//! Instruction headers, register addressing, inline operations and service
//! IDs come from an installed Trame module. Cache only immutable fragments.
//! No data in a job or source can identify another guest to execute.
use super::{Result, hash, invariant, unknown};
use num_traits::ToPrimitive;
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts, Decl},
    machine::{Data, Effects, Machine},
};
pub const EMITTER: &[u8] = include_bytes!("../emit.trame");
pub const PIN: &str = "29765eaee355121b3ad6564a33bc698665f8b2d85b07c58575a4c15351cea6db";

#[derive(Clone, Copy)]
struct Part {
    n: usize,
    bits: [u8; 16],
    field: usize,
    width: usize,
    tail: u8,
}
impl Part {
    fn append(self, out: &mut Vec<u8>, arg: u64) -> Result<()> {
        let mut bytes = self.bits;
        if self.width != 0 {
            if self.width == 4 && arg > u32::MAX as u64 {
                return Err(invariant());
            }
            bytes[self.field..self.field + self.width]
                .copy_from_slice(&arg.to_le_bytes()[..self.width]);
        } else if arg != 0 {
            return Err(invariant());
        }
        out.extend_from_slice(&bytes[..self.n]);
        Ok(())
    }
}
pub struct Encoder {
    program: Module,
    contracts: Contracts,
    cache: BTreeMap<[u8; 3], Part>,
}
impl Encoder {
    pub fn new() -> Result<Self> {
        if hash(EMITTER) != PIN {
            return Err(invariant());
        }
        let program = Module::decode(EMITTER).map_err(|e| unknown("sys.emitter", e.0))?;
        let contract = Contract {
            inputs: vec![Type::integer("u64"); 3],
            outputs: ["u64", "u128", "u64", "u64", "u64"]
                .map(Type::integer)
                .to_vec(),
            ..Contract::default()
        };
        let contracts = Contracts::from([("sys_fragment_contract".to_owned(), contract)]);
        if program.name != "SysEmitter"
            || program.entry != "sys_fragment"
            || !matches!(program.decls.as_slice(),[Decl::Function(f)] if f.contract=="sys_fragment_contract")
        {
            return Err(invariant());
        }
        program
            .validate(&contracts)
            .map_err(|e| unknown("sys.emitter", e.0))?;
        Ok(Self {
            program,
            contracts,
            cache: BTreeMap::new(),
        })
    }
    fn fragment(&mut self, key: [u8; 3]) -> Result<Part> {
        if let Some(p) = self.cache.get(&key) {
            return Ok(*p);
        }
        let args = key
            .iter()
            .map(|&n| Data::integer("u64", n))
            .collect::<trame_systems_ir_provisional::Result<_>>()
            .map_err(|_| invariant())?;
        let mut m = Machine::new(
            self.program.clone(),
            &self.contracts,
            args,
            BTreeMap::new(),
            Effects::default(),
        )
        .map_err(|_| invariant())?;
        m.run_isolated(256)
            .map_err(|e| unknown("sys.fragment", e.0))?;
        let [
            Data::Int(_, n),
            Data::Int(_, bits),
            Data::Int(_, at),
            Data::Int(_, w),
            Data::Int(_, tail),
        ] = m.result(0).ok_or_else(invariant)?
        else {
            return Err(invariant());
        };
        let p = Part {
            n: n.to_usize().ok_or_else(invariant)?,
            bits: bits.to_u128().ok_or_else(invariant)?.to_le_bytes(),
            field: at.to_usize().ok_or_else(invariant)?,
            width: w.to_usize().ok_or_else(invariant)?,
            tail: tail.to_u8().ok_or_else(invariant)?,
        };
        if !(1..=16).contains(&p.n)
            || !matches!(p.width, 0 | 4 | 8)
            || p.field > p.n
            || p.width > p.n - p.field
            || p.bits[p.n..]
                .iter()
                .chain(&p.bits[p.field..p.field + p.width])
                .any(|&v| v != 0)
            || !matches!(p.tail, 0 | 139)
            || (p.tail != 0 && p.width != 0)
        {
            return Err(invariant());
        }
        self.cache.insert(key, p);
        Ok(p)
    }
    pub fn put(&mut self, code: &mut Vec<u8>, op: u8, a: u8, b: u8, arg: u64) -> Result<()> {
        let first = self.fragment([op, a, b])?;
        if first.tail == 0 {
            return first.append(code, arg);
        }
        let last = self.fragment([first.tail, op, 0])?;
        if last.tail != 0 {
            return Err(invariant());
        }
        first.append(code, 0)?;
        last.append(code, arg)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_native_fragments() {
        let mut e = Encoder::new().unwrap();
        let mut emit = |op, a, b, v| {
            let mut out = Vec::new();
            e.put(&mut out, op, a, b, v).unwrap();
            out.iter().map(|x| format!("{x:02x}")).collect::<String>()
        };
        assert_eq!(emit(0, 0, 0, 1), "48c70701000000");
        assert_eq!(emit(131, 0, 0, 0xfffffffb), "e8fbffffff");
        assert_eq!(emit(132, 0, 0, 0), "48837f1000");
        assert_eq!(emit(133, 0, 0, 0), "48ff4f1048ff4720");
        assert_eq!(emit(136, 0, 0, u64::MAX), "48b8ffffffffffffffff");
        assert_eq!(
            emit(9, 4, 4, 48),
            "488b87001000004823871010000048898730000000"
        );
        assert_eq!(
            emit(16, 3, 0, 80),
            "488b8700100000483b87101000000f92c00fb6c048898750000000"
        );
        assert_eq!(emit(16, 11, 0, 64), "b8100b0000ba400000000f0b");
        assert_eq!(emit(129, 2, 1, 112), "b881020100ba700000000f0b");
        assert_eq!(emit(130, 0, 0, 2), "b882000000ba020000000f0b");
        assert!(e.put(&mut vec![], 140, 0, 0, 0).is_err());
        assert!(e.put(&mut vec![], 135, 0, 0, 1 << 32).is_err());
    }
}
