use trame_bootstrap::{Bootstrap, IMAGE_CAPACITY};
use trame_collections_checks::{execute, pointer, uint};
use trame_native_bootstrap::{Machine as Native, *};
use trame_systems_ir_provisional::machine::{Data, Effect, Machine as Reference};

fn scalar(d: &Data) -> u64 {
    match d {
        Data::Int(_, v) => u64::try_from(v).unwrap(),
        _ => panic!("expected unsigned scalar"),
    }
}
fn bits(bytes: &[u8]) -> u128 {
    let mut b = [0; 16];
    b[..bytes.len()].copy_from_slice(bytes);
    u128::from_le_bytes(b)
}

fn match_trace(m: &Native<'_, '_, true>, other: &Reference) {
    compare_trace(m.ticks(), m.trace(), other)
}
fn compare_trace(ticks: u64, trace: &[Site], other: &Reference) {
    assert_eq!(ticks, other.tick());
    assert_eq!(trace.len(), other.trace().len());
    for (i, (a, b)) in trace.iter().zip(other.trace()).enumerate() {
        assert_eq!(
            (a.function, a.site),
            (b.function.as_str(), b.site.as_str()),
            "tick {i}"
        );
        let e = match &b.effect {
            Effect::Branch(outcome) => Observed::Branch(*outcome),
            Effect::Store(p, v) => {
                Observed::Store(p.allocation as usize - 1, p.offset, v.len(), bits(v))
            }
            Effect::Load(p, v) => {
                Observed::Load(p.allocation as usize - 1, p.offset, v.len(), bits(v))
            }
            Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => Observed::Step,
            _ => panic!("unexpected external event"),
        };
        assert_eq!(a.observed, e, "tick {i}");
    }
}
#[test]
fn actual_trame_encoder_agrees_at_every_tick() {
    let bootstrap = Bootstrap::installed().unwrap();
    let split = include_bytes!("../../../examples/split.trame");
    for source in [
        split.as_slice(),
        b"!u1\r\nconst 0 65535\r\nret 0 1 2\r\n",
        b"!u1\nret 0 0 0\njmp 0",
        b"!u1\nshr 0 0 16",
        b"!u1\nmov 0 0",
        b"legacy",
        b"!u1\njmp 64",
        b"!u1\nconst 1 65536",
        b"!u1\nbad 0",
        b"!u1\n",
    ] {
        for cap in [IMAGE_CAPACITY, 11] {
            let model = bootstrap.execute(source, cap, 250_000).unwrap();
            let mut out = vec![0xa5; cap];
            let mut marks = vec![false; cap];
            let mut regions = [
                Region::input(source, 1).unwrap(),
                Region::uninitialized(&mut out, &mut marks, 8)
                    .unwrap()
                    .restrict(8..cap, 0..cap)
                    .unwrap(),
            ];
            let mut m = Native::<true>::new(&mut regions, 250_000).unwrap();
            let (src, dst) = (m.base(0).unwrap(), m.base(1).unwrap());
            let (status, pos) =
                encoder::v_compile(&mut m, src, source.len() as u64, dst, cap as u64).unwrap();
            let result = model.result(0).unwrap();
            assert_eq!(
                (status as u64, pos),
                (scalar(&result[0]), scalar(&result[1]))
            );
            match_trace(&m, &model);
            assert_eq!(m.bytes(1).unwrap(), model.allocation(2).unwrap().bytes());
        }
    }
}

