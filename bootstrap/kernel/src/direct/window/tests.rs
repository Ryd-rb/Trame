use super::*;

const CODE: &str = "!k1 (name demo entry tags const () decls [
  [fn tags [cells view pos i32] i32 [
    [ret [bits [and [get cells [addw pos 7]] 3] [and [get cells [subw pos 4]] 31]]]
  ]]
])";

fn project(code: &str) -> Function {
    let mut k = crate::expand(trame_source::migrate(code.as_bytes()).unwrap().as_bytes()).unwrap();
    let Decl::Function(f) = k.module.decls.remove(0) else {
        panic!()
    };
    f
}

#[test]
fn verify_all_reads_masks_and_dependencies_before_grouping() {
    assert!(guard(&project(CODE)).is_some());
    assert!(guard(&project(&CODE.replace("tags", "renamed"))).is_some());
    for (from, to) in [
        ("addw", "add"),
        ("and", "xor"),
        ("pos 4", "pos pos"),
        ("pos 4", "4 pos"),
        ("31", "32"),
        ("pos 7", "pos 2147483647"),
        ("[ret", "[put cells 0 1] [ret"),
        ("[ret", "[if [eq pos 0] [[ret 1]]] [ret"),
    ] {
        let changed = CODE.replace("view", "buf").replace(from, to);
        assert!(guard(&project(&changed)).is_none(), "{changed}");
    }
    let f = project(CODE);
    for i in 0..f.blocks[0].steps.len() {
        let mut changed = f.clone();
        let s = &mut changed.blocks[0].steps[i];
        s.args[0] = Value::Local("other".to_string());
        assert!(guard(&changed).is_none(), "operand {i}");
    }
    let mut f = f;
    f.blocks[0].term = Term::Ret(vec![Value::Local("p1".to_string())]);
    assert!(guard(&f).is_none());
}
