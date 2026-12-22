//! Public decoder exercises. All controls use the installed sibling
//! branch encoder and execute from the emitted bytes.
use crate::{Effect, Fault, Image, Result, Run, Status, lower};
use trame_systems_ir_provisional::ir::{Contract, Contracts, Decl, Module};
use trame_wire::compact::{self, Value, value};

fn translate(src: &str) -> Result<(Image, Module, Contracts)> {
    let m = Module::decode(src.as_bytes()).unwrap();
    let mut origins = lower::Origins::new();
    let mut contracts = Contracts::new();
    for d in &m.decls {
        let Decl::Function(f) = d else { unreachable!() };
        origins.insert(f.name.clone(), (m.name.clone(), f.name.clone()));
        contracts.insert(
            f.contract.clone(),
            Contract {
                inputs: f.inputs.clone(),
                outputs: f.outputs.clone(),
                ..Contract::default()
            },
        );
    }
    m.validate(&contracts).unwrap();
    let image = lower::lower(&m, &origins, b"opaque private source", rivo_x64::branch)?;
    image.inspect()?;
    Ok((image, m, contracts))
}
fn image(src: &str) -> Image {
    translate(src).unwrap().0
}
fn job(args: &str, buffers: &str, fuel: u64) -> Vec<u8> {
    format!("!1 (format rivo.job/1 args [{args}] buffers [{buffers}] fuel {fuel})").into_bytes()
}
fn run(image: &Image, args: &str, buffers: &str, fuel: u64) -> Run {
    image.run(&job(args, buffers, fuel)).unwrap()
}
fn result(run: &Run) -> Value {
    let out = compact::parse(&run.result).unwrap();
    assert_eq!(out["ticks"].as_u64().unwrap() as usize, run.events.len());
    assert_eq!(out["trace"].as_array().unwrap().len(), run.events.len());
    out
}
fn expect(run: &Run, status: &str, returns: &Value) {
    let out = result(run);
    assert_eq!(out["status"], status);
    assert_eq!(out["returns"], *returns);
    assert_eq!(run.fault.is_none(), status == "ok");
}
fn binary(op: &str, t: &str, r: &str, out: &str) -> Image {
    image(&format!(
        "!s1 (name Bits entry f decls [[fn f [{t} {r}] [{out}] c [[b [[x {t}] [y {r}]] [[s [[z {out}]] [{op}] [x y]]] [r ret [z]]]]]])"
    ))
}
fn int(i: impl ToString) -> Value {
    value!([["int", i.to_string()]])
}

#[test]
fn arithmetic_in_every_width_and_sign() {
    for width in [8u32, 16, 32, 64, 128] {
        let unsigned = format!("u{width}");
        let signed = format!("i{width}");
        let max = u128::MAX >> (128 - width);
        let min = -(1i128 << (width - 2)) * 2;
        for (t, a, b, v) in [
            (&unsigned, max.to_string(), "1", "0".to_owned()),
            (&signed, (-1 - min).to_string(), "1", min.to_string()),
        ] {
            let args = format!("[int '{a}'] [int '{b}']");
            let checked = binary("add", t, t, t);
            let overflow = run(&checked, &args, "", 2);
            assert_eq!(overflow.fault, Some((1, Fault::Overflow)));
            expect(&overflow, "overflow", &value!([]));
            let wrapped = binary("addw", t, t, t);
            expect(&run(&wrapped, &args, "", 2), "ok", &int(v));
            let cut = run(&wrapped, &args, "", 1);
            assert_eq!(cut.fault, Some((2, Fault::Fuel)));
            assert_eq!(cut.events.len(), 1);
        }
        for op in ["div", "rem"] {
            let div = binary(op, &signed, &signed, &signed);
            for (b, status) in [("-1", "overflow"), ("0", "division-by-zero")] {
                let args = format!("[int '{min}'] [int '{b}']");
                expect(&run(&div, &args, "", 2), status, &value!([]));
                expect(&run(&div, &args, "", 0), "fuel", &value!([]));
            }
        }
        for op in ["shl", "lsr", "asr"] {
            let shift = binary(op, &signed, "u8", &signed);
            let args = |n| format!("[int '-1'] [int '{n}']");
            let expected = match op {
                "shl" => min,
                "lsr" => 1,
                _ => -1,
            };
            expect(&run(&shift, &args(width - 1), "", 2), "ok", &int(expected));
            expect(&run(&shift, &args(width), "", 2), "shift", &value!([]));
        }
    }
}

