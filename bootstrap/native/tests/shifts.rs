use trame_native_bootstrap::{Fault, Machine, Region, ordered_map, vector};

#[path = "../lower.rs"]
mod lower;

#[derive(Clone, Copy, Debug)]
enum Mode {
    Owned,
    Subregion,
    Misaligned,
    Undersized,
    ReadOnly,
    PartialRead,
    PartialWrite,
    SecondWriteDenied,
    Marks,
    InitializedMarks,
    Alias,
    WrongRun,
    WeakAlignment,
    HugeCount,
}
#[derive(Clone, Copy, Debug)]
enum Operation {
    VectorInsert(u64),
    VectorRemove(u64),
    MapInsert(u64),
    MapRemove(u64),
}
type Outcome = (
    Result<(u16, u64, u64), Fault>,
    u64,
    Vec<u8>,
    Vec<u8>,
    Vec<bool>,
    Vec<bool>,
);

fn run<const TRACE: bool>(operation: Operation, mode: Mode, limit: u64) -> Outcome {
    let len = if matches!(mode, Mode::Undersized) {
        40
    } else {
        64
    };
    let mut keys = (0..len).map(|i| (i * 13 + 7) as u8).collect::<Vec<_>>();
    let mut values = keys.clone();
    let start = usize::from(matches!(mode, Mode::Subregion)) * 8;
    for (i, key) in [10u64, 20, 30, 40, 50].iter().enumerate() {
        if start + (i + 1) * 8 <= len {
            keys[start + i * 8..start + (i + 1) * 8].copy_from_slice(&key.to_le_bytes());
            values[start + i * 8..start + (i + 1) * 8].copy_from_slice(&(key * 2).to_le_bytes());
        }
    }
    let mut km = vec![false; len];
    let mut vm = vec![false; len];
    let mut unrelated_storage = [0; 8];
    let mut unrelated_regions = [Region::owned(&mut unrelated_storage, 8).unwrap()];
    let unrelated = Machine::<false>::new(&mut unrelated_regions, 1).unwrap();
    let stale = unrelated.base(0).unwrap();
    let marked = matches!(mode, Mode::Marks | Mode::InitializedMarks);
    let alignment = if matches!(mode, Mode::WeakAlignment) {
        1
    } else {
        8
    };
    let kr = if marked {
        Region::uninitialized(&mut keys, &mut km, 8).unwrap()
    } else if matches!(mode, Mode::ReadOnly) {
        Region::input(&keys, 8).unwrap()
    } else {
        Region::owned(&mut keys, alignment).unwrap()
    };
    let kr = match mode {
        Mode::PartialRead => kr.restrict(16..len, 0..len).unwrap(),
        Mode::PartialWrite => kr.restrict(0..len, 16..len).unwrap(),
        Mode::Subregion => kr.restrict(8..len, 8..len).unwrap(),
        _ => kr,
    };
    let vr = if marked {
        Region::uninitialized(&mut values, &mut vm, 8).unwrap()
    } else {
        Region::owned(&mut values, alignment).unwrap()
    };
    let vr = if matches!(mode, Mode::SecondWriteDenied) {
        vr.restrict(0..len, 0..0).unwrap()
    } else {
        vr
    };
    let mut regions = [kr, vr];
    let mut machine = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let mut p = machine.base(0).unwrap();
    let mut v = machine.base(1).unwrap();
    if matches!(mode, Mode::Subregion | Mode::Misaligned) {
        let delta = if matches!(mode, Mode::Subregion) {
            8
        } else {
            1
        };
        p = machine.off(p, delta).unwrap();
        v = machine.off(v, delta).unwrap();
    }
    if matches!(mode, Mode::Alias) {
        v = p;
    }
    if matches!(mode, Mode::WrongRun) {
        v = stale;
        p = stale;
    }
    // Use normal guest stores to initialize marks, sharing the bounded budget
    // with the tested operation so even interrupted initialization is compared.
    if matches!(mode, Mode::InitializedMarks) {
        // set's read-before-write cannot initialize a fresh element; push can.
        for i in 0..5 {
            vector::v_push(&mut machine, p, 7, i, 10 * (i + 1)).ok();
            vector::v_push(&mut machine, v, 7, i, 20 * (i + 1)).ok();
        }
    }
    let (capacity, count) = if matches!(mode, Mode::HugeCount) {
        ((1u64 << 61) - 1, (1u64 << 61) - 2)
    } else {
        (7, 5)
    };
    let result = match operation {
        Operation::VectorInsert(i) => vector::v_insert(&mut machine, p, capacity, count, i, 25),
        Operation::VectorRemove(i) => vector::v_remove(&mut machine, p, capacity, count, i),
        Operation::MapInsert(key) => {
            ordered_map::v_put(&mut machine, p, v, capacity, count, key, 250)
        }
        Operation::MapRemove(key) => {
            ordered_map::v_remove(&mut machine, p, v, capacity, count, key)
        }
    };
    let ticks = machine.ticks();
    (result, ticks, keys, values, km, vm)
}

