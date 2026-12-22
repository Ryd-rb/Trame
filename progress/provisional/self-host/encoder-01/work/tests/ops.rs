use num_traits::ToPrimitive;
use trame_bootstrap::{ops_frontend, ops_model};
use trame_systems_ir_provisional::machine::Data;

fn check(raw: &str, expected: u64) {
    let run = ops_model(raw.as_bytes(), 2 * raw.len() + 129, 250_000)
        .unwrap_or_else(|e| panic!("{e:?} {raw}"));
    let result = run
        .result(0)
        .unwrap_or_else(|| panic!("no result for {raw}"));
    let number = |x: &Data| match x {
        Data::Int(_, n) => n.to_u64().unwrap(),
        _ => panic!(),
    };
    assert_eq!(number(&result[0]), expected, "{raw}");
    if expected != 0 {
        assert!(number(&result[1]) <= raw.len() as u64, "{raw}")
    }
}

fn program(decls: &str, steps: &str) -> String {
    format!(
        "!s1 (name M entry f decls [{decls} [fn f [ptr u64 u8 i64 bool] [] c [[b [[p ptr] [n u64] [k u8] [m i64] [q bool]] [{steps}] [r ret []]]]]])"
    )
}

#[test]
fn scalar() {
    ops_frontend().unwrap();
    for (steps, code) in [
        ("[s [[sum u64]] [add] [n n]]", 0),
        ("[s [[sum u64]] [add] [n k]]", 45),
        ("[s [[sum i64]] [asr] [m k]]", 0),
        ("[s [[v u64]] [asr] [n k]]", 45),
        ("[s [[v u8]] [load u8] [p]]", 0),
        ("[s [] [store u8] [p k]]", 0),
        ("[s [] [store ptr] [p p]]", 44),
        ("[s [[v ptr]] [stack '16'] [n]]", 0),
        ("[s [[v ptr]] [stack '15'] [n]]", 44),
    ] {
        check(&program("", steps), code)
    }
}

fn agree(decls: &str, steps: &str, code: u64) {
    use trame_systems_ir_provisional::{
        Module, Type,
        ir::{Contract, Contracts},
    };
    // Only public synthetic contracts for this comparison. The Trame pass
    // receives the source alone. Do not infer inputs from the code under test.
    let mut contracts = Contracts::new();
    contracts.insert(
        "c".into(),
        Contract {
            inputs: vec![
                Type::Ptr,
                Type::integer("u64"),
                Type::integer("u8"),
                Type::integer("i64"),
                Type::Bool,
            ],
            ..Contract::default()
        },
    );
    contracts.insert(
        "h".into(),
        Contract {
            inputs: vec![Type::integer("u64"), Type::Bool],
            outputs: vec![Type::Bool, Type::integer("u64"), Type::integer("u64")],
            ..Contract::default()
        },
    );
    for name in ["pool_c", "window_c", "device_c"] {
        contracts.insert(name.into(), Contract::default());
    }
    let raw = program(decls, steps);
    check(&raw, code);
    let parsed = Module::decode(raw.as_bytes()).and_then(|m| m.validate(&contracts));
    assert_eq!(parsed.is_ok(), code == 0, "{raw}: {parsed:?}");
}

