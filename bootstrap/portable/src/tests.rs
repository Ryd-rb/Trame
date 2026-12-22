//! Small, separately checked modules exercise faults outside the fixed
//! compiler. The test decoder is private to this crate and compiled only here.
use super::*;
use trame_code_seed as seed;
use trame_systems_ir_provisional::{
    Module,
    ir::{Contract, Contracts, Decl},
};
mod sites;
#[path = "../verify.rs"]
mod verify;

const SWAP: &str = "!s1 (name M entry f decls [
 [fn g [u8 u8] [u8 u8] gc [
   [a [[x u8] [y u8]] [] [a1 go [b [y x]]]]
   [b [[x u8] [y u8]] [[x1 [[v bool]] [eq] [x y]]] [b1 if v [b [y x]] [c [x y]]]]
   [c [[x u8] [y u8]] [] [r ret [x y]]]
   [z [] [] [bad ret [[u8 '255'] [u8 '0']]]]
 ]]
 [fn f [u8 u8] [u8 u8] fc [
   [a [[x u8] [y u8]] [[invoke [[i u8] [j u8]] [call g] [x y]]] [r ret [i j]]]
 ]]
])";

fn emit(src: &str, cap: usize) -> (u8, u64, Vec<u8>) {
    let mut scratch = vec![0xa5; 8 * (130 + 3 * src.len())];
    let mut marks = vec![0; scratch.len() / 8];
    let mut out = vec![0xa5; 8 * cap];
    let mut ready = vec![0; cap];
    let (status, n, _, events) = seed::emit::<false>(
        src.as_bytes(),
        seed::StorageLoan {
            scratch: &mut scratch,
            scratch_marks: &mut marks,
            output: &mut out,
            output_marks: &mut ready,
        },
        2_000_000,
    )
    .unwrap();
    assert!(events.is_empty());
    if status == 0 {
        out.truncate(n as usize * 8)
    }
    (status, n, out)
}
fn compile(src: &str) -> (Module, Contracts, Vec<u8>, String) {
    let m = Module::decode(src.as_bytes()).unwrap();
    let mut contracts = Contracts::new();
    for d in &m.decls {
        let Decl::Function(f) = d else {
            panic!("test function")
        };
        let contract = Contract {
            inputs: f.inputs.clone(),
            outputs: f.outputs.clone(),
            ..Contract::default()
        };
        if let Some(old) = contracts.insert(f.contract.clone(), contract) {
            assert_eq!(old.inputs, f.inputs);
            assert_eq!(old.outputs, f.outputs)
        }
    }
    let (s, k, bytes) = emit(src, src.len());
    assert_eq!(s, 0, "emitter diagnostic {s} at {k}");
    let names = verify::verify(&m, &contracts, &bytes).unwrap();
    (m, contracts, bytes, names)
}
fn run<const N: usize>(
    src: &str,
    inputs: &[Slot],
    regions: &mut [Region<'_>],
    limit: u64,
) -> Result<(u64, [Slot; N]), Stop> {
    let (_, _, bytes, names) = compile(src);
    let p = Program::decode(&bytes, &names).unwrap();
    let mut frames = [Frame::default(); 8];
    let mut registers = [Slot::default(); 64];
    let mut transfer = [Slot::default(); 16];
    let mut ticks = 0;
    let r = p.run(
        "f",
        inputs,
        regions,
        Workspace {
            frames: &mut frames,
            registers: &mut registers,
            transfer: &mut transfer,
        },
        limit,
        |e| {
            ticks += 1;
            assert_eq!(e.tick, ticks)
        },
    );
    if let Err(e) = &r {
        assert_eq!(e.completed, ticks)
    }
    let (t, n) = r?;
    assert_eq!((t, n), (ticks, N));
    Ok((t, transfer[..n].try_into().unwrap()))
}
fn u(v: u8) -> Slot {
    Slot::number(3, u128::from(v)).unwrap()
}

#[test]
fn separate_resolution_and_parallel_edge_assignments() {
    let (t, out) = run::<2>(SWAP, &[u(10), u(20)], &mut [], 100).unwrap();
    assert_eq!(out, [u(20), u(10)]);
    assert_eq!(t, 6);
    let e = run::<2>(SWAP, &[u(1), u(1)], &mut [], 101).unwrap_err();
    assert_eq!((e.fault, e.completed), (Fault::Limit, 101));
    for n in 0..t {
        let e = run::<2>(SWAP, &[u(1), u(2)], &mut [], n).unwrap_err();
        assert_eq!((e.fault, e.completed), (Fault::Limit, n));
    }
    let escaped = SWAP
        .replace("[call g]", "[call '\\u{67}']")
        .replace("[b [y x]]", "['\\u{62}' [y x]]");
    assert_eq!(compile(&escaped).2, compile(SWAP).2);
}

#[test]
fn every_word_including_each_unreachable_literal_is_bound() {
    let (m, c, mut bytes, _) = compile(SWAP);
    for i in 0..bytes.len() {
        bytes[i] ^= 1;
        let error = verify::verify(&m, &c, &bytes).unwrap_err();
        assert!(error.starts_with(&format!("word {} ", i / 8)));
        bytes[i] ^= 1;
    }
    for i in [0, 1, 7, 8, bytes.len() - 1] {
        assert!(
            verify::verify(&m, &c, &bytes[..i])
                .unwrap_err()
                .starts_with("truncated word")
        )
    }
    bytes.push(0);
    assert!(
        verify::verify(&m, &c, &bytes)
            .unwrap_err()
            .starts_with("trailing byte")
    );
    assert_eq!(emit(&SWAP.replace("'255'", "'256'"), 1024).0, 37);
    let k = emit(SWAP, 0);
    assert_eq!((k.0, k.1), (63, (bytes.len() / 8) as u64));
    let n = k.1 as usize;
    assert_eq!(emit(SWAP, n - 1).0, 63);
    assert_eq!(emit(SWAP, n).0, 0);
}

#[test]
fn full_width_and_signed_literals() {
    let src="!s1 (name M entry f decls [[fn f [] [i8 i64 i128 u128 bool] c [
       [a [] [] [r ret [[i8 '-128'] [i64 '-9223372036854775808'] [i128 '-170141183460469231731687303715884105728'] [u128 '340282366920938463463374607431768211455'] [bool +]]]]
    ]]])";
    let (_, out) = run::<5>(src, &[], &mut [], 1).unwrap();
    assert_eq!(out[0].as_signed().unwrap(), -128);
    assert_eq!(out[1].as_signed().unwrap(), i128::from(i64::MIN));
    assert_eq!(out[2].as_signed().unwrap(), i128::MIN);
    assert_eq!(out[3].bits, u128::MAX);
    assert_eq!(out[4], Slot::flag(true));
    let (_, other) = run::<5>(&src.replace("[bool +]", "[bool -]"), &[], &mut [], 1).unwrap();
    assert_eq!(other[4], Slot::flag(false));
}
#[test]
fn unsupported_valid_forms_are_explicit() {
    let root = "!s1 (name M entry f decls [[fn f [] [] c [[a [] [] [s ret []]]]]])";
    for extra in ["[static x bool '00']", "[import x procedure ext]"] {
        assert_eq!(
            emit(&root.replace("[fn f", &format!("{extra} [fn f")), 64).0,
            61
        )
    }
    let bad = root.replace("[a [] []", "[a [] [[k [[x u8]] [add] [[u8 '1'] [bool +]]]]");
    assert_eq!(emit(&bad, 64).0, 45);
    let immediate = root.replace("[a [] []", "[a [] [[k [[x ptr]] [stack '8'] [[u64 '8']]]]");
    assert_eq!(emit(&immediate, 64).0, 61);
}