#[test]
fn every_collection_operation_matches_the_source_machine() {
    let a = vec![1, 3, 7, 9, 13, 0, 0, 0];
    let b = vec![10, 30, 70, 90, 130, 0, 0, 0];
    let buffers = [a, b];
    let initial: Vec<Vec<u8>> = buffers
        .iter()
        .map(|w| {
            let mut bytes = vec![0xa5; 8];
            for &v in w {
                bytes.extend_from_slice(&u64::to_le_bytes(v));
            }
            bytes.extend_from_slice(&[0xa5; 8]);
            bytes
        })
        .collect();
    macro_rules! case{
        ($id:ident, $op:ident, [$($in:expr),*], |$ctx:ident,$p:ident,$q:ident| $body:expr) => {{
            let model=execute(stringify!($id),stringify!($op),vec![$($in),*],&buffers,true,true).unwrap();
            let mut vals=initial.clone();
            let mut regions:Vec<_>=vals.iter_mut().map(|b|Region::owned(b,8).unwrap().restrict(8..72,8..72).unwrap()).collect();
            let mut m=Native::<true>::new(&mut regions,200_000).unwrap();
            let $p=m.off(m.base(0).unwrap(),8).unwrap();
            let $q=m.off(m.base(1).unwrap(),8).unwrap();
            let $ctx=&mut m;
            let out:Vec<u64>=$body;
            assert_eq!(out,model.result(0).unwrap().iter().map(scalar).collect::<Vec<_>>());
            match_trace(&m,&model);
            for j in 0..2{assert_eq!(m.bytes(j).unwrap(),model.allocation(j as u64+1).unwrap().bytes());}
        }}
    }
    macro_rules! basic{
        ($id:ident,$op:ident $(,$arg:expr)*)=> {
            case!($id,$op,[pointer(1),uint(8),uint(5) $(,uint($arg))*],|m,p,_q|{
                let (s,n,v)=$id::$op(m,p,8,5 $(,$arg)*).unwrap();vec![s.into(),n,v]
            })
        }
    }
    // Test helper names use the guest names, with the backend's hygienic prefix.
    use trame_native_bootstrap::{
        bitset as bits_impl, deque as deque_impl, ordered_map as map_impl,
    };
    mod vector {
        pub use trame_native_bootstrap::vector::{
            v_find as find, v_get as get, v_insert as insert, v_lower_bound as lower_bound,
            v_pop as pop, v_push as push, v_remove as remove, v_set as set,
            v_set_contains as set_contains, v_set_insert as set_insert, v_set_remove as set_remove,
        };
    }
    mod heap {
        pub use trame_native_bootstrap::heap::{
            v_peek as peek, v_pop as pop, v_push as push, v_replace as replace,
        };
    }
    basic!(vector, get, 2);
    basic!(vector, set, 1, 77);
    basic!(vector, push, 56);
    basic!(vector, pop);
    basic!(vector, insert, 1, 4);
    basic!(vector, remove, 0);
    basic!(vector, find, 9);
    basic!(vector, lower_bound, 4);
    basic!(vector, set_insert, 4);
    basic!(vector, set_remove, 7);
    basic!(vector, set_contains, 10);
    basic!(heap, push, 0);
    basic!(heap, pop);
    basic!(heap, peek);
    basic!(heap, replace, 55);
    macro_rules! ring {
        ($op:ident,$call:ident $(,$arg:expr)*)=>{
            case!(deque,$op,[pointer(1),uint(8),uint(5),uint(6) $(,uint($arg))*],|m,p,_q|{
                let (s,h,n,x)=deque_impl::$call(m,p,8,5,6 $(,$arg)*).unwrap();vec![s.into(),h,n,x]
            })
        }
    }
    ring!(push_back, v_push_back, 3);
    ring!(push_front, v_push_front, 2);
    ring!(pop_back, v_pop_back);
    ring!(pop_front, v_pop_front);
    ring!(get, v_get, 2);
    macro_rules! map {
        ($op:ident,$call:ident $(,$arg:expr)*)=>{
            case!(ordered_map,$op,[pointer(1),pointer(2),uint(8),uint(5) $(,uint($arg))*],|m,p,q|{
                let (s,n,x)=map_impl::$call(m,p,q,8,5 $(,$arg)*).unwrap();vec![s.into(),n,x]
            })
        }
    }
    map!(get, v_get, 7);
    map!(put, v_put, 6, 9);
    map!(remove, v_remove, 3);
    macro_rules! bit {
        ($op:ident,[$($arg:expr),*],|$m:ident,$p:ident,$q:ident|$call:expr)=>{
            case!(bitset,$op,[pointer(1),$($arg),*],|$m,$p,$q|{
                let (s,x)=$call.unwrap();vec![s.into(),x]
            })
        }
    }
    bit!(test, [uint(8), uint(65)], |m, p, _q| bits_impl::v_test(
        m, p, 8, 65
    ));
    bit!(
        assign,
        [uint(8), uint(199), Data::Bool(true)],
        |m, p, _q| bits_impl::v_assign(m, p, 8, 199, true)
    );
    bit!(
        toggle,
        [uint(8), uint(511)],
        |m, p, _q| bits_impl::v_toggle(m, p, 8, 511)
    );
    bit!(count, [uint(8)], |m, p, _q| bits_impl::v_count(m, p, 8));
    bit!(clear, [uint(8)], |m, p, _q| bits_impl::v_clear(m, p, 8));
    bit!(union, [pointer(2), uint(8)], |m, p, q| bits_impl::v_union(
        m, p, q, 8
    ));
    bit!(intersection, [pointer(2), uint(8)], |m, p, q| {
        bits_impl::v_intersection(m, p, q, 8)
    });
    bit!(difference, [pointer(2), uint(8)], |m, p, q| {
        bits_impl::v_difference(m, p, q, 8)
    });
    bit!(symmetric_difference, [pointer(2), uint(8)], |m, p, q| {
        bits_impl::v_symmetric_difference(m, p, q, 8)
    });
}
#[test]
fn faults_do_not_turn_into_guest_success() {
    let mut a = [0u8; 32];
    let mut b = [false; 32];
    let mut regions = [
        Region::input(&[0; 32], 8).unwrap(),
        Region::uninitialized(&mut a, &mut b, 8).unwrap(),
    ];
    let mut machine = Native::<false>::new(&mut regions, 1_000).unwrap();
    let p = machine.base(0).unwrap();
    let q = machine.base(1).unwrap();
    assert_eq!(
        vector::v_get(&mut machine, q, 4, 1, 0),
        Err(Fault::Uninitialized)
    );
    assert_eq!(vector::v_push(&mut machine, p, 4, 0, 9), Err(Fault::Access));
    let unaligned = machine.off(p, 1).unwrap();
    assert_eq!(
        vector::v_get(&mut machine, unaligned, 3, 1, 0),
        Err(Fault::Alignment)
    );
    let end = machine.off(p, 32).unwrap();
    assert_eq!(
        vector::v_get(&mut machine, end, 1, 1, 0),
        Err(Fault::Access)
    );
    assert_eq!(machine.off(end, 1), Err(Fault::Position));
    assert_eq!(machine.off(p, -1), Err(Fault::Position));
    let mut other = Native::<false>::new(&mut regions, 1_000).unwrap();
    assert_eq!(vector::v_get(&mut other, p, 4, 1, 0), Err(Fault::Identity));
    let mut bounded = Native::<true>::new(&mut regions, 1).unwrap();
    let source = bounded.base(0).unwrap();
    assert_eq!(
        vector::v_get(&mut bounded, source, 4, 1, 0),
        Err(Fault::Limit)
    );
    assert_eq!(bounded.ticks(), 1);
}

