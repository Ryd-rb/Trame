use std::collections::BTreeMap;
// Historical mutation corpus is converted explicitly offline before compilation.
fn expand(bytes: &[u8]) -> Result<trame_kernel::Expansion, String> {
    trame_kernel::expand(trame_source::migrate(bytes)?.as_bytes())
}
use trame_systems_ir_provisional::{Module, machine::*};

fn word(n: i32) -> Data {
    Data::integer("i32", n).unwrap()
}
fn machine(code: &str, args: Vec<Data>, n: usize, write: bool) -> Machine {
    let e = expand(code.as_bytes()).unwrap();
    let m = Module::decode(e.source.as_bytes()).unwrap();
    let mut store = BTreeMap::new();
    let mut grants = Effects::default();
    if n != 0 {
        store.insert(1, Allocation::owned(vec![0; n * 4], true, 4, 0).unwrap());
        grants.reads.push(Range {
            allocation: 1,
            start: 0,
            end: (4 * n) as u64,
        });
        if write {
            grants.writes = grants.reads.clone();
        }
    }
    Machine::new(m, &e.contracts, args, store, grants).unwrap()
}
fn ptr() -> Data {
    Data::Ptr(Pointer {
        allocation: 1,
        offset: 0,
    })
}

// Same-width function names make the size of the legacy expansion exact.
// Hit both byte ceilings through the public compiler with real source.
fn many_edges(count: usize) -> String {
    use std::fmt::Write;
    let mut src = String::from("!k2 (name edges entry f0000 const () decls :\n");
    for i in 0..count {
        write!(src, "  fn f{i:04} i").unwrap();
        for j in 0..30 {
            write!(src, " v{j:02}").unwrap();
        }
        src.push_str(" ::\n");
        for _ in 0..12 {
            src.push_str("    if lt v00 v01 ::\n      set v00 ++ v00 v26\n");
        }
        src.push_str("    return ++ v00 v25\n");
    }
    src.push_str(")\n");
    src
}

#[test]
fn large_graph_uses_short_local_names_only_at_the_transport_boundary() {
    use trame_compact::LIMIT;
    use trame_finite::source::Source;
    let expand = |n| trame_kernel::expand(many_edges(n).as_bytes()).unwrap();
    let normal = expand(1).source;
    assert!(normal.contains("[p25 i32] [p26 i32]"));
    let width = expand(2).source.len() - normal.len();
    let header = normal.len() - width;
    let fits = (LIMIT - header) / width;
    assert!((1..1024).contains(&fits));
    let regular = expand(fits).source;
    assert_eq!(regular.len(), header + width * fits);
    assert!(regular.contains("[p25 i32] [p26 i32]"));
    drop(regular);

    let n = fits + 1;
    let code = many_edges(n);
    assert!(header + n * width > LIMIT);
    let e = trame_kernel::expand(code.as_bytes()).unwrap();
    assert!(e.source.len() <= LIMIT);
    assert!(e.source.contains("[z i32] [p26 i32]"));
    let short = (e.source.len() - header) / n;
    assert_eq!(header + n * short, e.source.len());
    let changed = e.source.replacen("[addw] [a p26]", "[addw] [a z]", 1);
    assert_ne!(changed, e.source);
    let checker = Source::kernel(code.as_bytes()).unwrap();
    assert!(checker.check_expansion(changed.as_bytes()).is_err());
    let mut args = vec![word(0); 30];
    args[0] = word(1);
    args[1] = word(3);
    args[25] = word(4);
    args[26] = word(5);
    let mut m = Machine::new(
        e.module,
        &e.contracts,
        args,
        BTreeMap::new(),
        Effects::default(),
    )
    .unwrap();
    m.run_isolated(256).unwrap();
    assert_eq!(m.result(0).unwrap(), [word(10)]);

    let over = (LIMIT - header) / short + 1;
    assert!(over <= 1024 && over > n);
    let src = many_edges(over);
    assert!(src.len() <= LIMIT);
    assert_eq!(
        trame_kernel::expand(src.as_bytes()).err().unwrap(),
        "expanded module size"
    );
}

