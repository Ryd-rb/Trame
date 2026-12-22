//! A hand-written graph with no generator conventions for labels, locals
//! or sites. Each changed graph must still pass ordinary UM-S validation.
use trame_finite::source::Source;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts},
};

const SOURCE: &[u8] = b"!k1 (name controls entry choose const () decls [
 [fn choose [x i32 y i32] i32 [
   [if [lt x y] [[set x [sub y x]]]]
   [ret x]
 ]]
])";
const GRAPH: &str = "!s1 (name controls entry choose decls [
 [fn choose [i32 i32] [i32] choose_contract [
  [start [[first i32] [second i32]]
    [[test [[less bool]] [lt] [first second]]]
    [decide if less [change [first second]] [out [first second]]]]
  [change [[a i32] [b i32]]
    [[difference [[delta i32]] [sub] [b a]]]
    [continue go [out [delta b]]]]
  [out [[result i32] [other i32]] [] [return ret [result]]]
 ]]
])";

#[test]
fn actual_flow_and_data_are_required_independently_of_names() {
    let t = Type::integer("i32");
    let contracts = Contracts::from([(
        "choose_contract".into(),
        Contract {
            inputs: vec![t.clone(), t.clone()],
            outputs: vec![t],
            ..Contract::default()
        },
    )]);
    let program = Source::kernel(trame_source::migrate(SOURCE).unwrap().as_bytes()).unwrap();
    let facts = program.check_expansion(GRAPH.as_bytes()).unwrap();
    assert_eq!(
        (
            facts.blocks,
            facts.steps,
            facts.decisions,
            facts.transfers,
            facts.returns
        ),
        (3, 2, 1, 3, 1)
    );
    for (from, to) in [
        ("[first second]]]", "[second first]]]"),
        ("[change [first second]]", "[change [second first]]"),
        ("[out [delta b]]", "[out [b delta]]"),
        ("[sub] [b a]", "[subw] [b a]"),
        ("[lt] [first second]", "[le] [first second]"),
        ("[b a]]]", "[b a]] [hidden [[spare i32]] [div] [a b]]]"),
        ("ret [result]", "ret [other]"),
        (
            "[change [first second]] [out [first second]]",
            "[out [first second]] [change [first second]]",
        ),
    ] {
        let changed = GRAPH.replace(from, to);
        assert_ne!(changed, GRAPH);
        let module = Module::decode(changed.as_bytes()).unwrap();
        module.validate(&contracts).unwrap();
        assert!(
            program.check_expansion(changed.as_bytes()).is_err(),
            "accepted {to}"
        );
    }
}

#[test]
fn nested_scopes_frozen_loop_bounds_and_multiple_exits() {
    let input = b"!k1 (name test entry nested const (Step 1) decls [
      [fn nested [z i32 a i32] bool [
       [let done -]
       [for j 0 z [
         [let y z] [set z [sub z Step]]
         [for i a y [
           [let w [add i j]]
           [if [gt w 17] [[ret -]] []]
           [while [gt w 0] [[set w [sub w 1]]]]
           [if [eq w z] [[let k +] [set done k]] [[let k -] [set done k]]]
         ]]
       ]]
       [if done [[ret +]] [[ret -]]]
      ]]
    ])";
    let compiled = trame_kernel::expand(trame_source::migrate(input).unwrap().as_bytes()).unwrap();
    let code = Source::kernel(trame_source::migrate(input).unwrap().as_bytes()).unwrap();
    let stats = code.check_expansion(compiled.source.as_bytes()).unwrap();
    assert_eq!(stats.decisions, 6);
    assert_eq!(stats.returns, 3);
}
