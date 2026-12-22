//! Development bootstrap only. This host links two frozen UM-S modules and
//! manages their buffer capabilities. It does not interpret UM16 text or words.
#![forbid(unsafe_code)]
use num_traits::ToPrimitive;
use std::collections::{BTreeMap, BTreeSet};
use trame_systems_ir_provisional::{
    Error, Module, Result, Type,
    ir::{Contract, Contracts, Decl, Kind},
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

pub const COMPILER: &[u8] = include_bytes!("../encoder.trame");
pub const SCANNER: &[u8] = include_bytes!("../../../../../../stdlib/bytes/scan.trame");
pub const IMAGE_CAPACITY: usize = 264;
pub const RECORD_LIMIT: usize = 4 * 1024 * 1024;
const INTERPRETER_LIMIT: usize = 32 * 1024;
const STEP_LIMIT: u64 = 250_000;

fn registry() -> Contracts {
    let parse = |types: &str| {
        types
            .split_whitespace()
            .map(|ty| match ty {
                "ptr" => Type::Ptr,
                "bool" => Type::Bool,
                _ => Type::integer(ty),
            })
            .collect()
    };
    [
        ("byte_at", "ptr u64 u64", "u16"),
        ("line_end", "ptr u64 u64", "bool u64"),
        ("skip_horizontal", "ptr u64 u64", "u64"),
        ("short_word", "ptr u64 u64", "u64 u64"),
        ("decimal16", "ptr u64 u64", "bool u64 u16"),
        ("opcode", "u64", "u8"),
        ("operand", "ptr u64 u64", "bool u64 u16"),
        ("arguments", "ptr u64 u64 u8", "u8 u64 u32"),
        ("instruction", "ptr u64 u64", "u8 u64 u32"),
        ("word_at", "ptr u64", "ptr"),
        ("check_edges", "ptr u64", "u8 u64"),
        ("compile", "ptr u64 ptr u64", "u8 u64"),
    ]
    .into_iter()
    .map(|(name, ins, outs)| {
        (
            format!("{name}_contract"),
            Contract {
                inputs: parse(ins),
                outputs: parse(outs),
                ..Contract::default()
            },
        )
    })
    .collect()
}

fn link(compiler: &[u8], scanner: &[u8]) -> Result<(Module, Contracts)> {
    let contracts = registry();
    let mut m = Module::decode(compiler)?;
    let scan = Module::decode(scanner)?;
    if m.name != "Um16Encoder"
        || m.entry != "compile"
        || scan.name != "Scan"
        || scan.entry != "byte_at"
    {
        return Err(Error("bootstrap.module".into()));
    }
    m.validate(&contracts)?;
    scan.validate(&contracts)?;
    let mut imports = BTreeSet::new();
    for d in &mut m.decls {
        match d {
            Decl::Import(name, Kind::Procedure, contract) => {
                let target = scan.function(name)?;
                if target.contract != *contract || !imports.insert(name.clone()) {
                    return Err(Error("bootstrap.import".into()));
                }
                *d = Decl::Function(target.clone());
            }
            Decl::Function(_) => (),
            _ => return Err(Error("bootstrap.authority".into())),
        }
    }
    if imports.len() != scan.decls.len() || m.decls.len() != contracts.len() {
        return Err(Error("bootstrap.closure".into()));
    }
    m.validate(&contracts)?;
    Ok((m, contracts))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Translation {
    pub status: u8,
    /// Success length, source position, failing PC or required capacity.
    pub position: u64,
    pub ticks: u64,
    pub image: Option<Vec<u8>>,
}
impl Translation {
    pub fn diagnostic(&self) -> &'static str {
        match self.status {
            0 => "ok",
            1 => "source.header",
            2 => "source.opcode",
            3 => "source.operands",
            4 => "source.register",
            5 => "source.count",
            6 => "program.successor",
            7 => "program.fallthrough",
            8 => "destination.capacity",
            9 => "transport.size",
            10 => "schema.invalid",
            _ => "unresolved.bootstrap",
        }
    }
}

pub struct Bootstrap {
    module: Module,
    contracts: Contracts,
}
impl Bootstrap {
    pub fn installed() -> Result<Self> {
        let (module, contracts) = link(COMPILER, SCANNER)?;
        Ok(Self { module, contracts })
    }
    /// Only the installed, fully linked program and its explicit signature registry.
    pub fn linked(&self) -> (&Module, &Contracts) {
        (&self.module, &self.contracts)
    }
    pub fn interpret(&self, input: &[u8], capacity: usize) -> Result<Translation> {
        let machine = self.execute(input, capacity, STEP_LIMIT)?;
        let Some([Data::Int(_, code), Data::Int(_, pos)]) = machine.result(0) else {
            return Err(Error("bootstrap.results".into()));
        };
        let status = code
            .to_u8()
            .filter(|c| *c <= 10)
            .ok_or_else(|| Error("bootstrap.code".into()))?;
        let position = pos
            .to_u64()
            .ok_or_else(|| Error("bootstrap.position".into()))?;
        let image = if status == 0 {
            let buffer = machine
                .allocation(2)
                .ok_or_else(|| Error("bootstrap.output".into()))?;
            if position == 0 || position > capacity as u64 {
                return Err(Error("bootstrap.length".into()));
            }
            Some(buffer.bytes()[..position as usize].to_vec())
        } else {
            None
        };
        Ok(Translation {
            status,
            position,
            ticks: machine.tick(),
            image,
        })
    }
    pub fn execute(&self, input: &[u8], capacity: usize, budget: u64) -> Result<Machine> {
        if input.len() > RECORD_LIMIT {
            return Err(Error("unresolved.transport.size".into()));
        }
        if input.len() > INTERPRETER_LIMIT || capacity > IMAGE_CAPACITY || budget > STEP_LIMIT {
            return Err(Error("unresolved.interpreter-budget".into()));
        }
        let len = input.len() as u64;
        let size = capacity as u64;
        let ptr = |allocation| {
            Data::Ptr(Pointer {
                allocation,
                offset: 0,
            })
        };
        // Each pointer is live even for an empty slice. The spare byte is
        // inaccessible because its effect interval is empty.
        let source = if input.is_empty() {
            vec![0]
        } else {
            input.to_vec()
        };
        let mut machine = Machine::new(
            self.module.clone(),
            &self.contracts,
            vec![
                ptr(1),
                Data::integer("u64", len)?,
                ptr(2),
                Data::integer("u64", size)?,
            ],
            BTreeMap::from([
                (1, Allocation::owned(source, true, 1, 0)?),
                (
                    2,
                    Allocation::owned(vec![0xa5; capacity.max(1)], false, 8, 0)?,
                ),
            ]),
            Effects {
                reads: vec![
                    Range {
                        allocation: 1,
                        start: 0,
                        end: len,
                    },
                    Range {
                        allocation: 2,
                        start: 8,
                        end: size.max(8),
                    },
                ],
                writes: vec![Range {
                    allocation: 2,
                    start: 0,
                    end: size,
                }],
            },
        )?;
        machine.run_isolated(budget)?;
        Ok(machine)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_public_program() {
        let b = Bootstrap::installed().unwrap();
        let source = include_bytes!("../../../../../../examples/split.trame");
        let result = b.interpret(source, IMAGE_CAPACITY).unwrap();
        let trame_wire::Record::Program(program) =
            trame_wire::parse_record(trame_wire::Kind::Program, source)
                .unwrap()
                .record()
                .clone()
        else {
            panic!()
        };
        assert_eq!(result.status, 0, "{result:?}");
        assert_eq!(result.image.unwrap(), trame_encode::emit(&program).unwrap());
    }
}
