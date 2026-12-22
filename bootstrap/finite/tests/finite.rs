use std::collections::BTreeMap;
use trame_finite::verify;
// Historical mutation corpus is converted explicitly offline before compilation.
fn expand(bytes: &[u8]) -> Result<trame_kernel::Expansion, String> {
    trame_kernel::expand(trame_source::migrate(bytes)?.as_bytes())
}
use trame_systems_ir_provisional::machine::{Data, Effects, Machine};

const PROGRAM: &str = "!k1 (name sample entry identity const () decls [
  [fn wide [x i32] i32 [[ret [muldiv x 65536 65536]]]]
  [fn identity [a i32 b i32] bool [
    [let u [sub a 4]] [let x [wide u]]
    [let z [mulw x 1879048192]]
    [let r [addw z 2]] [set r [subw r 2]]
    [if [ne [lsr [neg 1] 31] 1] [[ret -]]]
    [if [ne [asr [neg 1] 31] [neg 1]] [[ret -]]]
    [if [ne r z] [[ret -]]]
    [if [ne [bits a] [shl 1 a]] [[ret -]]]
    [let lo [min a b]] [let hi [max a b]]
    [for i lo hi [[set x [add x 1]]]]
    [ret [eq [sub x u] [abs [sub a b]]]]
  ]]
])";
fn spec(input: &str) -> trame_compact::Value {
    trame_compact::parse(format!("!1 {input}").as_bytes()).unwrap()
}
#[test]
fn agrees_with_typed_machine_for_every_tuple_and_total_ticks() {
    let e = expand(PROGRAM.as_bytes()).unwrap();
    let report = verify(e.source.as_bytes(), &e.contracts, &spec("[[identity 9 5]]")).unwrap();
    let mut ticks = 0;
    for a in 0..9 {
        for b in 0..5 {
            let mut m = Machine::new(
                e.module.clone(),
                &e.contracts,
                vec![
                    Data::integer("i32", a).unwrap(),
                    Data::integer("i32", b).unwrap(),
                ],
                BTreeMap::new(),
                Effects::default(),
            )
            .unwrap();
            m.run_isolated(500).unwrap();
            assert_eq!(m.result(0).unwrap(), [Data::Bool(true)]);
            ticks += m.tick();
        }
    }
    assert_eq!(report.cases, 45);
    assert_eq!(report.ticks, ticks);
}
#[test]
fn nonempty_bounds_and_unique_names_are_required() {
    let e = expand(PROGRAM.as_bytes()).unwrap();
    for invalid in [
        "[]",
        "[[]]",
        "[[unknown 1]]",
        "[[wide 1]]",
        "[[identity 3]]",
        "[[identity 0 1]]",
        "[[identity 2 3] [identity 2 3]]",
        "[[identity 65536 65536]]",
    ] {
        assert!(
            verify(e.source.as_bytes(), &e.contracts, &spec(invalid)).is_err(),
            "{invalid}"
        );
    }
}
#[test]
fn boundary_counterexample_fault_and_impure_claim_block_build() {
    for (body, reason) in [
        ("[ret [lt x 31]]", "[31]: counterexample"),
        ("[ret [eq [add x 2147483647] 0]]", "counterexample"),
        ("[ret [ge [add x 2147483647] 0]]", "[1]: checked range"),
        ("[ret [eq [div 0 x] 0]]", "[0]: zero divisor"),
        ("[ret [ne [shl 1 [add x 1]] 0]]", "[31]: shift range"),
        ("[ret [ge [muldiv x 2147483647 1] 0]]", "[2]: checked range"),
    ] {
        let src =
            format!("!k1 (name t entry test const () decls [[fn test [x i32] bool [{body}]]])");
        let e = expand(src.as_bytes()).unwrap();
        let err = verify(e.source.as_bytes(), &e.contracts, &spec("[[test 32]]")).unwrap_err();
        assert!(err.contains(reason), "{err}");
    }
    let code =
        "!k1 (name t entry test const () decls [[fn test [p view] bool [[ret [eq 1 [get p 0]]]]]])";
    let e = expand(code.as_bytes()).unwrap();
    assert!(verify(e.source.as_bytes(), &e.contracts, &spec("[[test 4]]")).is_err());
}