#[test]
fn arithmetic_and_shape() {
    for op in [
        "add", "sub", "mul", "addw", "subw", "mulw", "div", "rem", "and", "or", "xor", "shl",
        "lsr", "asr", "eq", "lt", "le",
    ] {
        let rhs = if matches!(op, "shl" | "lsr" | "asr") {
            "k"
        } else {
            "m"
        };
        let ty = if matches!(op, "eq" | "lt" | "le") {
            "bool"
        } else {
            "i64"
        };
        agree("", &format!("[s [[v {ty}]] [{op}] [m {rhs}]]"), 0);
    }
    for (t, c) in [
        ("[s [[v bool]] [eq] [p p]]", 0),
        ("[s [[v bool]] [and] [q [bool -]]]", 0),
        ("[s [[v bool]] [inv] [q]]", 0),
        ("[s [[v ptr]] [select] [q p p]]", 0),
        ("[s [[v u64]] [select] [q n k]]", 45),
        ("[s [[v bool]] [lt] [p p]]", 45),
        ("[s [[v bool]] [add] [q q]]", 45),
        ("[s [[v bool]] [eq] [n m]]", 45),
        ("[s [[v bool]] [xor extra] [q q]]", 44),
        ("[s [[v ptr]] [inv] [p]]", 45),
        ("[s [[v u8]] [lsr] [k n]]", 45),
        ("[s [[v i64]] [bits i64] [n]]", 0),
        ("[s [[v i64]] [bits i64] [k]]", 45),
        ("[s [[v u8]] [cast u8] [m]]", 0),
        ("[s [[v bool]] [cast bool] [k]]", 44),
        ("[s [[v u64]] [cast u64] [p]]", 45),
        ("[s [[v u64]] [cast u64] [k n]]", 45),
        ("[s [[v u64]] [cast u64 bad] [k]]", 44),
        ("[s [[v u64]] [nonsense] []]", 43),
        ("[s [[v u64]] [123] []]", 43),
        ("[s [[v u64]] [add] [n n n n]]", 45),
        ("[s [[v u64] [w u8] [z bool]] [inv] [n]]", 45),
        ("[s [] [add] [n n]]", 45),
        ("[s [[v u64]] [add] []]", 45),
        ("[s [[v u64]] ['\\u{61}dd'] [n n]]", 0),
    ] {
        agree("", t, c)
    }
}

#[test]
fn memory_and_atomic_types() {
    let decls = "[static g u8 'ff'] [import ext pool pool_c] [import w window window_c]";
    for (t, c) in [
        (
            "[s [[v ptr]] [off] [p [i128 '2']]] [z [[dst u64]] [pos] [v]]",
            0,
        ),
        ("[s [[v ptr]] [off] [p m]]", 45),
        ("[s [[v ptr]] [global g] []]", 0),
        ("[s [[v ptr]] [global ext] []]", 46),
        ("[s [[v ptr]] [global f] []]", 46),
        ("[s [[v ptr]] [global bad] []]", 46),
        ("[s [[v ptr]] [stack '9223372036854775808'] [n]]", 0),
        ("[s [[v ptr]] [stack '18446744073709551616'] [n]]", 44),
        ("[s [[v ptr]] [stack '0'] [n]]", 44),
        ("[s [[v ptr]] [stack '01'] [n]]", 44),
        ("[s [[v ptr]] [stack 1] [n]]", 44),
        ("[s [[v ptr]] [alloc ext] [n n]] [r1 [] [free ext] [v]]", 0),
        ("[s [[v ptr]] [alloc w] [n n]]", 46),
        ("[s [[v ptr]] [alloc ext] [n k]]", 45),
        ("[s [[v ptr]] [map w] [n n]] [r1 [[a u64]] [addr w] [v]]", 0),
        ("[s [[v ptr]] [map ext] [n n]]", 46),
        (
            "[s [[v bool]] [load bool] [p]] [x [] [store bool] [p v]]",
            0,
        ),
        ("[s [] [store u8] [p n]]", 45),
        (
            "[s [[c [cell u8]]] [cell u8] [k]] [t [[v u8]] [read] [c]] [u [] [write] [c v]] [v1 [[old u8] [ok bool]] [cas] [c v k]]",
            0,
        ),
        ("[s [[c [cell i8]]] [cell u8] [k]]", 45),
        (
            "[s [[c [cell u8]]] [cell u8] [k]] [t [[v [cell u8]]] [select] [q c c]]",
            0,
        ),
        (
            "[s [[c [cell u8]]] [cell u8] [k]] [t [[v [cell u64]]] [select] [q c c]]",
            45,
        ),
        (
            "[s [[c [cell u8]]] [cell u8] [k]] [t [[v u8]] [cas] [c k k]]",
            45,
        ),
    ] {
        agree(decls, t, c)
    }
}

