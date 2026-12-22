use num_traits::ToPrimitive;
use trame_bootstrap::{moves_frontend, moves_model, ops_model};
use trame_systems_ir_provisional::{
    Module,
    ir::{Contract, Contracts, Decl},
    machine::Data,
};

fn program(decls: &str, ins: &str, blocks: &str) -> String {
    format!("!s1 (name M entry f decls [{decls} [fn f [{ins}] [] c [{blocks}]]])")
}

fn check(raw: &str, status: u64) {
    let words = 129 + 2 * raw.len();
    let m = moves_model(raw.as_bytes(), words, 250_000).unwrap_or_else(|e| panic!("{e:?} {raw}"));
    let values = m.result(0).expect("reader terminated");
    let n = |x: &Data| match x {
        Data::Int(_, n) => n.to_u64().unwrap(),
        _ => panic!(),
    };
    assert_eq!(n(&values[0]), status, "{raw}");
    if status != 0 {
        assert!(n(&values[1]) <= raw.len() as u64, "{raw}");
    }
    if status == 48 {
        return;
    }
    let module = Module::decode(raw.as_bytes()).unwrap();
    let mut contracts = Contracts::new();
    // Independent development type comparison. Use the fixture's declared
    // types for this pass only. This grants no effects or registry authority.
    for decl in &module.decls {
        match decl {
            Decl::Function(f) => {
                contracts.insert(
                    f.contract.clone(),
                    Contract {
                        inputs: f.inputs.clone(),
                        outputs: f.outputs.clone(),
                        ..Contract::default()
                    },
                );
            }
            Decl::Import(_, _, name) => {
                contracts.insert(name.clone(), Contract::default());
            }
            Decl::Static(..) => {}
        }
    }
    let result = module.validate(&contracts);
    assert_eq!(result.is_ok(), status == 0, "{raw}: {result:?}");
}

#[test]
fn moves_happen_before_new_results_and_names_are_per_block() {
    moves_frontend().unwrap();
    let h = "[fn h [[task []]] [[task []]] hc [[a [[x [task []]]] [] [r ret [x]]]]]";
    for (t, c) in [
        ("[s [] [join] [x]]", 0),
        ("[s [] [join] [x]] [v [] [join] [x]]", 49),
        ("", 50),
        ("[s [[z [task []]]] [call h] [x]] [v [] [join] [z]]", 0),
        ("[s [[z [task []]]] [call h] [x]] [v [] [join] [x]]", 49),
        ("[s [[z [task []]]] [call h] [x]]", 50),
        ("[s [] [join] ['\\u{78}']]", 0),
    ] {
        check(
            &program(
                h,
                "[task []]",
                &format!("[b [[x [task []]]] [{t}] [r ret []]]"),
            ),
            c,
        )
    }
    let helper = "[fn h [[task []] [task []]] [] hc [[a [[v [task []]] [w [task []]]] [[x [] [join] [v]] [y [] [join] [w]]] [r ret []]]]]";
    check(
        &program(
            helper,
            "[task []]",
            "[b [[x [task []]]] [[t [] [call h] [x x]]] [r ret []]]",
        ),
        49,
    )
}