#[test]
fn compact_frontend_matches_the_typed_machine_including_failure() {
    for s in [
        &b"!s1 (k [0 - ~ (k '\\n')])"[..],
        b"!s1 (k 1 '\\u{6b}' 2)",
        b"!s1 (profile ~)",
        b"!s1 (k [0)]",
        b"!s1 ('\\u{70}rofile' X)",
    ] {
        for words in [0, 256] {
            let model = trame_bootstrap::record_model(s, words, 250_000).unwrap();
            let out = model.result(0).unwrap();
            let mut work = vec![0xa5; words * 8];
            let checked = scan_record::<true>(s, &mut work, 250_000).unwrap();
            assert_eq!(
                (u64::from(checked.status), checked.value),
                (scalar(&out[0]), scalar(&out[1]))
            );
            compare_trace(checked.ticks, &checked.trace, &model);
            assert_eq!(work, &model.allocation(2).unwrap().bytes()[..words * 8]);
            let mut other = vec![0xa5; words * 8];
            let direct = scan_record::<false>(s, &mut other, checked.ticks).unwrap();
            assert_eq!(
                (direct.ticks, direct.status, direct.value),
                (checked.ticks, checked.status, checked.value)
            );
            assert!(direct.trace.is_empty());
            assert_eq!(work, other);
            for cut in [0, 1, checked.ticks / 2, checked.ticks - 1] {
                assert!(matches!(
                    scan_record::<false>(s, &mut other, cut),
                    Err(Fault::Limit)
                ));
            }
        }
    }
}

