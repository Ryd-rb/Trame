//! Replay exactly the finite predicates in the installed executable. Use
//! nested loops, independently of the checker's mixed-radix enumeration.
use std::fmt::Write;
use trame_finite::Report;
use trame_systems_ir_provisional::{Module, Type, ir::Decl};

/// Test-only adapters to the ordinary checked native machine. Each public
/// invocation receives fresh loan identities and the same remaining fuel.
pub fn shadow(plan: &mut String, module: &Module) {
    let mut out = String::from(
        "#[cfg(all(test,feature=\"reference\"))] #[allow(non_snake_case,clippy::all)] mod shadow{use trame_native::{Fault,Machine,Region,program};\n",
    );
    for decl in &module.decls {
        let Decl::Function(f) = decl else {
            unreachable!()
        };
        let name = &f.name;
        if !plan.contains(&format!("shadow::v_{name}(")) {
            continue;
        }
        let result = if f.outputs.is_empty() { "()" } else { "(i32,)" };
        write!(out, "pub fn v_{name}(fuel:&mut u64").unwrap();
        let mut params = String::new();
        let mut loans = String::new();
        let mut locals = String::new();
        let mut slot = 0;
        for (i, t) in f.inputs.iter().enumerate() {
            let ty = match t {
                Type::Ptr => {
                    write!(loans, "Region::owned(b{i}.as_flattened_mut(),4)?,").unwrap();
                    write!(locals, "let b{i}=vm.base({slot})?;").unwrap();
                    slot += 1;
                    "&mut [[u8;4]]"
                }
                Type::Int(_) => "i32",
                Type::Bool => "bool",
                _ => unreachable!(),
            };
            write!(out, ",b{i}:{ty}").unwrap();
            write!(params, ",b{i}").unwrap();
        }
        writeln!(
            out,
            ")->Result<{result},Fault>{{
            let mut arrays=[{loans}];
            let mut vm=Machine::<false>::new(&mut arrays,*fuel)?;
            {locals}
            let result=program::v_{name}(&mut vm{params});
            *fuel-=vm.ticks();
            result
        }}"
        )
        .unwrap();
    }
    out.push_str("}\n");
    plan.push_str(&out);
}
pub fn emit(plan: &mut String, claims: &Report) {
    plan.push_str("#[allow(clippy::all)] pub fn replay()->Result<(),String>{\n");
    for claim in &claims.claims {
        let name = &claim.function;
        // Already checked as a source symbol by the kernel and resolved to
        // a real pure function by the verifier. Limit generated syntax too.
        assert!(!name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'));
        writeln!(
            plan,
            "{{ let mut left={}u64; let mut count=0u64;",
            claim.ticks
        )
        .unwrap();
        let mut args = String::new();
        for (i, n) in claim.extents.iter().enumerate() {
            writeln!(plan, "for x{i} in 0i32..{n}{{").unwrap();
            write!(args, ",x{i}").unwrap();
        }
        writeln!(plan,"if flat::v_{name}(&mut left{args})!=Ok((true,)){{return Err(format!(\"finite replay {name} case {{count}}\"))}}count+=1;").unwrap();
        for _ in &claim.extents {
            plan.push_str("}\n");
        }
        writeln!(plan,"if count!={} || left!=0{{return Err(\"{name} replay extent or tick mismatch\".into())}}}}",claim.cases).unwrap();
    }
    plan.push_str("Ok(())}\n");
}
