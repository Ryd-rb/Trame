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
    assert_eq!(m.ticks(), other.tick());
    assert_eq!(m.trace().len(), other.trace().len());
    for (i, (a, b)) in m.trace().iter().zip(other.trace()).enumerate() {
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