fn compare_syntax(s: &[u8]) {
    let expected = s.starts_with(b"!s1 ") && trame_wire::compact::parse(s).is_ok();
    let mut scratch = vec![0xc3; 8 * (129 + 2 * s.len()) + 1];
    let actual = scan_record::<false>(s, &mut scratch, 200_000_000).unwrap();
    assert_eq!(
        actual.status == 0,
        expected,
        "{:?} status {} at {}",
        String::from_utf8_lossy(&s[..s.len().min(96)]),
        actual.status,
        actual.value
    );
    assert!(!matches!(actual.status, 15 | 18));
    assert_eq!(scratch.last(), Some(&0xc3));
}
fn compare_headers(src: &[u8]) {
    use trame_systems_ir_provisional::{Module, ir::Decl};
    let module = Module::decode(src).unwrap();
    let mut scratch = vec![0xc3; 8 * (129 + 2 * src.len()) + 1];
    let actual = scan_headers::<false>(src, &mut scratch, 400_000_000).unwrap();
    assert_eq!(actual.status, 0, "{} at {}", module.name, actual.value);
    assert_eq!(actual.value as usize, module.decls.len());
    assert_eq!(scratch.last(), Some(&0xc3));
    let packed = |i: usize| u64::from_le_bytes(scratch[8 * i..8 * i + 8].try_into().unwrap());
    let word = |i| usize::try_from(packed(i)).unwrap();
    let text = |i: usize| {
        let w = packed(i);
        std::str::from_utf8(&src[w as u32 as usize..(w >> 32) as usize]).unwrap()
    };
    assert_eq!(text(0), module.name);
    assert_eq!(text(1), module.entry);
    assert_eq!(word(4), module.decls.len());
    let mut last = 0;
    for (i, d) in module.decls.iter().enumerate() {
        let k = word(3) + 4 * i;
        let (kind, id) = match d {
            Decl::Function(f) => (1, &f.name),
            Decl::Import(name, ..) => (2, name),
            Decl::Static(name, ..) => (3, name),
        };
        assert_eq!(word(k), kind);
        assert_eq!(text(k + 1), id);
        assert_eq!(i == word(2), id == &module.entry);
        let (a, b) = (word(k + 2), word(k + 3));
        assert!(last <= a && a < b);
        assert_eq!((src[a], src[b - 1]), (b'[', b']'));
        last = b;
    }
}

#[test]
fn header_reader_agrees_on_the_full_trace_and_discarded_scratch() {
    for s in [
        &b"!s1 (name m entry '\\u{66}' decls [[fn f [[task [u32 [rx []]]]] [] c [[b [] [] [r ret []]]]]])"[..],
        b"!s1 (name m entry f decls [[import f procedure C] [fn f [] [] c [[b [] [] [r ret []]]]]])",
        b"!s1 (name m entry f decls [[fn f [[cell bool]] [] c [[b [] [] [r ret []]]]]])",
        b"!s1 (name m entry f decls [[static f u8 '00']])",
        b"!s1 (name m name M)",
        b"!s1 (name m entry f decls [[fn f [] [] c []]])",
        b"!s1 (name m entry f decls [)",
    ]{
        for words in [0,256] {
            let model=trame_bootstrap::header_model(s,words,250_000).unwrap();
            let out=model.result(0).unwrap();
            let mut work=vec![0xa5;words*8];
            let checked=scan_headers::<true>(s,&mut work,250_000).unwrap();
            assert_eq!((u64::from(checked.status),checked.value),(scalar(&out[0]),scalar(&out[1])));
            compare_trace(checked.ticks,&checked.trace,&model);
            assert_eq!(work,&model.allocation(2).unwrap().bytes()[..words*8]);
            let mut untraced=vec![0xa5;words*8];
            let direct=scan_headers::<false>(s,&mut untraced,checked.ticks).unwrap();
            assert_eq!((direct.ticks,direct.status,direct.value),(checked.ticks,checked.status,checked.value));
            assert_eq!(untraced,work);
            assert!(direct.trace.is_empty());
            for cut in [0,1,checked.ticks/2,checked.ticks-1]{
                assert!(matches!(scan_headers::<false>(s,&mut untraced,cut), Err(Fault::Limit)));
            }
        }
    }
}