#[test]
fn wide_declaration_table_resolves_high_indices_and_rejects_overflow() {
    use std::fmt::Write;
    use trame_finite::source::Source;
    let mut code = String::from("!k2 (\nname batch\nentry run\nconst ()\ndecls :\n");
    for i in 0..1023 {
        writeln!(code, "  fn part{i} i x ::\n    return add x {i}").unwrap();
    }
    code.push_str("  fn run i x ::\n    return add part512 x part1022 x\n)\n");
    let src = code.as_bytes();
    let e = trame_kernel::expand(src).unwrap();
    let checker = Source::kernel(src).unwrap();
    let report = checker.check_expansion(e.source.as_bytes()).unwrap();
    assert_eq!(report.functions, 1024);
    trame_kernel::compile(src).unwrap();
    let mut m = Machine::new(
        e.module,
        &e.contracts,
        vec![word(3)],
        BTreeMap::new(),
        Effects::default(),
    )
    .unwrap();
    m.run_isolated(64).unwrap();
    assert_eq!(m.result(0).unwrap(), [word(1540)]);
    let duplicate = code.replace("fn part1022 ", "fn part512 ");
    assert!(trame_kernel::expand(duplicate.as_bytes()).is_err());
    assert!(Source::kernel(duplicate.as_bytes()).is_err());
    let extra = code.replace("  fn run", "  fn extra i x ::\n    return x\n  fn run");
    assert_eq!(
        trame_kernel::expand(extra.as_bytes()).err().unwrap(),
        "kernel declaration limit"
    );
    assert_eq!(
        Source::kernel(extra.as_bytes()).err().unwrap(),
        "source kernel declaration limit"
    );
}

#[test]
fn wide_product_then_single_division_and_checked_narrowing() {
    let src = "!k1 (name demo entry scale const () decls [
        [fn scale [a i32 b i32 c i32] i32 [[ret [muldiv a b c]]]]
    ])";
    trame_kernel::compile(trame_source::migrate(src.as_bytes()).unwrap().as_bytes()).unwrap();
    for (a, b, c) in [
        (65536, 65536, 65536),
        (-5, 7, 3),
        (5, 7, -3),
        (i32::MIN, i32::MIN, i32::MIN),
        (i32::MAX, i32::MAX, i32::MAX),
        (i32::MIN, 1, -1),
        (i32::MAX, 2, 1),
        (0, 1, 0),
    ] {
        let mut m = machine(src, vec![word(a), word(b), word(c)], 0, false);
        let result = m.run_isolated(7);
        match (i64::from(a) * i64::from(b))
            .checked_div(i64::from(c))
            .and_then(|q| i32::try_from(q).ok())
        {
            Some(q) => {
                result.unwrap();
                assert_eq!(m.result(0).unwrap(), [word(q)]);
                assert_eq!(m.tick(), 7);
            }
            None => {
                assert!(result.is_err());
                assert_eq!(m.tick(), if c == 0 { 4 } else { 5 });
            }
        }
    }
}

#[test]
fn hex_literals_preserve_all_bits() {
    let src = "!k1 (name demo entry main const (high [hex '80000000']) decls [
        [fn main [] i32 [[ret [or high [hex 'ff00AA']]]]]
    ])";
    let mut m = machine(src, vec![], 0, false);
    m.run_isolated(2).unwrap();
    assert_eq!(m.result(0).unwrap(), [word(i32::MIN | 0xff00aa)]);
    for bad in ["''", "'000000000'", "'-1'", "'xyz'", "4", "'1' '2'"] {
        for token in ["'80000000'", "'ff00AA'"] {
            assert!(expand(src.replace(token, bad).as_bytes()).is_err());
        }
    }
}

#[test]
fn nested_ranges_bounds_and_phi_values() {
    const CODE: &str = "!k1 (name demo entry main const (stride 3) decls [
      [fn val [x i32] i32 [[if [lt x 0] [[ret [neg x]]]] [ret x]]]
      [fn main [z buf n i32] i32 [
        [let s 0]
        [for y 0 n [
          [for x 0 stride [
            [let i [add [mul y stride] x]]
            [if [eq x 1] [[let k [val [sub y 4]]] [set s [sub s k]]] [[set s [add s i]]]]
            [put z i s]
          ]]
          [set n 0]
        ]]
        [while [gt n 0] [[set n [sub n 1]]]]
        [ret s]
      ]]
    ])";
    for rows in 0..10 {
        let mut m = machine(CODE, vec![ptr(), word(rows)], 30, true);
        m.run_isolated(5000).unwrap();
        let mut sum = 0;
        for i in 0i32..rows * 3 {
            sum += if i % 3 == 1 { -(i / 3 - 4).abs() } else { i };
            let bytes = m.allocation(1).unwrap().bytes();
            assert_eq!(bytes[i as usize * 4..][..4], sum.to_le_bytes());
        }
        assert_eq!(m.result(0).unwrap(), [word(sum)]);
        assert_eq!(m.trace().len() as u64, m.tick());
    }
}

#[test]
fn signed_shifts_wrapping_and_ordered_arguments() {
    let code = "!k1 (name demo entry run const () decls [
      [fn blend [x i32 y i32] i32 [[ret [xor [shl x 5] [lsr y 11]]]]]
      [fn run [z i32 a i32] i32 [
        [while [lt a 3] [[set z [addw [blend z a] [asr z 2]]] [set a [add a 1]]]]
        [ret [max [min z 20000] [neg 10000]]]
      ]]
    ])";
    for seed in [i32::MIN, -10012, -1, 0, 1, 15, i32::MAX] {
        let mut m = machine(code, vec![word(seed), word(-2)], 0, false);
        m.run_isolated(1000).unwrap();
        let mut x = seed;
        for i in -2i32..3 {
            x = ((x << 5) ^ ((i as u32 >> 11) as i32)).wrapping_add(x >> 2);
        }
        assert_eq!(m.result(0).unwrap(), [word(x.clamp(-10000, 20000))]);
    }
}