fn operation(op: &str, ty: &str, src: &str) -> String {
    format!(
        "!s1 (name M entry f decls [[fn f [] [{ty}] c [[a [] [[v [[z {ty}]] [{op}] [{src}]]] [r ret [z]]]]]])"
    )
}
#[test]
fn arithmetic_and_shift_faults_stop_before_the_event() {
    for (op, t, args, fault) in [
        ("add", "u8", "[u8 '255'] [u8 '1']", Fault::Integer),
        ("sub", "i8", "[i8 '-128'] [i8 '1']", Fault::Integer),
        ("cast u64", "u64", "[i128 '-1']", Fault::Integer),
        (
            "cast i128",
            "i128",
            "[u128 '340282366920938463463374607431768211455']",
            Fault::Integer,
        ),
        ("shl", "u8", "[u8 '1'] [u8 '8']", Fault::Shift),
        ("div", "u64", "[u64 '0'] [u64 '0']", Fault::Integer),
        ("rem", "i8", "[i8 '-128'] [i8 '-1']", Fault::Integer),
    ] {
        let err = run::<1>(&operation(op, t, args), &[], &mut [], 20).unwrap_err();
        assert_eq!((err.fault, err.completed), (fault, 0));
    }
    for (op, t, args, expected) in [
        ("addw", "u8", "[u8 '255'] [u8 '1']", 0),
        ("subw", "i8", "[i8 '-128'] [i8 '1']", 127),
        ("mulw", "u8", "[u8 '254'] [u8 '2']", 252),
        ("lsr", "i8", "[i8 '-128'] [u8 '4']", 8),
        ("asr", "i8", "[i8 '-128'] [u8 '4']", 248),
        ("bits u8", "u8", "[i8 '-1']", 255),
        ("inv", "bool", "[bool -]", 1),
    ] {
        let (ticks, [v]) = run::<1>(&operation(op, t, args), &[], &mut [], 2).unwrap();
        assert_eq!((ticks, v.bits), (2, expected))
    }
}