#[test]
fn compact_frontend_reads_its_own_sources_and_libraries() {
    for &(_, src) in trame_bootstrap::CORE_MODULES {
        assert!(trame_wire::compact::parse(src).is_ok());
        compare_syntax(src);
        compare_headers(src);
        compare_body_index(src);
    }
    for area in [
        "numbers",
        "collections",
        "hash",
        "trees",
        "graphs",
        "indexes",
        "paths",
        "avl",
        "robin_map",
        "bplus",
        "red_black",
        "indexed_heap",
        "patricia",
        "rollback_dsu",
        "adjacency",
        "rank_select",
        "interval_tree",
        "monotone_queue",
    ] {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../stdlib")
            .join(area);
        let mut count = 0;
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            if !entry.file_type().unwrap().is_file()
                || entry.path().extension().is_none_or(|e| e != "trame")
            {
                continue;
            }
            let src = std::fs::read(entry.path()).unwrap();
            assert!(trame_wire::compact::parse(&src).is_ok());
            compare_syntax(&src);
            compare_headers(&src);
            compare_body_index(&src);
            count += 1;
        }
        assert!(count > 0);
    }
    let too_large = vec![b' '; 4 * 1024 * 1024 + 1];
    let scan = scan_record::<false>(&too_large, &mut [], 100).unwrap();
    assert_eq!((scan.status, scan.value), (8, 0));
}
#[test]
fn compact_frontend_matches_independent_host_parser_on_adversarial_spelling() {
    for seed in [
        "!s1 (a 1 'b' [0 () + - ~] c 'hello')",
        "!s1 (x [(x 1) (x 2)] 'é' '\\u{0}\\n')",
        "!s1 (k 18446744073709551615 '\\u{6b}' 0)",
        "!s1 ('profile' X 'format' Y)",
    ] {
        let b = seed.as_bytes();
        for i in 0..=b.len() {
            compare_syntax(&b[..i]);
            if i == b.len() {
                continue;
            }
            let mut v = b.to_vec();
            for c in b"()[]!1'.a+~-0 \t\r\n\\\x00\x7f\x80\xff" {
                v[i] = *c;
                compare_syntax(&v);
            }
        }
    }
    for n in [126, 127, 128, 129] {
        compare_syntax(format!("!s1 (k {}0{})", "[".repeat(n), "]".repeat(n)).as_bytes());
        compare_syntax(format!("!s1 (k {}0{})", "(k ".repeat(n), ")".repeat(n)).as_bytes());
    }
}

fn compare_body_index(src: &[u8]) {
    use trame_systems_ir_provisional::{
        Module,
        ir::{Decl, Op},
    };
    let module = Module::decode(src).unwrap();
    let mut kinds = Vec::new();
    let mut pending = false;
    for decl in &module.decls {
        let Decl::Function(f) = decl else { continue };
        for b in &f.blocks {
            kinds.push(1);
            kinds.extend(std::iter::repeat_n(2, b.params.len()));
            for s in &b.steps {
                kinds.push(3);
                kinds.extend(std::iter::repeat_n(4, s.out.len()));
                pending |= match &s.op {
                    Op::Call(name) => module.function(name).is_err(),
                    Op::IoRead(..) | Op::IoWrite(..) => true,
                    _ => false,
                };
            }
            kinds.push(5);
        }
    }
    let mut scratch = vec![0xc3; 8 * (129 + 2 * src.len()) + 1];
    let actual =
        scan_module::<false>(ScanStage::Statics, src, &mut scratch, 1_000_000_000).unwrap();
    assert_eq!(scratch.last(), Some(&0xc3));
    assert_eq!(
        actual.status,
        if pending { 48 } else { 0 },
        "{} at {}",
        module.name,
        actual.value
    );
    let valid = if pending {
        assert_eq!(src[actual.value as usize], b'[');
        scratch.fill(0xc3);
        scan_module::<false>(ScanStage::Flow, src, &mut scratch, 1_000_000_000).unwrap()
    } else {
        actual
    };
    assert_eq!(
        (valid.status, valid.value),
        (0, kinds.len() as u64),
        "{}",
        module.name
    );
    let word = |i: usize| u64::from_le_bytes(scratch[8 * i..8 * i + 8].try_into().unwrap());
    assert_eq!(word(5) - word(6), valid.value);
    let mut last = 0;
    for (i, kind) in kinds.into_iter().enumerate() {
        let packed = word(word(6) as usize + i);
        let at = packed as u32 as usize;
        assert_eq!(packed >> 32, kind);
        assert!(last < at && at < src.len());
        assert_eq!(src[at], b'[');
        last = at;
    }
    assert_eq!(scratch.last(), Some(&0xc3));
}

