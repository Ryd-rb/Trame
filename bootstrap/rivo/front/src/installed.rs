//! Exact installed signature registry. Shared by stage zero and differential tests.
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts, Decl, Kind},
};

pub fn kernel() -> (Module, Contracts) {
    let (reader, registry) = trame_bootstrap::flow_frontend().unwrap();
    let mut m = Module::decode(include_bytes!("../front.trame")).unwrap();
    assert_eq!((&*m.name, &*m.entry), ("RivoFront", "front_run"));
    let types = |s: &str| {
        s.split_whitespace()
            .map(|t| match t {
                "ptr" => Type::Ptr,
                "bool" => Type::Bool,
                _ => Type::integer(t),
            })
            .collect()
    };
    let mut contracts = Contracts::new();
    for (name, ins, outs) in [
        ("field_contract", "ptr u64 u64", "u64"),
        ("assign_contract", "ptr u64 u64 u64", ""),
        ("provider_contract", "ptr u64 u64 u64 u64", "u64 u64"),
        ("bind_all_contract", "ptr u64", "u64 u64"),
        ("lookup_contract", "ptr u64 u64", "u64 u64"),
        ("linear_contract", "ptr u64 u64", "u64 u64"),
        ("check_site_contract", "ptr u64", "u64"),
        ("summarize_contract", "ptr", ""),
        ("front_run_contract", "ptr u64", "u64 u64"),
    ] {
        assert!(
            contracts
                .insert(
                    name.into(),
                    Contract {
                        inputs: types(ins),
                        outputs: types(outs),
                        ..Default::default()
                    }
                )
                .is_none()
        );
    }
    for n in ["slot", "get_word", "set_word"] {
        let f = reader.function(n).unwrap();
        contracts.insert(f.contract.clone(), registry[&f.contract].clone());
    }
    m.validate(&contracts).unwrap();
    for d in &mut m.decls {
        if let Decl::Import(n, k, c) = d {
            assert_eq!(k, &Kind::Procedure);
            assert!(matches!(n.as_str(), "get_word" | "set_word"));
            let f = reader.function(n).unwrap();
            assert_eq!(&f.contract, c);
            *d = Decl::Function(f.clone());
        }
    }
    m.decls
        .push(Decl::Function(reader.function("slot").unwrap().clone()));
    assert_eq!(m.decls.len(), contracts.len());
    m.validate(&contracts).unwrap();
    (m, contracts)
}