#[test]
fn no_implicit_grant_or_hidden_limit_escape() {
    let code = "!k1 (name demo entry put_at const () decls [
        [fn put_at [a buf i i32] void [[put a i 8] [ret]]]
    ])";
    for (i, w) in [(-1, true), (1, true), (0, false)] {
        let mut m = machine(code, vec![ptr(), word(i)], 1, w);
        assert!(m.run_isolated(40).is_err());
        assert_eq!(m.allocation(1).unwrap().bytes(), [0; 4]);
        assert_eq!(m.tick(), if i < 0 { 2 } else { 3 });
    }
    let mut m = machine(code, vec![ptr(), word(0)], 1, true);
    m.run_isolated(5).unwrap();
    assert_eq!(m.allocation(1).unwrap().bytes(), 8i32.to_le_bytes());
    assert_eq!(m.tick(), 5);
    let loop_code =
        "!k1 (name demo entry run const () decls [[fn run [go bool] void [[while go []] [ret]]]])";
    let mut m = machine(loop_code, vec![Data::Bool(true)], 0, false);
    assert!(m.run_isolated(20).is_err());
    assert_eq!(m.tick(), 20);
}

#[test]
fn bitsets_use_unsigned_positions_and_a_signed_word_result() {
    let program = "!k1 (name demo entry flags const (a 0 z 31 flags [bits z a 31]) decls [
        [fn flags [p i32] i32 [[ret [or flags [bits p 2 2]]]]]
    ])";
    for p in 0..32 {
        let mut m = machine(program, vec![word(p)], 0, false);
        m.run_isolated(40).unwrap();
        assert_eq!(m.result(0).unwrap(), [word(i32::MIN | 5 | (1 << p))]);
    }
    for p in [-1, 32, 255, 256, i32::MIN, i32::MAX] {
        let mut m = machine(program, vec![word(p)], 0, false);
        assert!(m.run_isolated(40).is_err());
        assert_eq!(m.tick(), u64::from((0..256).contains(&p)));
    }
    for set in [
        "[bits]",
        "[bits 32]",
        "[bits +]",
        "[bits flags]",
        "[bits unseen]",
    ] {
        assert!(expand(program.replace("[bits z a 31]", set).as_bytes()).is_err());
    }
}

#[test]
fn rejects_bad_programs_even_inside_untaken_arms() {
    for body in [
        "[if - [[put a 0 1]]] [ret n]",
        "[let n 7] [ret n]",
        "[if + [[let z 1]]] [ret z]",
        "[if n [[ret 1]]] [ret 2]",
        "[let z 1] [set z +] [ret n]",
        "[ret a]",
        "[ret n] [ret n]",
        "[ret [main a n]]",
        "[ret [load a]]",
        "[ret [shl n 32]]",
        "[ret [bits]]",
        "[ret [bits 0 32]]",
        "[ret [bits 1 -]]",
        "[ret [bits a]]",
        "[for k 0 n [[set k 0]]] [ret n]",
        "[ret [add n +]]",
        "[ret [muldiv n n]]",
        "[ret [muldiv n + 4]]",
        "[ret 2147483648]",
        "[set a a] [ret n]",
        "[ret [select + 1 -]]",
        "[let t [get n 4]] [ret t]",
        "[set n 1]",
        "[ret [invoke a]]",
        "[put a 0 0] [ret 0]",
        "[ret [get a 1]] [set n 0]",
    ] {
        let src = format!(
            "!k1 (name demo entry main const () decls [[fn main [a view n i32] i32 [{body}]]])"
        );
        assert!(expand(src.as_bytes()).is_err(), "{body}");
    }
    for source in [
        "!s1 (name a entry main const () decls [[fn main [] void [[ret]]]])",
        "!k1 (name a entry main const () decls [[fn main [] void [[ret]]]] extra +)",
        "!k1 (name a entry main const (x 1 x 2) decls [[fn main [] void [[ret]]]])",
        "!k1 (name a entry main const () decls [[fn main [] void [[ret]]]]) x",
        "!k1 (name a entry main const () decls [[fn leak [p buf] void [[put p 0 1] [ret]]] [fn main [p view] void [[leak p] [ret]]]])",
        "!k1 (name a entry main const () decls [[fn main [p buf] buf [[ret p]]]])",
        "!k1 (name x entry bad const () decls [[fn bad [p bool] void [[if p [[ret]]]]]])",
    ] {
        assert!(expand(source.as_bytes()).is_err(), "{source}");
    }
}