fn frontend_case(stage: ScanStage, raw: &[u8], expected: u8) {
    use trame_bootstrap::{block_model, flow_model, moves_model, ops_model};
    let reader = match stage {
        ScanStage::Blocks => block_model,
        ScanStage::Flow => flow_model,
        ScanStage::Operations => ops_model,
        ScanStage::Moves => moves_model,
        ScanStage::Statics => trame_bootstrap::statics_model,
        _ => unreachable!(),
    };
    let query = scan_module::<false>(stage, raw, &mut [], 250_000).unwrap();
    assert_eq!(query.status, 15);
    let words = query.value as usize;
    for count in [words - 1, words] {
        let model = reader(raw, count, 250_000).unwrap();
        let out = model.result(0).unwrap();
        let mut work = vec![0xa5; 8 * count + 7];
        let full = scan_module::<true>(stage, raw, &mut work, 250_000).unwrap();
        assert_eq!(full.status, if count < words { 15 } else { expected });
        assert_eq!(
            (full.status as u64, full.value),
            (scalar(&out[0]), scalar(&out[1]))
        );
        compare_trace(full.ticks, &full.trace, &model);
        assert_eq!(&work[..8 * count], model.allocation(2).unwrap().bytes());
        assert_eq!(&work[8 * count..], &[0xa5; 7]);
        let mut scratch = vec![0xa5; work.len()];
        let fast = scan_module::<false>(stage, raw, &mut scratch, full.ticks).unwrap();
        assert_eq!(
            (fast.status, fast.value, fast.ticks),
            (full.status, full.value, full.ticks)
        );
        assert_eq!(work, scratch);
        assert!(fast.trace.is_empty());
        for cut in [0, 1, full.ticks / 2, full.ticks - 1, full.ticks] {
            let mut work = vec![0xa5; scratch.len()];
            let mut stream_work = work.clone();
            let plain = scan_module::<false>(stage, raw, &mut work, cut);
            let mut index = 0;
            let streamed = stream_module(stage, raw, &mut stream_work, cut, |batch| {
                assert!(!batch.is_empty() && batch.len() <= TRACE_WINDOW);
                let end = index + batch.len();
                assert_eq!(batch, &full.trace[index..end]);
                index = end;
                true
            });
            assert_eq!(work, stream_work);
            assert_eq!(index as u64, cut);
            if cut < full.ticks {
                assert!(matches!(plain, Err(Fault::Limit)));
                assert_eq!(streamed, Err(StreamError::Guest(Fault::Limit)));
            } else {
                let got = plain.unwrap();
                assert_eq!(
                    streamed.unwrap(),
                    ScanSummary {
                        status: got.status,
                        value: got.value,
                        ticks: got.ticks
                    }
                );
            }
        }
    }
}

#[test]
fn body_stages_preserve_all_observations_and_failed_prefixes() {
    use ScanStage::*;
    let input=b"!s1 (name M entry f decls [[fn f [[task []]] [] c [[b [[x [task []]]] [[s [] [join] [x]]] [r ret []]]]]])";
    for stage in [Blocks, Flow, Operations, Moves, Statics] {
        frontend_case(stage, input, 0)
    }
    frontend_case(
        Blocks,
        b"!s1 (name M entry f decls [[fn f [] [] c [[b [] [] [r ret []]] [b [] [] [t ret []]]]]])",
        26,
    );
    frontend_case(
        Flow,
        b"!s1 (name M entry f decls [[fn f [] [] c [[b [] [] [r ret [x]]]]]])",
        40,
    );
    frontend_case(
        Operations,
        b"!s1 (name M entry f decls [[fn f [] [] c [[b [] [[s [] [inv] []]] [r ret []]]]]])",
        45,
    );
    frontend_case(Moves,b"!s1 (name M entry f decls [[fn f [[rx []]] [] c [[b [[x [rx []]]] [[s [] [take] [x]] [v [] [take] [x]]] [r ret []]]]]])",49);
    frontend_case(Moves,b"!s1 (name M entry f decls [[import g procedure api] [fn f [] [] c [[b [] [[s [] [call g] []]] [r ret []]]]]])",48);
}