#[test]
fn memory_grants_readiness_and_boundaries() {
    let p = Slot::pointer(0, 0);
    let load = "!s1 (name M entry f decls [[fn f [ptr] [bool] c [[a [[p ptr]] [[v [[b bool]] [load bool] [p]]] [r ret [b]]]]]])";
    let bad = run::<1>(load, &[p], &mut [Region::input(&[2], 1)], 2).unwrap_err();
    assert_eq!((bad.fault, bad.completed), (Fault::Boolean, 0));
    let wide = load.replace("bool", "u16");
    for (offset, align, expected) in [
        (1, 2, Fault::Alignment),
        (0, 1, Fault::Alignment),
        (3, 2, Fault::Access),
    ] {
        let at = Slot::pointer(0, offset);
        let err = run::<1>(&wide, &[at], &mut [Region::input(&[0; 4], align)], 2).unwrap_err();
        assert_eq!((err.fault, err.completed), (expected, 0))
    }
    let onepast = "!s1 (name M entry f decls [[fn f [ptr] [u64] c [[a [[p ptr]] [
        [j [[q ptr]] [off] [p [i128 '2']]] [k [[n u64]] [pos] [q]]] [r ret [n]]]]]])";
    let mut regs = [Region::input(&[7, 8], 1)];
    assert_eq!(
        run::<1>(onepast, &[p], &mut regs, 3).unwrap(),
        (3, [Slot::word(2)])
    );
    for n in ["3", "-1", "170141183460469231731687303715884105727"] {
        let err = run::<1>(
            &onepast.replace("'2'", &format!("'{n}'")),
            &[p],
            &mut regs,
            3,
        )
        .unwrap_err();
        assert_eq!((err.fault, err.completed), (Fault::Position, 0));
    }
    let readback = wide.replace(
        "[v [[b u16]]",
        "[s [] [store u16] [p [u16 '513']]] [v [[b u16]]",
    );
    let mut buf = [0xa5; 2];
    let mut mask = [0xff; 1];
    let mut no_write = [Region::fresh(&mut buf, &mut mask, 2, 0..2, 0..0).unwrap()];
    assert_eq!(
        run::<1>(&wide, &[p], &mut no_write, 3).unwrap_err().fault,
        Fault::Uninitialized
    );
    assert_eq!(
        run::<1>(&readback, &[p], &mut no_write, 3)
            .unwrap_err()
            .fault,
        Fault::Access
    );
    assert_eq!(buf, [0xa5; 2]);
    for (limit, completed) in [(0, 0), (1, 1), (2, 2)] {
        buf.fill(0xa5);
        let mut regions = [Region::fresh(&mut buf, &mut mask, 2, 0..2, 0..2).unwrap()];
        let err = run::<1>(&readback, &[p], &mut regions, limit).unwrap_err();
        assert_eq!((err.fault, err.completed), (Fault::Limit, completed));
        assert_eq!(
            (buf, mask),
            if limit == 0 {
                ([0xa5; 2], [0])
            } else {
                ([1, 2], [3])
            }
        );
    }
    let mut no_read = [Region::fresh(&mut buf, &mut mask, 2, 0..0, 0..2).unwrap()];
    let err = run::<1>(&readback, &[p], &mut no_read, 3).unwrap_err();
    assert_eq!((err.fault, err.completed), (Fault::Access, 1));
    let mut full = [Region::fresh(&mut buf, &mut mask, 2, 0..2, 0..2).unwrap()];
    let (ticks, [v]) = run::<1>(&readback, &[p], &mut full, 3).unwrap();
    assert_eq!((ticks, v.bits), (3, 513));
}

#[test]
fn call_frames_are_bounded_and_do_not_leak_into_the_next_invocation() {
    let src =
        "!s1 (name M entry f decls [[fn f [] [] c [[a [] [[k [] [call f] []]] [r ret []]]]]])";
    let fault = run::<0>(src, &[], &mut [], 1000).unwrap_err();
    assert_eq!((fault.fault, fault.completed), (Fault::Storage, 7));
    let fault = run::<0>(src, &[], &mut [], 7).unwrap_err();
    assert_eq!((fault.fault, fault.completed), (Fault::Limit, 7));
}
