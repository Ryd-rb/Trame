#![forbid(unsafe_code)]
use trame_bootstrap::{Bootstrap, module_frontend};
use trame_native_bootstrap::{Fault, Machine, Region, encoder, scan_headers, scan_record};
use trame_systems_ir_provisional::{
    Module,
    ir::{Decl, Op, Term},
};

#[path = "../lower.rs"]
mod lower;

#[test]
fn graph_identity_depends_on_operands_effects_and_edges() {
    let compiler = Bootstrap::installed().unwrap();
    let (m, contracts) = compiler.linked();
    let emit = |module: &Module| {
        let mut code = String::new();
        lower::module(&mut code, "subject", module, contracts);
        code
    };
    let code = emit(m);
    for reader in [
        "byte_at",
        "skip_horizontal",
        "short_word",
        "decimal16",
        "line_end",
    ] {
        assert_eq!(code.matches(&format!("fn slice_v_{reader}(")).count(), 1);
    }
    assert!(!code.contains("fn slice_v_compile("));
    for variant in 0..4 {
        let mut altered = m.clone();
        let f = altered
            .decls
            .iter_mut()
            .find_map(|d| match d {
                Decl::Function(f) if f.name == "byte_at" => Some(f),
                _ => None,
            })
            .unwrap();
        match variant {
            0 => f.blocks[0].steps[0].op = Op::Simple("le".into()),
            1 => f.blocks[0].steps[0].args.swap(0, 1),
            2 => {
                let bound = f.blocks[0].steps[0].args[1].clone();
                let Term::If(_, yes, _) = &mut f.blocks[0].term else {
                    unreachable!()
                };
                yes.args[1] = bound;
            }
            _ => {
                let Term::Ret(ret) = &mut f.blocks[2].term else {
                    unreachable!()
                };
                let trame_systems_ir_provisional::ir::Value::Int(_, v) = &mut ret[0] else {
                    unreachable!()
                };
                *v = 255.into();
            }
        }
        let code = emit(&altered);
        assert!(!code.contains("ctx.byte_view("));
    }
    let mut renamed = m.clone();
    renamed.entry = format!("renamed_{}", renamed.entry);
    for decl in &mut renamed.decls {
        if let Decl::Function(f) = decl {
            f.name = format!("renamed_{}", f.name);
            for s in f.blocks.iter_mut().flat_map(|b| &mut b.steps) {
                if let Op::Call(to) = &mut s.op {
                    *to = format!("renamed_{to}");
                }
            }
        }
    }
    assert!(emit(&renamed).contains("fn slice_v_renamed_byte_at("));
    let (grammar, contracts) = module_frontend().unwrap();
    let mut code = String::new();
    lower::module(&mut code, "grammar", &grammar, &contracts);
    for reader in [
        "next_token",
        "lex_quoted",
        "lex_utf8",
        "lex_escape",
        "lex_bare",
        "key_equal",
        "key_scalar",
    ] {
        assert_eq!(
            code.matches(&format!("fn slice_v_{reader}(")).count(),
            1,
            "{reader}"
        );
    }
    for writer in ["check_record", "check_headers", "set_word"] {
        assert!(!code.contains(&format!("fn slice_v_{writer}(")));
    }
}

#[derive(Clone, Copy, Debug)]
enum Grant {
    Input,
    Owned,
    Prefix,
    Tail,
    Denied,
    Marks,
    Foreign,
}
type Run = (Result<(u64, u64, u64), Fault>, u64);
fn run<const TRACE: bool>(
    data: &[u8],
    mode: Grant,
    off: i128,
    n: u64,
    i: u64,
    op: u8,
    budget: u64,
) -> Run {
    let mut bytes = data.to_vec();
    let len = data.len();
    let mut marks = vec![true; len];
    let region = match mode {
        Grant::Owned => Region::owned(&mut bytes, 1),
        Grant::Prefix => Region::input(data, 1).unwrap().restrict(0..len - 1, 0..0),
        Grant::Tail => Region::input(data, 1).unwrap().restrict(1..len, 0..0),
        Grant::Denied => Region::input(data, 1).unwrap().restrict(0..0, 0..0),
        Grant::Marks => Region::uninitialized(&mut bytes, &mut marks, 1)
            .unwrap()
            .restrict(0..0, 0..0),
        _ => Region::input(data, 1),
    }
    .unwrap();
    let mut other = [Region::input(data, 1).unwrap()];
    let other = Machine::<false>::new(&mut other, 0).unwrap();
    let mut regions = [region];
    let mut vm = Machine::<TRACE>::new(&mut regions, budget).unwrap();
    let p = if matches!(mode, Grant::Foreign) {
        other.base(0).unwrap()
    } else {
        vm.off(vm.base(0).unwrap(), off).unwrap()
    };
    let result = match op {
        0 => encoder::v_byte_at(&mut vm, p, n, i).map(|(x,)| (x.into(), 0, 0)),
        1 => encoder::v_skip_horizontal(&mut vm, p, n, i).map(|(x,)| (x, 0, 0)),
        2 => encoder::v_line_end(&mut vm, p, n, i).map(|(x, y)| (x.into(), y, 0)),
        3 => encoder::v_short_word(&mut vm, p, n, i).map(|(x, y)| (x, y, 0)),
        _ => encoder::v_decimal16(&mut vm, p, n, i).map(|(x, y, z)| (x.into(), y, z.into())),
    };
    if TRACE {
        assert_eq!(vm.trace().len() as u64, vm.ticks());
        assert_eq!(
            vm.failed_site().is_some(),
            matches!(result,Err(e) if e!=Fault::Limit)
        );
    } else {
        assert!(vm.trace().is_empty());
    }
    assert_eq!(vm.bytes(0).unwrap(), data);
    (result, vm.ticks())
}