#[test]
fn guarded_shifts_preserve_each_budget_fault_partial_write_and_final_state() {
    for operation in [
        Operation::VectorInsert(0),
        Operation::VectorInsert(2),
        Operation::VectorInsert(5),
        Operation::VectorRemove(0),
        Operation::VectorRemove(2),
        Operation::VectorRemove(4),
        Operation::MapInsert(5),
        Operation::MapInsert(25),
        Operation::MapInsert(60),
        Operation::MapRemove(10),
        Operation::MapRemove(30),
        Operation::MapRemove(50),
    ] {
        assert!(run::<false>(operation, Mode::Owned, 1000).0.is_ok());
        for mode in [
            Mode::Owned,
            Mode::Subregion,
            Mode::Misaligned,
            Mode::Undersized,
            Mode::ReadOnly,
            Mode::PartialRead,
            Mode::PartialWrite,
            Mode::SecondWriteDenied,
            Mode::Marks,
            Mode::InitializedMarks,
            Mode::Alias,
            Mode::WrongRun,
            Mode::WeakAlignment,
            Mode::HugeCount,
        ] {
            // 1000 comfortably exceeds these bounded five-element operations,
            // including mark initialization. Check every intervening limit.
            for limit in 0..=1000 {
                assert_eq!(
                    run::<false>(operation, mode, limit),
                    run::<true>(operation, mode, limit),
                    "{operation:?} {mode:?} budget {limit}"
                );
            }
        }
    }
}

fn emitted(module: &trame_systems_ir_provisional::Module, library: &str) -> String {
    let mut out = String::new();
    lower::module(
        &mut out,
        library,
        module,
        &trame_collections_checks::contracts(library),
    );
    out
}

#[test]
fn shifts_probe_before_the_scalar_backedge() {
    for library in ["vector", "ordered_map"] {
        let module =
            trame_systems_ir_provisional::Module::decode(trame_collections_checks::source(library))
                .unwrap();
        let code = emitted(&module, library);
        let lines = code.lines().collect::<Vec<_>>();
        let mut probes = 0;
        for pair in lines.windows(2) {
            if pair[0].contains("ctx.shift_words") {
                probes += 1;
                // The backedge resumes inside the loop, after the probe.
                assert!(pair[1].starts_with("let mut carry_") && pair[1].contains(": loop {"));
            }
        }
        assert_eq!(probes, 2, "{library}");
    }
}

#[test]
fn long_declined_shift_keeps_partial_writes_until_the_last_read_fault() {
    fn insert<const TRACE: bool>(bytes: &mut [u8], limit: u64) -> (Fault, u64) {
        let end = bytes.len();
        // The descending shift can move 511 words before reading word zero.
        let mut regions = [Region::owned(bytes, 8)
            .unwrap()
            .restrict(8..end, 0..end)
            .unwrap()];
        let mut machine = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let p = machine.base(0).unwrap();
        let fault = vector::v_insert(&mut machine, p, 513, 512, 0, 99).unwrap_err();
        if TRACE {
            assert_eq!(machine.trace().len() as u64, machine.ticks());
            let site = machine.failed_site().map(|s| (s.function, s.site));
            assert_eq!(site, (fault == Fault::Access).then_some(("read", "s1")));
        }
        (fault, machine.ticks())
    }

    let initial: Vec<_> = (0u64..513).flat_map(u64::to_le_bytes).collect();
    let mut reference = initial.clone();
    let (fault, ticks) = insert::<true>(&mut reference, u64::MAX);
    assert_eq!(fault, Fault::Access);
    assert_eq!(&reference[..16], &initial[..16]);
    assert_eq!(&reference[16..], &initial[8..512 * 8]);
    for limit in [ticks - 1, ticks, ticks + 1, u64::MAX] {
        let mut bytes = initial.clone();
        let expected = if limit <= ticks {
            (Fault::Limit, limit)
        } else {
            (Fault::Access, ticks)
        };
        assert_eq!(insert::<false>(&mut bytes, limit), expected);
        assert_eq!(bytes, reference);
        let mut traced = initial.clone();
        assert_eq!(insert::<true>(&mut traced, limit), expected);
        assert_eq!(traced, reference);
    }
}