#[test]
fn larger_spawn_join_respects_the_interpreter_bound() {
    let source=b"!s1 (name M entry f decls [[fn helper [u64 bool] [bool u64 ptr] h [[a [[v u64] [yes bool]] [[m [[p ptr]] [stack '1'] [v]]] [z ret [yes v p]]]]] [fn f [ptr u64 u8 i64 bool] [] c [[b [[p ptr] [n u64] [k u8] [m i64] [q bool]] [[s [[x [task [bool u64 ptr]]]] [spawn helper] [n q]] [t [[a bool] [b u64] [d ptr]] [join] [x]]] [r ret []]]]]])";
    let words = 129 + 2 * source.len();
    let outcome = trame_bootstrap::ops_model(source, words, 250_000);
    assert!(matches!(outcome,Err(e) if e.0=="unresolved.step-budget"));
    let mut work = vec![0xa5; 8 * words];
    assert!(matches!(
        scan_module::<false>(ScanStage::Operations, source, &mut work, 250_000),
        Err(Fault::Limit)
    ));
    let full = scan_module::<true>(ScanStage::Moves, source, &mut work, 1_000_000).unwrap();
    assert_eq!(full.status, 0);
    assert!(full.ticks > 250_000);
    let mut direct = vec![0xa5; work.len()];
    let fast = scan_module::<false>(ScanStage::Moves, source, &mut direct, full.ticks).unwrap();
    assert_eq!(
        (fast.status, fast.value, fast.ticks),
        (0, full.value, full.ticks)
    );
    assert_eq!(work, direct);
    compare_body_index(source);
}

#[test]
fn static_layout_trace_and_padding_failures() {
    frontend_case(ScanStage::Statics,b"!s1 (name M entry f decls [[static g [record [[x u8] [y u16]]] '0100ff00'] [fn f [] [] c [[b [] [] [r ret []]]]]])",0);
    frontend_case(ScanStage::Statics,b"!s1 (name M entry f decls [[static g [array '2' bool] '0102'] [fn f [] [] c [[b [] [] [r ret []]]]]])",55);
}

#[test]
fn linker_matches_the_interpreter_even_on_partial_writes() {
    let src = b"!s1 (name M entry f decls [[fn f [] [] c [[b [] [] [r ret []]]]]])";
    let size = src.len() as u64;
    let input = size.to_le_bytes();
    for cap in [0, src.len() - 1, src.len()] {
        let model = trame_bootstrap::linker_model(src, &[size], 512, cap, 250_000).unwrap();
        let mut scratch = vec![0xa5; 4096 + 3];
        let mut marks = vec![0xff; 513];
        let mut output = vec![0xa5; cap];
        let mut init = vec![0xff; cap.div_ceil(8)];
        let full = link_modules::<true>(
            src,
            &input,
            LinkStorage {
                scratch: &mut scratch,
                scratch_marks: &mut marks,
                output: &mut output,
                output_marks: &mut init,
            },
            250_000,
        )
        .unwrap();
        compare_trace(full.ticks, &full.trace, &model);
        let values = model.result(0).unwrap();
        assert_eq!(
            (full.status as u64, full.part, full.value),
            (scalar(&values[0]), scalar(&values[1]), scalar(&values[2]))
        );
        assert_eq!(output, &model.allocation(4).unwrap().bytes()[..cap]);
        assert_eq!(&scratch[..4096], model.allocation(3).unwrap().bytes());
        assert_eq!(&scratch[4096..], &[0xa5; 3]);
        for limit in [0, 1, full.ticks / 2, full.ticks - 1, full.ticks] {
            let mut plain = vec![0xa5; cap];
            let mut other = vec![0xa5; scratch.len()];
            let fast = link_modules::<false>(
                src,
                &input,
                LinkStorage {
                    scratch: &mut other,
                    scratch_marks: &mut marks,
                    output: &mut plain,
                    output_marks: &mut init,
                },
                limit,
            );
            if limit < full.ticks {
                assert!(matches!(fast, Err(Fault::Limit)))
            } else {
                let got = fast.unwrap();
                assert_eq!(
                    (got.status, got.part, got.value, got.ticks),
                    (full.status, full.part, full.value, full.ticks)
                );
                assert_eq!(other, scratch);
                assert_eq!(output, plain);
            }
        }
    }
}