#[test]
fn procedure_and_channel_tuples() {
    let decls = "[fn g [u64 bool] [bool u64 u64] h [[a [[v u64] [q bool]] [] [z ret [q v v]]]]]";
    for (t, c) in [
        ("[s [[a bool] [b u64] [d u64]] [call g] [n q]]", 0),
        ("[s [[a bool] [b u64] [d u64]] [call g] [q n]]", 45),
        ("[s [[b u64] [a bool] [d u64]] [call g] [n q]]", 45),
        ("[s [[a bool] [b u64]] [call g] [n q]]", 45),
        ("[s [] [call nope] []]", 46),
        ("[s [] [call f] [p n k m q]]", 0),
        (
            "[s [[x [task [bool u64 u64]]]] [spawn g] [n q]] [t [[a bool] [b u64] [d u64]] [join] [x]]",
            0,
        ),
        ("[s [[x [task [u64 bool u64]]]] [spawn g] [n q]]", 45),
        (
            "[s [[x [task [bool u64 u64]]]] [spawn g] [n q]] [t [[a bool] [b u64]] [join] [x]]",
            45,
        ),
        (
            "[s [[x [task [bool u64 u64]]]] [spawn g] [n q]] [t [[a [task [bool u64 u64]]]] [select] [q x x]]",
            45,
        ),
        (
            "[s [[x [tx [u64 bool]]] [y [rx [u64 bool]]]] [channel [u64 bool]] []] [t [] [post] [x n q]] [u [[v u64] [flag bool]] [take] [y]]",
            0,
        ),
        (
            "[s [[x [tx []]] [y [rx []]]] [channel []] []] [t [] [post] [x]] [u [] [take] [y]]",
            0,
        ),
        (
            "[s [[x [tx []]] [y [rx []]]] [channel []] []] [t [] [post] [y]]",
            45,
        ),
        (
            "[s [[x [tx []]] [y [rx []]]] [channel []] []] [t [] [take] [y q]]",
            45,
        ),
        ("[s [[x [tx [i8]]] [y [rx [u8]]]] [channel [i8]] []]", 45),
        ("[s [[x [tx []]] [y [rx []]]] [channel [x]] []]", 44),
        ("[s [] [post] []]", 45),
        ("[s [] [join] [q]]", 45),
    ] {
        agree(if t.contains(" g]") { decls } else { "" }, t, c)
    }
}

#[test]
fn authority_is_never_inferred_from_names() {
    let device = "[import D device device_c] [import E device device_c]";
    for (t, c) in [
        (
            "[s [[v [ticket D]]] [submit D in] [p n]] [t [[a u16] [b u64]] [finish D] [v]]",
            0,
        ),
        (
            "[s [[v [ticket D]]] [submit '\\u{44}' out] [p n]] [t [[a u16] [b u64]] [finish D] [v]]",
            0,
        ),
        ("[s [[v [ticket E]]] [submit D in] [p n]]", 45),
        (
            "[s [[v [ticket D]]] [submit D in] [p n]] [t [[a u16] [b u64]] [finish E] [v]]",
            45,
        ),
        ("[s [[v [ticket D]]] [submit D bad] [p n]]", 44),
        ("[s [[v [ticket D]]] [submit D in extra] [p n]]", 44),
        ("[s [[v [ticket D]]] [submit f out] [p n]]", 46),
        ("[s [[v bool]] [io_read D irq] []]", 45),
        ("[s [] [io_write D irq] [q]]", 45),
    ] {
        agree(device, t, c)
    }
    for (t, c) in [
        ("[s [[port u8]] [io_read D io] []]", 48),
        ("[s [] [io_write D io] [n]]", 48),
        ("[s [] [call external] []]", 48),
        ("[s [] [call external] []] [t [] [add] [q n]]", 45),
        ("[s [] [call D] []]", 46),
        ("[s [[v [task []]]] [spawn external] []]", 46),
    ] {
        check(
            &program(&format!("{device} [import external procedure api]"), t),
            c,
        )
    }
    check(
        "!s1 (name M entry f decls [[fn f [[cell i8]] [[cell i8]] c [[b [[x [cell i8]]] [] [r ret [x]]]]]])",
        47,
    );

    // No group escapes an invocation that has no return site. Its progress
    // obligation is separate. Even an unreferenced return still has to pass.
    let cycle = "!s1 (name M entry f decls [[fn f [] [[cell i8]] c [[b [] [] [r go [b []]]]]]])";
    check(cycle, 0);
    check(
        &cycle.replace("[b [] []", "[x [[y [cell i8]]] [] [z ret [y]]] [b [] []"),
        38,
    );
    check(
        &cycle.replace(
            "[r go [b []]]]",
            "[r go [b []]]] [x [[y [cell i8]]] [] [z ret [y]]]",
        ),
        47,
    );
}