#[test]
fn recognition_requires_exact_helpers_and_loop_graphs() {
    use trame_systems_ir_provisional::{
        Module,
        ir::{Decl, Op, Term},
    };
    for library in ["vector", "ordered_map"] {
        let module = Module::decode(trame_collections_checks::source(library)).unwrap();
        let compiled = emitted(&module, library);
        assert!(compiled.contains("fn read_v_lower_bound("));
        assert!(!compiled.contains("fn read_v_insert("));
        assert!(!compiled.contains("fn read_v_put("));
        assert_eq!(
            emitted(&module, library).matches("ctx.shift_words").count(),
            2
        );
        let mut changed = module.clone();
        for decl in &mut changed.decls {
            if let Decl::Function(f) = decl
                && f.name == "slot"
            {
                f.blocks[0].steps[0].op = Op::Simple("mulw".into());
            }
        }
        assert!(!emitted(&changed, library).contains("ctx.shift_words"));
        assert!(!emitted(&changed, library).contains("fn read_v_lower_bound("));
        let mut changed = module.clone();
        for decl in &mut changed.decls {
            if let Decl::Function(f) = decl {
                for block in &mut f.blocks {
                    if block.name == "shift"
                        && let Term::Go(back) = &mut block.term
                    {
                        // Keep valid types but stop advancing the cursor.
                        let index = if library == "vector" && f.name == "insert" {
                            4
                        } else if library == "ordered_map" && f.name == "put" {
                            6
                        } else if library == "vector" {
                            2
                        } else {
                            3
                        };
                        back.args[index] = trame_systems_ir_provisional::ir::Value::Local(
                            block.params[index].0.clone(),
                        );
                    }
                }
            }
        }
        assert!(!emitted(&changed, library).contains("ctx.shift_words"));
        // Renaming every function and every call is semantically neutral.
        let mut renamed = module.clone();
        renamed.entry = format!("renamed_{}", renamed.entry);
        for decl in &mut renamed.decls {
            if let Decl::Function(f) = decl {
                f.name = format!("renamed_{}", f.name);
                for block in &mut f.blocks {
                    for step in &mut block.steps {
                        if let Op::Call(name) = &mut step.op {
                            *name = format!("renamed_{name}");
                        }
                    }
                }
            }
        }
        assert_eq!(
            emitted(&renamed, library)
                .matches("ctx.shift_words")
                .count(),
            2
        );
    }
}

#[test]
fn reductions_require_the_exact_step_and_carries() {
    use trame_systems_ir_provisional::{
        Module,
        ir::{Decl, Op, Term, Value},
    };
    let m = Module::decode(trame_collections_checks::source("bitset")).unwrap();
    assert!(emitted(&m, "bitset").contains(".count_ones()"));
    let mut changed = m.clone();
    for d in &mut changed.decls {
        if let Decl::Function(f) = d
            && f.name == "count"
        {
            let step = f.blocks.iter_mut().find(|b| b.name == "one").unwrap();
            step.steps[0].op = Op::Simple("subw".into());
        }
    }
    assert!(!emitted(&changed, "bitset").contains(".count_ones()"));
    let mut changed = m;
    for d in &mut changed.decls {
        if let Decl::Function(f) = d
            && f.name == "count"
        {
            let step = f.blocks.iter_mut().find(|b| b.name == "one").unwrap();
            let Term::Go(edge) = &mut step.term else {
                unreachable!()
            };
            edge.args[3] = Value::Local("total".into());
        }
    }
    assert!(!emitted(&changed, "bitset").contains(".count_ones()"));
    let m = Module::decode(trame_indexes_checks::source("sparse_min")).unwrap();
    let mut generated = String::new();
    lower::module(
        &mut generated,
        "sparse_min",
        &m,
        &trame_indexes_checks::contracts("sparse_min"),
    );
    assert_eq!(generated.matches(".leading_zeros()").count(), 2);
}