#[test]
fn negative_cast_bits_and_select_keep_full_slots() {
    let i = image(
        "!s1 (name U entry f decls [[fn f [bool i128] [u128 u8] c [
        [b [[cond bool] [x i128]] [
           [conv [[a u128]] [bits u128] [x]]
           [sel [[b u128]] [select] [cond a [u128 '340282366920938463463374607431768211455']]]
           [narrow [[n u8]] [cast u8] [x]]
        ] [exit ret [b n]]]]]])",
    );
    for (flag, v) in [("+", 199), ("-", u128::MAX)] {
        let args = format!("[bool {flag}] [int '199']");
        expect(
            &run(&i, &args, "", 4),
            "ok",
            &value!([["int", v.to_string()], ["int", "199"]]),
        );
    }
    let cut = run(&i, "[bool +] [int '-1']", "", 4);
    assert_eq!(cut.events[0].effect, Effect::Value(u128::MAX));
    assert_eq!(cut.events[1].effect, Effect::Value(u128::MAX));
    assert_eq!(cut.fault, Some((3, Fault::Cast)));
    expect(&cut, "cast", &value!([]));
}

#[test]
fn wrapper_identity_rejects_only_the_reserved_triple() {
    let source = "!s1 (name host entry host decls [[fn host [] [] c [[b [] [] [real ret []]]]]])";
    assert!(translate(source).is_ok());
    for name in ["entry", "fuel"] {
        let collision = source.replace("real", name);
        let err = translate(&collision).err().unwrap();
        assert_eq!((err.status, err.code), (Status::Unresolved, "sys.name"));
        assert!(translate(&collision.replace("name host", "name guest")).is_ok());
    }
}

#[test]
fn comparisons_and_logic_preserve_signedness() {
    for t in ["u8", "u64", "u128", "i8", "i128"] {
        let a = if t.starts_with('i') { "-2" } else { "254" };
        let args = format!("[int '{a}'] [int '1']");
        for op in ["eq", "lt", "le"] {
            let actual = run(&binary(op, t, t, "bool"), &args, "", 2);
            expect(
                &actual,
                "ok",
                &value!([["bool", op != "eq" && t.starts_with('i')]]),
            );
        }
        for op in ["and", "or", "xor"] {
            let actual = run(&binary(op, t, t, t), &args, "", 2);
            expect(
                &actual,
                "ok",
                &int(if op == "and" {
                    0
                } else if t.starts_with('i') {
                    -1
                } else {
                    255
                }),
            );
        }
    }
}

#[test]
fn nested_calls_and_parallel_back_edges_match_typed_machine_at_each_cut() {
    use trame_systems_ir_provisional::machine::{Data, Effect as Model, Machine};
    let (im,m,contracts)=translate("!s1 (name Mix entry main decls [
      [fn main [u8] [u8 u8] c [
        [b [[n u8]] [[start [[x u8] [y u8]] [call spin] [n [u8 '71'] [u8 '22']]]] [out ret [x y]]]]]
      [fn spin [u8 u8 u8] [u8 u8] s [
        [loop [[n u8] [a u8] [b u8]] [[end [[c bool]] [eq] [n [u8 '0']]]] [test if c [done [a b]] [more [n a b]]]]
        [more [[n u8] [a u8] [b u8]] [[next [[k u8]] [call dec] [n]]] [again go [loop [k b a]]]]
        [done [[a u8] [b u8]] [] [end_loop ret [a b]]]]]
      [fn dec [u8] [u8] d [[b [[n u8]] [[subtract [[v u8]] [sub] [n [u8 '1']]]] [back ret [v]]]]]
    ])").unwrap();
    for n in 0..=4 {
        let args = format!("[int '{n}']");
        let required = 5 + 6 * n;
        for budget in 0..=required + 1 {
            let mut reference = Machine::new(
                m.clone(),
                &contracts,
                vec![Data::integer("u8", n).unwrap()],
                Default::default(),
                Default::default(),
            )
            .unwrap();
            let success = reference.run_isolated(budget).is_ok();
            let observed = run(&im, &args, "", budget);
            assert_eq!(success, budget >= required);
            assert_eq!(reference.trace().len(), observed.events.len());
            assert_eq!(reference.tick(), budget.min(required));
            for (target, source) in observed.events.iter().zip(reference.trace()) {
                let labels = &im.sites()[target.site].name;
                assert_eq!((&labels[1], &labels[2]), (&source.function, &source.site));
                match (&source.effect, &target.effect) {
                    (Model::Branch(a), Effect::Branch(b)) => assert_eq!(a, b),
                    (Model::Call(f), Effect::Call(site)) => {
                        assert_eq!(&im.sites()[*site].name[1], f)
                    }
                    (Model::None, Effect::Value(_) | Effect::Jump)
                    | (Model::Return(_) | Model::Exit(_), Effect::Return) => {}
                    pair => panic!("{pair:?}"),
                }
            }
            if success {
                let [a, b] = if n % 2 == 0 { [71, 22] } else { [22, 71] };
                expect(
                    &observed,
                    "ok",
                    &value!([["int", a.to_string()], ["int", b.to_string()]]),
                );
                assert_eq!(
                    reference.result(0).unwrap(),
                    [
                        Data::integer("u8", a).unwrap(),
                        Data::integer("u8", b).unwrap()
                    ]
                );
            } else {
                expect(&observed, "fuel", &value!([]));
                assert_eq!(observed.fault.unwrap().1, Fault::Fuel);
            }
        }
    }
}

