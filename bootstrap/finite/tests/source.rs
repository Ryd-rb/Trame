use std::collections::BTreeMap;
use trame_finite::{
    Report,
    source::{Action, Source},
    verify,
};
// Historical mutation corpus is converted explicitly offline before compilation.
fn expand(bytes: &[u8]) -> Result<trame_kernel::Expansion, String> {
    trame_kernel::expand(trame_source::migrate(bytes)?.as_bytes())
}

const MAIN: &str = "!a1 (name unit kernels [unit] labels [[yes 'YES' 16 bold]]
memory [[words data 4] [events input]] state [data]
init [call init data] check [call inspect data] bench [call calc 3]
loop [[poll input] [call tick input data] [idle [data 2]] [quit [data 3]] [present]]
proofs [[law 8 3]])";
const UNIT: &str =
    "!k1 (name unit entry law const (mask [bits yes 4 31] sign [hex '80000000']) decls [
 [fn calc [n i32] i32 [
   [let value 0] [let a 1] [let b 1] [let left n]
   [for i 0 left [
     [let t b] [set b [add a b]] [set a t]
     [set left [sub left 1]]
     [if [ne left 1] [[set value [add value 1]]] [[set value [add value 2]]]]
   ]]
   [while [gt n 0] [[set n [sub n 1]]]]
   [ret [add [add value a] b]]
 ]]
 [fn law [x i32 y i32] bool [
    [if [ne [or sign 17] mask] [[ret -]]]
    [if [ne [asr sign 31] [inv 0]] [[ret -]]]
    [if [ne [lsr sign 31] 1] [[ret -]]]
    [if [ne [bits x y] [or [shl 1 x] [shl 1 y]]] [[ret -]]]
    [let p [sub x y]]
    [if [ne p [muldiv p 65536 65536]] [[ret -]]]
    [ret [ge [calc x] 2]]
 ]]
 [fn init [v buf] void [[put v 0 mask] [ret]]]
 [fn inspect [v view] i32 [[ret [xor [get v 0] mask]]]]
 [fn tick [input view t buf] void [
   [put t 1 [calc 3]]
   [put t 2 [get input 0]] [put t 3 [get input 1]] [ret]
 ]]
])";
fn read(app: &str, unit: &str) -> Result<Source, String> {
    Source::read(&BTreeMap::from([
        (
            "main".into(),
            trame_source::migrate(app.as_bytes())?.into_bytes(),
        ),
        (
            "unit".into(),
            trame_source::migrate(unit.as_bytes())?.into_bytes(),
        ),
    ]))
}
fn report() -> Report {
    let code = expand(UNIT.replace("const (mask", "const (yes 0 mask").as_bytes()).unwrap();
    let cases = trame_compact::parse(b"!1 [[law 8 3]]").unwrap();
    verify(code.source.as_bytes(), &code.contracts, &cases).unwrap()
}

#[test]
fn all_original_slots_calls_and_transfers_match_the_expansion() {
    let program = read(MAIN, UNIT).unwrap();
    let combined = UNIT.replace("const (mask", "const (yes 0 mask");
    let kernel = Source::kernel(
        trame_source::migrate(combined.as_bytes())
            .unwrap()
            .as_bytes(),
    )
    .unwrap();
    let emitted = expand(combined.as_bytes()).unwrap();
    let facts = program.check_expansion(emitted.source.as_bytes()).unwrap();
    assert_eq!(
        facts,
        kernel.check_expansion(emitted.source.as_bytes()).unwrap()
    );
    assert_eq!((facts.functions, facts.loads, facts.stores), (5, 3, 4));
    assert_eq!(
        facts.returns + facts.transfers,
        facts.blocks + facts.decisions
    );
    for (from, to) in [
        ("[add a b]", "[sub a b]"),
        ("[sub left 1]", "[sub 1 left]"),
        ("[for i 0 left", "[for i 1 left"),
        ("[while [gt n 0]", "[while [ge n 0]"),
        ("[get input 1]", "[get input 2]"),
        ("[set a t]", "[set a b]"),
        ("[ret [ge [calc x] 2]]", "[ret [ge [calc y] 2]]"),
        ("[muldiv p 65536 65536]", "[muldiv p 65537 65536]"),
        ("[put v 0 mask]", "[put v 0 sign]"),
        ("[ret -]", "[ret +]"),
        ("[asr sign 31]", "[lsr sign 31]"),
        ("[bits x y]", "[bits y x]"),
        ("entry law", "entry calc"),
    ] {
        let changed = combined.replace(from, to);
        assert_ne!(combined, changed);
        let other = expand(changed.as_bytes()).unwrap();
        let wrong = Source::kernel(
            trame_source::migrate(changed.as_bytes())
                .unwrap()
                .as_bytes(),
        )
        .unwrap();
        wrong.check_expansion(other.source.as_bytes()).unwrap();
        assert!(
            program.check_expansion(other.source.as_bytes()).is_err(),
            "accepted {to}"
        );
        assert!(
            wrong.check_expansion(emitted.source.as_bytes()).is_err(),
            "accepted {from}"
        );
    }
}

