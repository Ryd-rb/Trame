//! Host-side development check for one exact, ordered compiler input set.
//! Derive the target independently of the guest's hash table and copy loop.
use std::collections::BTreeMap;
use std::ops::Range;
use trame_bootstrap::{Bootstrap, CORE_MODULES, linker_frontend};
use trame_systems_ir_provisional::{
    Module,
    ir::{Contracts, Decl, Kind},
};
use trame_wire::{Artifact, compact};

pub struct Frozen {
    pub source: Vec<u8>,
    pub lengths: Vec<u8>,
    expected: Vec<u8>,
    contracts: Contracts,
}

fn signatures() -> Contracts {
    let (_, mut combined) = linker_frontend().expect("trusted linker closure");
    let encoder = Bootstrap::installed().expect("encoder");
    for extra in [
        encoder.linked().1.clone(),
        trame_hash_checks::contracts("hash_map"),
    ] {
        for (name, contract) in extra {
            if let Some(old) = combined.get(&name) {
                assert_eq!(old.inputs, contract.inputs, "{name}");
                assert_eq!(old.outputs, contract.outputs, "{name}");
                assert_eq!(old.ports, contract.ports, "{name}");
            } else {
                combined.insert(name, contract);
            }
        }
    }
    combined
}

// On decoded UM-S roots only the declaration field can contain lists.
// The outer list has one child list for each complete declaration.
fn spans(bytes: &[u8]) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let (mut depth, mut start) = (0usize, 0);
    let (mut quoted, mut escape) = (false, false);
    for (i, &byte) in bytes.iter().enumerate() {
        if quoted {
            if escape {
                escape = false
            } else if byte == b'\\' {
                escape = true
            } else if byte == b'\'' {
                quoted = false
            }
        } else if byte == b'\'' {
            quoted = true;
        } else if byte == b'[' {
            if depth == 1 {
                start = i
            }
            depth += 1;
        } else if byte == b']' {
            depth = depth.checked_sub(1).expect("decoded delimiter");
            if depth == 1 {
                ranges.push(start..i + 1)
            }
        }
    }
    assert!(depth == 0 && !quoted && !escape && !ranges.is_empty());
    ranges
}

pub fn frozen() -> Frozen {
    use std::fmt::Write;
    let contracts = signatures();
    let mut expected = Vec::new();
    let mut source = Vec::new();
    let mut lengths = Vec::new();
    let mut pins = String::from("module\tbytes\tsha256\n");
    let mut definitions = BTreeMap::new();
    let mut imports = Vec::new();
    let root = CORE_MODULES.last().expect("last input").1;
    let envelope = spans(root);
    expected.extend_from_slice(&root[..envelope[0].start]);
    for &(name, raw) in CORE_MODULES {
        let artifact = Artifact::from_bytes("source", raw).unwrap();
        writeln!(pins, "{name}\t{}\t{}", artifact.bytes, artifact.sha256).unwrap();
        lengths.extend_from_slice(&(raw.len() as u64).to_le_bytes());
        source.extend_from_slice(raw);
        let module = Module::decode(raw).expect("compiler input");
        assert_eq!(module.name, name);
        module
            .validate(&contracts)
            .expect("standalone input signature");
        let parsed = compact::parse(raw).unwrap();
        let ranges = spans(raw);
        assert_eq!(ranges.len(), module.decls.len());
        for (i, (d, range)) in module.decls.iter().zip(ranges).enumerate() {
            let bytes = &raw[range];
            let mut element = b"!1 ".to_vec();
            element.extend_from_slice(bytes);
            assert_eq!(compact::parse(&element).unwrap(), parsed["decls"][i]);
            match d {
                Decl::Function(f) => {
                    if !definitions.is_empty() {
                        expected.push(b' ')
                    }
                    assert_eq!(f.contract, format!("{}_contract", f.name));
                    assert!(
                        definitions
                            .insert(f.name.clone(), f.contract.clone())
                            .is_none()
                    );
                    expected.extend_from_slice(bytes);
                }
                Decl::Import(symbol, Kind::Procedure, contract) => {
                    imports.push((symbol.clone(), contract.clone()));
                }
                _ => panic!("unsupported installed service or static"),
            }
        }
    }
    assert_eq!(
        pins,
        include_str!("inputs.tsv"),
        "check the exact input revision before rebuilding"
    );
    assert_eq!(definitions.len(), contracts.len());
    for (name, contract) in imports {
        assert_eq!(definitions.get(&name), Some(&contract), "{name}");
    }
    expected.extend_from_slice(&root[envelope.last().unwrap().end..]);
    Frozen {
        source,
        lengths,
        expected,
        contracts,
    }
}

impl Frozen {
    pub fn check(&self, candidate: &[u8]) -> Result<(Module, &Contracts), String> {
        if self.expected != candidate {
            let at = self
                .expected
                .iter()
                .zip(candidate)
                .position(|(a, b)| a != b)
                .unwrap_or(self.expected.len().min(candidate.len()));
            return Err(format!(
                "link byte {at}, expected {:?}, received {:?}",
                self.expected.get(at),
                candidate.get(at)
            ));
        }
        let m = Module::decode(candidate).map_err(|e| e.to_string())?;
        m.validate(&self.contracts).map_err(|e| e.to_string())?;
        if m.name != "CoreLinker"
            || m.entry != "link_core"
            || m.decls.len() != self.contracts.len()
            || !m.decls.iter().all(|d| matches!(d, Decl::Function(_)))
        {
            return Err("unclosed compiler".into());
        }
        Ok((m, &self.contracts))
    }
}