#[test]
fn commit_requires_exact_storage_and_no_reads_or_edges_after_stores() {
    use trame_systems_ir_provisional::Module;
    let original = std::str::from_utf8(trame_hash_checks::source("hash_map")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "hash_map",
            &m,
            &trame_hash_checks::contracts("hash_map"),
        );
        code
    };
    let code = emit(original);
    assert!(code.contains("fn read_v_put("));
    assert!(code.contains("fn read_v_remove("));
    assert!(!code.contains("fn read_v_clear("));
    // All three variants remain valid, closed Trame programs. They do
    // not satisfy the preflight proof used for terminal word commits.
    for (from, to) in [
        ("[mul] [i [u64 '8']]", "[mulw] [i [u64 '8']]"),
        (
            "[write_value [] [call set_word] [p vi v]]",
            "[observe [[loaded u64]] [call get_word] [p ki]]
             [write_value [] [call set_word] [p vi loaded]]",
        ),
        (
            "[done ret [[u16 '0'] inserted prev]]]",
            "[finish go [result [inserted prev]]]]
             [result [[inserted u64] [prev u64]] [] [done ret [[u16 '0'] inserted prev]]]",
        ),
    ] {
        assert_eq!(original.matches(from).count(), 1);
        let variant = emit(&original.replacen(from, to, 1));
        assert!(!variant.contains("fn read_v_put("), "{from}");
    }
}

#[test]
fn conditional_or_requires_exact_guards_operands_and_back_edges() {
    let original = std::str::from_utf8(trame_graphs_checks::source("dense_graph")).unwrap();
    let compiled = |source: &str| {
        let m = trame_systems_ir_provisional::Module::decode(source.as_bytes()).unwrap();
        let mut text = String::new();
        lower::module(
            &mut text,
            "dense_graph",
            &m,
            &trame_graphs_checks::contracts("dense_graph"),
        );
        text.matches("ctx.conditional_or(").count()
    };
    assert_eq!(compiled(original), 1);
    assert_eq!(
        compiled(
            &original
                .replace("inner", "header")
                .replace("merge", "update")
                .replace("inspect", "scan")
        ),
        1
    );
    for (a, b) in [
        ("[and] [old bit]", "[and] [old i]"),
        ("[eq] [b [u64 '0']]", "[eq] [b [u64 '1']]"),
        ("[or] [old row]", "[xor] [old row]"),
        ("[call write] [p i new]", "[call write] [p k new]"),
        (
            "[s14 if absent [inner [p n k row bit j]]",
            "[s14 if absent [inner [p n k row bit i]]",
        ),
        (
            "[s17 go [inner [p n k row bit j]]]",
            "[s17 go [inner [p n k bit row j]]]",
        ),
        ("[mul] [i [u64 '8']]", "[mulw] [i [u64 '8']]"),
    ] {
        assert_eq!(original.matches(a).count(), 1, "{a}");
        assert_eq!(compiled(&original.replace(a, b)), 0, "{a}");
    }
}

mod field_reads {
    use super::lower;
    use trame_native_bootstrap::{Fault, Machine, Region, avl, radix_prefix, treap};
    use trame_systems_ir_provisional::{
        Module,
        ir::{Decl, Op},
    };

    #[test]
    fn field_loads_must_reach_a_recognized_reader() {
        let m = Module::decode(trame_avl_checks::source("avl")).unwrap();
        let generate = |module: &Module| {
            let mut code = String::new();
            lower::module(
                &mut code,
                "avl",
                module,
                &trame_avl_checks::contracts("avl"),
            );
            code
        };
        let code = generate(&m);
        assert!(code.contains("fn read_v_seek("));
        assert!(!code.contains("fn read_v_put("));
        let mut changed = m;
        for d in &mut changed.decls {
            if let Decl::Function(f) = d
                && f.name == "slot"
            {
                f.blocks[0].steps[0].op = Op::Simple("mulw".into());
            }
        }
        assert!(!generate(&changed).contains("fn read_v_seek("));

        let mut code = String::new();
        lower::module(
            &mut code,
            "radix_prefix",
            &Module::decode(trame_indexes_checks::source("radix_prefix")).unwrap(),
            &trame_indexes_checks::contracts("radix_prefix"),
        );
        assert!(code.contains("fn read_v_walk("));
        assert!(code.contains("fn read_v_longest("));
    }

    type Search = (Result<(u64, u64, u64, u64), Fault>, u64);