#[test]
fn stores_are_private_until_success_and_aliases_observe_them() {
    let i=image("!s1 (name Mem entry f decls [[fn f [ptr ptr] [u16] c [[entry [[a ptr] [b ptr]] [
        [set [] [store u16] [a [u16 '4660']]] [fetch [[v u16]] [call read] [b]]
        ] [out ret [v]]]]] [fn read [ptr] [u16] d [[b [[p ptr]] [[get [[v u16]] [load u16] [p]]] [back ret [v]]]]]])");
    let args = "[ptr 0 0] [ptr 0 0]";
    let buf = "[4 'abcd' 2 2]";
    for fuel in 0..=6 {
        let r = run(&i, args, buf, fuel);
        if fuel < 5 {
            expect(&r, "fuel", &value!([]));
            assert_eq!(result(&r)["buffers"], value!([[4, "abcd", 2, 2]]));
        } else {
            expect(&r, "ok", &int(4660));
            assert_eq!(result(&r)["buffers"], value!([[4, "3412", 2, 2]]));
        }
        if fuel >= 1 {
            assert_eq!(
                r.events[0].effect,
                Effect::Store {
                    allocation: 0,
                    offset: 0,
                    bytes: vec![0x34, 0x12]
                }
            );
        }
    }
    for (p, q, b, fault, ticks) in [
        (0, 0, "[4 '3412' 2 1]", Fault::Grant, 0),
        (0, 0, "[4 'abcd' 1 2]", Fault::Grant, 2),
        (0, 1, "[4 'abcd' 0 2]", Fault::Alignment, 2),
        (0, 2, "[4 'abcd' 4 2]", Fault::Uninitialized, 2),
        (0, 3, "[4 'abcd' 0 2]", Fault::Bounds, 2),
        (0, 4, "[4 'abcd' 0 2]", Fault::Bounds, 2),
        (0, 0, "[0 '' 0 0]", Fault::Bounds, 0),
    ] {
        let args = format!("[ptr 0 {p}] [ptr 0 {q}]");
        let faulted = run(&i, &args, b, 20);
        assert_eq!(faulted.fault.unwrap().1, fault);
        assert_eq!(faulted.events.len(), ticks);
        assert_eq!(
            result(&faulted)["buffers"],
            compact::parse(&job(&args, b, 20)).unwrap()["buffers"]
        );
    }
    for fuel in [1, 5] {
        let r = i
            .run(&job("[ptr 0 2] [ptr 0 2]", "[4 '' 4 4]", fuel))
            .unwrap_err();
        assert_eq!((r.status, r.code), (Status::Unresolved, "result.sparse"));
    }
    let different = run(&i, "[ptr 0 0] [ptr 1 0]", "[2 '' 0 2] [2 '0100' 2 0]", 10);
    expect(&different, "ok", &int(1));
}

#[test]
fn boolean_encoding_pointer_arithmetic_and_job_bounds() {
    let i = image(
        "!s1 (name B entry f decls [[fn f [ptr i128] [bool u64 ptr] c [[entry [[a ptr] [d i128]] [
        [get [[v bool]] [load bool] [a]] [move [[b ptr]] [off] [a d]] [index [[k u64]] [pos] [b]]
        ] [out ret [v k b]]]]]])",
    );
    let x = "[ptr 0 0] [int '1']";
    let buf = "[1 '01' 1 0]";
    expect(
        &run(&i, x, buf, 4),
        "ok",
        &value!([["bool", true], ["int", "1"], ["ptr", 0, 1]]),
    );
    expect(&run(&i, x, "[1 '02' 1 0]", 4), "boolean", &value!([]));
    expect(&run(&i, x, "[1 '' 1 0]", 4), "uninitialized", &value!([]));
    expect(&run(&i, x, "[1 '02' 0 0]", 4), "grant", &value!([]));
    for d in [
        "-1",
        "2",
        "170141183460469231731687303715884105727",
        "-170141183460469231731687303715884105728",
    ] {
        expect(
            &run(&i, &format!("[ptr 0 0] [int '{d}']"), buf, 4),
            "bounds",
            &value!([]),
        );
    }
    for bad in [
        job("[ptr 1 0] [int '1']", buf, 1),
        job("[ptr 0 2] [int '1']", buf, 1),
        job("[ptr 0 0]", buf, 0),
        job(x, "[1 '00aa' 1 0]", 2),
        job(x, "[1 'FF' 1 0]", 2),
        job(x, "[1 '' 2 0]", 2),
    ] {
        assert_eq!(i.run(&bad).unwrap_err().status, Status::Reject);
    }
    for too_big in [
        job(x, buf, 65537),
        job(x, "[4194304 '' 0 0] [1 '' 0 0]", 0),
        job(x, &"[1 '' 1 0] ".repeat(1025), 0),
    ] {
        assert_eq!(i.run(&too_big).unwrap_err().status, Status::Unresolved);
    }
}