#[test]
fn byte_reads_differ_from_eof_even_for_ff_and_replay_all_faults() {
    for x in 0..=u8::MAX {
        assert_eq!(
            run::<false>(&[x], Grant::Input, 0, 1, 0, 0, 7),
            (Ok((x.into(), 0, 0)), 7)
        );
    }
    for mode in [
        Grant::Input,
        Grant::Owned,
        Grant::Prefix,
        Grant::Tail,
        Grant::Denied,
        Grant::Marks,
        Grant::Foreign,
    ] {
        for off in [0, 1, 3, 4] {
            for n in [0, 3, 4, 5, u64::MAX] {
                for i in [0, 1, 3, 4, 5, u64::MAX - 1, u64::MAX] {
                    for budget in (0..=8).chain([u64::MAX]) {
                        let data = &[0, 1, 127, 255];
                        assert_eq!(
                            run::<false>(data, mode, off, n, i, 0, budget),
                            run::<true>(data, mode, off, n, i, 0, budget),
                            "{mode:?} offset {off}, n {n}, index {i}, budget {budget}"
                        );
                    }
                }
            }
        }
    }
    for (mode, i, result, ticks) in [
        (Grant::Foreign, 5, Ok((256, 0, 0)), 3),
        (Grant::Foreign, 0, Err(Fault::Identity), 3),
        (Grant::Marks, 0, Err(Fault::Uninitialized), 4),
        (Grant::Denied, 0, Err(Fault::Access), 4),
        (Grant::Input, 1, Err(Fault::Access), 4),
        (Grant::Input, 2, Err(Fault::Position), 3),
    ] {
        assert_eq!(run::<false>(&[1], mode, 0, 5, i, 0, 7), (result, ticks));
    }
}

#[test]
fn every_budget_for_nested_graphs_and_partial_grants() {
    for data in [
        b" \t  ".as_slice(),
        b"\r\n",
        b"ab012x$",
        b"65535 ",
        b"65536 ",
        b"00",
        b"\xff",
    ] {
        for mode in [
            Grant::Input,
            Grant::Owned,
            Grant::Prefix,
            Grant::Tail,
            Grant::Denied,
            Grant::Marks,
            Grant::Foreign,
        ] {
            for op in 1..=4 {
                for (off, n) in [(0, data.len() as u64), (1, u64::MAX)] {
                    let ticks = run::<true>(data, mode, off, n, 0, op, 500).1;
                    assert!(ticks < 500);
                    for budget in (0..=ticks + 1).chain([u64::MAX]) {
                        assert_eq!(
                            run::<false>(data, mode, off, n, 0, op, budget),
                            run::<true>(data, mode, off, n, 0, op, budget),
                            "{data:?}, {mode:?}, op {op}, budget {budget}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn scanner_matches_trace_and_every_scratch_byte_after_partial_execution() {
    fn check<const TRACE: bool>(
        input: &[u8],
        scratch: &mut [u8],
        headers: bool,
        budget: u64,
    ) -> Result<(u8, u64, u64), Fault> {
        let s = if headers {
            scan_headers::<TRACE>(input, scratch, budget)
        } else {
            scan_record::<TRACE>(input, scratch, budget)
        }?;
        Ok((s.status, s.value, s.ticks))
    }
    for input in [
        b"!s1 [ab1:cd-+ 0 18446744073709551615 + - ~]".as_slice(),
        b"!s1 (abc 1 '\\u{61}bc' 2)",
        b"!s1 'a\\n\\t\\r\\u{10ffff}\xf0\x9f\x90\x9a'",
        b"!s1 '\\u{d800}'",
        b"!s1 '\xe0\x80\x80'",
        b"!s1 18446744073709551616",
        b"!s1 (name A entry a decls [[fn a [] [] contract [[entry [] [] [k ret []]]]]])",
    ] {
        for headers in [false, true] {
            let scratch = vec![0xa5; 8 * (129 + 2 * input.len()) + 3];
            let (_, _, steps) =
                check::<true>(input, &mut scratch.clone(), headers, 500_000).unwrap();
            for budget in [0, 1, steps / 3, steps / 2, steps - 1, steps, u64::MAX] {
                let mut slow = scratch.clone();
                let mut fast = scratch.clone();
                let a = check::<true>(input, &mut slow, headers, budget);
                let b = check::<false>(input, &mut fast, headers, budget);
                assert_eq!(a, b, "{input:?}, budget {budget}");
                assert_eq!(slow, fast);
                assert_eq!(&fast[fast.len() - 3..], &[0xa5; 3]);
            }
        }
    }
}