    fn seek<const TRACE: bool>(tree: bool, mode: u8, key: u64, limit: u64) -> Search {
        let stride = if tree { 7 } else { 6 };
        let mut words = [0u64; 21];
        words[0] = 10;
        words[2] = match mode {
            1 => u64::MAX, // Overflow while computing a descendant's field.
            2 => 1,        // A cycle must still stop at the exact fuel bound.
            _ => 2,
        };
        words[3] = 3;
        words[stride] = 5;
        words[stride * 2] = 15;
        let bytes = words.map(u64::to_le_bytes);
        let len = if mode == 3 { stride * 8 + 7 } else { 21 * 8 };
        let input = Region::input(&bytes.as_flattened()[..len], 8).unwrap();
        let mut regions = [if mode == 4 {
            input.restrict(0..32, 0..0).unwrap()
        } else {
            input
        }];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let p = m.base(0).unwrap();
        // Exercise commit and replay with a nonzero starting tick count.
        let result = avl::v_field(&mut m, 1, 0).and_then(|_| {
            if tree {
                avl::v_seek(&mut m, p, 1, key)
            } else {
                treap::v_seek(&mut m, p, 1, key)
            }
        });
        (result, m.ticks())
    }

    #[test]
    fn nested_field_costs_survive_hits_misses_and_late_faults() {
        for tree in [false, true] {
            assert_eq!(seek::<false>(tree, 0, 10, 25), (Ok((1, 0, 2, 1)), 25));
            assert_eq!(seek::<false>(tree, 1, 5, 160).0, Err(Fault::Integer));
            assert_eq!(seek::<false>(tree, 2, 5, 160), (Err(Fault::Limit), 160));
            assert_eq!(seek::<false>(tree, 3, 5, 160).0, Err(Fault::Access));
            for mode in 0..=4 {
                for key in [0, 5, 10, 15, 16] {
                    for limit in 0..=160 {
                        assert_eq!(
                            seek::<false>(tree, mode, key, limit),
                            seek::<true>(tree, mode, key, limit),
                            "AVL {tree} mode {mode} key {key} budget {limit}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn radix_field_arithmetic_and_partial_words_retry_exactly() {
        fn query<const TRACE: bool>(
            len: usize,
            limit: u64,
        ) -> (Result<(u16, u64, u64), Fault>, u64) {
            let b = [2u64, 0, 1, 55, 0, 0, 1, 99].map(u64::to_le_bytes);
            let mut regions = [Region::input(&b.as_flattened()[..len], 8).unwrap()];
            let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
            let p = m.base(0).unwrap();
            (radix_prefix::v_longest(&mut m, p, 2, 2, 0), m.ticks())
        }
        assert_eq!(query::<false>(64, 200).0, Ok((0, 99, 1)));
        assert_eq!(query::<false>(63, 200).0, Err(Fault::Access));
        for len in [17, 32, 63, 64] {
            for limit in 0..=200 {
                assert_eq!(query::<false>(len, limit), query::<true>(len, limit));
            }
        }
    }
}

#[test]
fn scans_require_exact_access_selection_and_carry_graphs() {
    for (library, marker, mutations) in [
        (
            "vector",
            "crate::words::skip_misses(",
            &[
                ("[eq] [x y]", "[eq] [i y]"),
                (
                    "[call read] [p i]]\n      [s7 [[same",
                    "[call read] [p n]]\n      [s7 [[same",
                ),
                ("[s10 go [loop [p n x j]]]", "[s10 go [loop [p n x i]]]"),
                (
                    "[s9 [[j u64]] [add] [i [u64 '1']]]",
                    "[s9 [[j u64]] [add] [i [u64 '2']]]",
                ),
                (
                    "[s5 if more [check [p n x i]]",
                    "[s5 if more [check [p x n i]]",
                ),
                ("[mul] [i [u64 '8']]", "[mulw] [i [u64 '8']]"),
            ],
        ),
        (
            "weighted_csr",
            "crate::words::scan_frontier(",
            &[
                ("[eq] [state [u64 '1']]", "[eq] [state [u64 '2']]"),
                ("[lt] [value dist]", "[le] [value dist]"),
                ("[or] [less empty]", "[and] [less empty]"),
                (
                    "[s51 [[value u64]] [call read] [d i]]",
                    "[s51 [[value u64]] [call read] [s i]]",
                ),
                (
                    "[scan [d s n next [bool +] i value]]",
                    "[scan [d s n next [bool +] best value]]",
                ),
                (
                    "[s48 [[next u64]] [add] [i [u64 '1']]]",
                    "[s48 [[next u64]] [add] [i [u64 '2']]]",
                ),
            ],
        ),
    ] {
        let text = std::str::from_utf8(if library == "vector" {
            trame_collections_checks::source(library)
        } else {
            trame_paths_checks::source(library)
        })
        .unwrap()
        .replace("\r\n", "\n");
        let compiled = |source: &str| {
            let module = trame_systems_ir_provisional::Module::decode(source.as_bytes()).unwrap();
            let code = if library == "vector" {
                emitted(&module, library)
            } else {
                let mut out = String::new();
                lower::module(
                    &mut out,
                    library,
                    &module,
                    &trame_paths_checks::contracts(library),
                );
                out
            };
            code.matches(marker).count()
        };
        assert_eq!(compiled(&text), 1, "{library}");
        assert_eq!(
            compiled(
                &text
                    .replace("loop ", "cycle_ ")
                    .replace("scan ", "advance_ ")
            ),
            1
        );
        for (a, b) in mutations {
            let start = if library == "vector" && !a.starts_with("[mul]") {
                text.find("[fn find ").unwrap()
            } else {
                0
            };
            let changed = format!("{}{}", &text[..start], text[start..].replacen(a, b, 1));
            assert_ne!(text, changed, "{a}");
            assert_eq!(compiled(&changed), 0, "{a}");
        }
    }
}

#[test]
fn heap_summaries_require_the_entire_sift_and_both_access_helpers() {
    let source = std::str::from_utf8(trame_collections_checks::source("heap")).unwrap();
    let code = |s: &str| {
        let module = trame_systems_ir_provisional::Module::decode(s.as_bytes()).unwrap();
        let mut text = String::new();
        lower::module(
            &mut text,
            "subject",
            &module,
            &trame_collections_checks::contracts("heap"),
        );
        [
            text.matches("ctx.sift_up(").count(),
            text.matches("ctx.sift_down(").count(),
        ]
    };
    assert_eq!(code(source), [1, 1]);
    let renamed = source
        .replace("sift_up", "lift")
        .replace("sift_down", "lower")
        .replace("parent", "above")
        .replace("chosen", "picked")
        .replace("lift_contract", "sift_up_contract")
        .replace("lower_contract", "sift_down_contract");
    assert_eq!(code(&renamed), [1, 1]);
    for (from, to, expected) in [
        ("[mul] [i [u64 '8']]", "[mulw] [i [u64 '8']]", [0, 0]),
        ("[call slot] [p i]", "[call slot] [p [u64 '0']]", [0, 0]),
        ("[store u64] [q x]", "[store u64] [q [u64 '0']]", [0, 0]),
        ("[eq] [i [u64 '0']]", "[eq] [i [u64 '1']]", [0, 1]),
        ("[sub] [i [u64 '1']]", "[subw] [i [u64 '1']]", [0, 1]),
        (
            "[div] [before [u64 '2']]",
            "[div] [before [u64 '3']]",
            [0, 1],
        ),
        (
            "[s4 [[y u64]] [call read] [p j]]",
            "[s4 [[y u64]] [call read] [p i]]",
            [0, 1],
        ),
        ("[lt] [x y]", "[le] [x y]", [0, 1]),
        (
            "[s7 [] [call write] [p i y]]",
            "[s7 [] [call write] [p j y]]",
            [0, 1],
        ),
        ("[s8 go [loop [p j x]]]", "[s8 go [loop [p i x]]]", [0, 1]),
        (
            "[s9 [] [call write] [p i x]]",
            "[s9 [] [call write] [p i i]]",
            [0, 1],
        ),
        ("[mul] [i [u64 '2']]", "[mulw] [i [u64 '2']]", [1, 0]),
        ("[lt] [left n]", "[lt] [left i]", [1, 0]),
        ("[call read] [p left]", "[call read] [p i]", [1, 0]),
        ("[lt] [right n]", "[le] [right n]", [1, 0]),
        ("[call read] [p right]", "[call read] [p left]", [1, 0]),
        ("[lt] [z y]", "[le] [z y]", [1, 0]),
        (
            "[select] [less right left]",
            "[select] [less left right]",
            [1, 0],
        ),
        ("[select] [less z y]", "[select] [less y z]", [1, 0]),
        ("[lt] [y x]", "[le] [y x]", [1, 0]),
        (
            "[s15 [] [call write] [p i y]]",
            "[s15 [] [call write] [p i x]]",
            [1, 0],
        ),
        (
            "[s16 go [loop [p n j x]]]",
            "[s16 go [loop [p n j y]]]",
            [1, 0],
        ),
        (
            "[s17 [] [call write] [p i x]]",
            "[s17 [] [call write] [p x i]]",
            [1, 0],
        ),
    ] {
        assert!(source.contains(from), "{from}");
        assert_eq!(code(&source.replacen(from, to, 1)), expected, "{from}");
    }
}