#[test]
fn same_source_and_expansion_agree_and_detect_a_mismatched_true_expansion() {
    let claims = report();
    let program = read(MAIN, UNIT).unwrap();
    let proof = program.prove(&claims).unwrap();
    let observed = program.predicate_observations().unwrap();
    assert_eq!(observed.steps, proof.steps);
    assert_eq!(observed.outcomes, proof.outcomes);
    assert!(proof.steps > claims.cases);
    assert!(proof.outcomes.contains(&3));
    let wrong = UNIT.replace("[ge [calc x] 2]", "[inv [and [eq x 7] [eq y 2]]]");
    let reason = read(MAIN, &wrong).unwrap().prove(&claims).unwrap_err();
    assert_eq!(
        read(MAIN, &wrong)
            .unwrap()
            .predicate_observations()
            .unwrap_err(),
        reason
    );
    assert!(reason.contains("[7, 2]: source counterexample"), "{reason}");
    assert!(
        read(&MAIN.replace("law 8 3", "law 7 3"), UNIT)
            .unwrap()
            .prove(&claims)
            .is_err()
    );
    let mut stale = claims.clone();
    stale.cases += 1;
    assert_eq!(program.prove(&stale).unwrap_err(), "source total");
    let mut stale = claims;
    stale.claims[0].cases += 1;
    assert!(program.prove(&stale).is_err());
}
#[test]
fn arrays_controls_separate_scopes_and_finite_work() {
    let program = read(MAIN, UNIT).unwrap();
    let mut m = vec![vec![[0u8; 4]; 4], vec![[0; 4]; 6160]];
    let active = program.live_sites();
    assert_eq!(active.len(), 5);
    assert!(active.iter().all(
        |&i| program.sites()[i].starts_with("main ") || program.sites()[i].starts_with("calc ")
    ));
    let mut log = program.observations();
    assert_eq!(program.state(), [0]);
    assert!(program.execute("init", &mut m, 1, &mut log).is_err());
    assert_eq!(
        program.execute("init", &mut m, 100, &mut log).unwrap(),
        Action::Done(0)
    );
    assert_eq!(i32::from_le_bytes(m[0][0]), i32::MIN + 17);
    assert_eq!(
        program.execute("check", &mut m, 100, &mut log).unwrap(),
        Action::Done(0)
    );
    assert_eq!(
        program.execute("bench", &mut m, 1000, &mut log).unwrap(),
        Action::Done(12)
    );
    for (a, b, result) in [
        (0i32, 0i32, Action::Present),
        (1, 1, Action::Idle),
        (0, 1, Action::Quit),
    ] {
        m[1][0] = a.to_le_bytes();
        m[1][1] = b.to_le_bytes();
        assert_eq!(
            program.execute("loop", &mut m, 1000, &mut log).unwrap(),
            result
        );
        assert_eq!(i32::from_le_bytes(m[0][1]), 12);
    }
    assert!(active.iter().all(|&i| log.outcomes[i] == 3));
    m[0].pop();
    assert!(program.execute("bench", &mut m, 1000, &mut log).is_err());
}
#[test]
fn source_loans_checked_arithmetic_eager_evaluation_and_limits() {
    for mutant in [
        UNIT.replace("init [v buf]", "init [v view]"),
        UNIT.replace("[let t b]", "[set i b]"),
        UNIT.replace("[let t b]", "[let t b] [let t 0]"),
        UNIT.replace("[let left n]", "[let left [calc n]]"),
        UNIT.replace("[ret [ge [calc x] 2]]", "[ret [inv x]]"),
    ] {
        assert!(read(MAIN, &mutant).is_err())
    }
    assert!(read(&MAIN.replace("init data", "init input"), UNIT).is_err());
    for x in [
        "[add 2147483647 1]",
        "[rem sign [neg 1]]",
        "[select + 4 [div 1 0]]",
        "[abs sign]",
        "[bits 32]",
        "[get v 4]",
        "[get v [neg 1]]",
        "[muldiv 2147483647 2 1]",
    ] {
        let mutant = UNIT.replace("[xor [get v 0] mask]", x);
        let program = read(MAIN, &mutant).unwrap();
        let mut m = vec![vec![[0; 4]; 4], vec![[0; 4]; 6160]];
        assert!(
            program
                .execute("check", &mut m, 1000, &mut program.observations())
                .is_err(),
            "{x}"
        );
    }
    let mutant = UNIT.replace("[put v 0 mask]", "[while + []]");
    let program = read(MAIN, &mutant).unwrap();
    let mut m = vec![vec![[0; 4]; 4], vec![[0; 4]; 6160]];
    assert!(
        program
            .execute("init", &mut m, 128, &mut program.observations())
            .unwrap_err()
            .contains("limit")
    );
}