#[test]
fn each_arm_has_its_own_move_set() {
    let suffix = "[b [[x [rx []]]] [[take [] [take] [x]]] [end ret []]]";
    let template = format!("[a [[x [rx []]]] [] [z if [bool +] [b [x]] [b [x]]]] {suffix}");
    let raw = program("", "[rx []]", &template);
    check(&raw, 0);
    let run = |model: fn(
        &[u8],
        usize,
        u64,
    ) -> trame_systems_ir_provisional::Result<
        trame_systems_ir_provisional::machine::Machine,
    >| {
        let m = model(raw.as_bytes(), 4096, 250_000).unwrap();
        (
            m.result(0).unwrap().to_vec(),
            m.allocation(2).unwrap().bytes().to_vec(),
        )
    };
    assert_eq!(run(ops_model), run(moves_model));
    for arms in ["[b [x]] [d []]", "[d []] [b [x]]"] {
        check(
            &program(
                "",
                "[rx []]",
                &format!(
                    "[a [[x [rx []]]] [] [z if [bool -] {arms}]] {suffix} [d [] [] [no ret []]]"
                ),
            ),
            50,
        )
    }
    let two = "[b [[m [rx []]] [n [rx []]]] [[a [] [take] [m]] [b [] [take] [n]]] [end ret []]]";
    for arms in ["[b [x x]] [b [x y]]", "[b [x y]] [b [y y]]"] {
        check(
            &program(
                "",
                "[rx []] [rx []]",
                &format!("[a [[x [rx []]] [y [rx []]]] [] [z if [bool +] {arms}]] {two}"),
            ),
            49,
        )
    }
    check(
        &program("", "[rx []]", "[a [[x [rx []]]] [] [loop go [a [x]]]]"),
        0,
    );
    check(
        &program(
            "",
            "[rx []]",
            "[a [[x [rx []]]] [[t [] [take] [x]]] [loop go [a [x]]]]",
        ),
        49,
    );
}

#[test]
fn allocations_and_unreachable_transfers() {
    let decl = "[import h pool hc]";
    let first = "[a [[x [tx []]]] [] [z try_alloc h [[u64 '8'] [u64 '1']] [b [x]] [c [x]]]]";
    let success = "[b [[p ptr] [x [tx []]]] [[s [] [post] [x]]] [r ret []]]";
    let failure = "[c [[e u16] [x [tx []]]] [[t [] [post] [x]]] [q ret []]]";
    let body = format!("{first} {success} {failure}");
    check(&program(decl, "[tx []]", &body), 0);
    let lost = body.replace("[c [x]]", "[c []]").replace(
        "[c [[e u16] [x [tx []]]] [[t [] [post] [x]]]",
        "[c [[e u16]] []",
    );
    check(&program(decl, "[tx []]", &lost), 50);
    check(
        &program(
            "",
            "",
            "[a [] [] [r ret []]] [b [[x [task []]]] [] [z ret []]]",
        ),
        50,
    );
}

#[test]
fn channels_cells_and_tickets() {
    let prefix = "[s [[x [tx [[task []]]]] [y [rx [[task []]]]]] [channel [[task []]]] []]";
    let body = format!(
        "[a [[task [task []]]] [{prefix} [send [] [post] [x task]] [get [[t [task []]]] [take] [y]] [end [] [join] [t]]] [r ret []]]"
    );
    check(&program("", "[task []]", &body), 0);
    check(
        &program(
            "",
            "[task []]",
            &body.replace("[join] [t]", "[join] [task]"),
        ),
        49,
    );
    check(
        &program(
            "",
            "[cell u64]",
            "[a [[v [cell u64]]] [[t [[x u64]] [read] [v]] [s [] [write] [v x]]] [r ret []]]",
        ),
        0,
    );
    let dev = "[import D device device_c]";
    let end = "[a [[t [ticket D]]] [[s [[a u16] [b u64]] [finish D] [t]]] [r ret []]]";
    check(&program(dev, "[ticket D]", end), 0);
    let nested = "[task [[rx [[ticket D]]]]]";
    let body = format!("[a [[x {nested}]] [] [z go [a [x]]]]");
    check(&program(dev, nested, &body), 0);
    check(&program("", nested, &body), 46);
    check(&program("[import D pool hc]", nested, &body), 46);
    check(
        &program(
            "",
            "",
            "[a [] [] [r ret []]] [b [[t [ticket D]]] [] [z go [b [t]]]]",
        ),
        46,
    );
    let ext = "[import g procedure unresolved]";
    check(
        &program(
            ext,
            "[task []]",
            "[a [[x [task []]]] [[t [] [call g] [x]]] [r ret []]]",
        ),
        48,
    );
    check(
        &program(
            ext,
            "[task []]",
            "[a [[x [task []]]] [[t [] [call g] [x x]]] [r ret []]]",
        ),
        49,
    );
}
