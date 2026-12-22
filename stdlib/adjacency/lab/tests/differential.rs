#![forbid(unsafe_code)]
#[path = "../../checks/tests/model/mod.rs"]
mod model;
use model::{Model, words};
use trame_native_bootstrap::{Fault, Machine, Observed, Region, Site, adjacency as g};
use trame_systems_ir_provisional::{
    Module,
    machine::{self, Allocation, Data, Effect, Effects, Pointer, Range},
};

const NAME: &str = "adjacency";
type Storage = [Vec<u8>; 3];
const LIMIT: u64 = 200_000;
type Answer = Result<Vec<u64>, Fault>;
fn fresh(n: usize, c: usize) -> Storage {
    [2 + n + 2 * c, n + 2, n + 2].map(|size| vec![0xa5; 8 * (size + 2)])
}
fn payload(b: &[u8]) -> Vec<u64> {
    assert_eq!(&b[..8], &[0xa5; 8]);
    assert_eq!(&b[b.len() - 8..], &[0xa5; 8]);
    words(&b[8..b.len() - 8])
}
fn interpreter(
    input: &Storage,
    name: &str,
    a: &[u64],
    deny: bool,
    offset: u64,
) -> machine::Machine {
    let mut m = Module::decode(subject::source(NAME)).unwrap();
    m.entry = name.into();
    let ptr = |allocation| Data::Ptr(Pointer { allocation, offset });
    let mut args = vec![ptr(1)];
    for (i, &x) in a.iter().enumerate() {
        if name == "bfs" && i == 3 {
            args.extend([ptr(2), ptr(3)]);
        }
        args.push(Data::integer("u64", x).unwrap());
    }
    let mut effects = Effects {
        reads: vec![],
        writes: vec![],
    };
    let memory = input
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let id = i as u64 + 1;
            let r = Range {
                allocation: id,
                start: 8,
                end: b.len() as u64 - 8,
            };
            if (i == 0 && name != "init") || (i > 0 && name == "bfs") {
                effects.reads.push(r.clone());
            }
            if !deny
                && ((i == 0 && matches!(name, "init" | "add" | "remove"))
                    || (i > 0 && name == "bfs"))
            {
                effects.writes.push(r);
            }
            (id, Allocation::owned(b.clone(), true, 8, 0).unwrap())
        })
        .collect();
    machine::Machine::new(m, &subject::contracts(NAME), args, memory, effects).unwrap()
}
fn native<const TRACE: bool>(
    data: &mut Storage,
    name: &str,
    a: &[u64],
    fuel: u64,
    deny: bool,
    offset: u64,
) -> (Answer, u64, Vec<Site>, Option<Site>) {
    let mut ranges: Vec<_> = data
        .iter_mut()
        .enumerate()
        .map(|(i, b)| {
            let grant = 8..b.len() - 8;
            let read = if i == 0 && name != "init" || i > 0 && name == "bfs" {
                grant.clone()
            } else {
                0..0
            };
            let writable =
                (i == 0 && matches!(name, "init" | "add" | "remove")) || (i > 0 && name == "bfs");
            if deny || !writable {
                Region::input(b, 8).unwrap().restrict(read, 0..0).unwrap()
            } else {
                Region::owned(b, 8).unwrap().restrict(read, grant).unwrap()
            }
        })
        .collect();
    let mut m = Machine::<TRACE>::new(&mut ranges, fuel).unwrap();
    let [p, d, q] = [0, 1, 2].map(|i| m.off(m.base(i).unwrap(), offset.into()).unwrap());
    let (n, c) = (a[0], a[1]);
    let pair = |(s, x): (u16, u64)| vec![u64::from(s), x];
    let res = match name {
        "init" => g::v_init(&mut m, p, n, c).map(|(s,)| vec![s.into()]),
        "add" => g::v_add(&mut m, p, n, c, a[2], a[3]).map(pair),
        "remove" => g::v_remove(&mut m, p, n, c, a[2], a[3]).map(pair),
        "degree" => g::v_degree(&mut m, p, n, c, a[2]).map(pair),
        "has" => g::v_has(&mut m, p, n, c, a[2], a[3]).map(pair),
        "bfs" => g::v_bfs(&mut m, p, n, c, a[2], d, q, a[3]).map(pair),
        _ => panic!(),
    };
    (res, m.ticks(), m.trace().to_vec(), m.failed_site())
}

fn compare(
    data: &mut Storage,
    op: &str,
    args: &[u64],
    fuel: u64,
    deny: bool,
    offset: u64,
) -> Answer {
    let mut oracle = interpreter(data, op, args, deny, offset);
    let status = oracle.run_isolated(fuel);
    let mut plain = data.clone();
    let (raw, ticks, empty, untraced_failed) =
        native::<false>(&mut plain, op, args, fuel, deny, offset);
    let (result, count, trace, failed) = native::<true>(data, op, args, fuel, deny, offset);
    assert_eq!(raw, result);
    assert_eq!(ticks, count);
    assert_eq!(count, trace.len() as u64);
    assert!(empty.is_empty());
    assert_eq!(untraced_failed, None);
    assert_eq!(&plain, data);
    for (i, b) in data.iter().enumerate() {
        assert_eq!(b, oracle.allocation(i as u64 + 1).unwrap().bytes());
        payload(b);
    }
    match status {
        Ok(()) => {
            let answer: Vec<_> = oracle
                .result(0)
                .unwrap()
                .iter()
                .map(|v| match v {
                    Data::Int(_, x) => u64::try_from(x).unwrap(),
                    _ => panic!(),
                })
                .collect();
            assert_eq!(result, Ok(answer));
            assert_eq!(failed, None);
        }
        Err(e) => {
            let expected = match e.0.as_str() {
                "unresolved.step-budget" => Fault::Limit,
                "contract.effect" => Fault::Access,
                "memory.alignment" => Fault::Alignment,
                other => panic!("unexpected {other}"),
            };
            assert_eq!(result, Err(expected));
            if expected != Fault::Limit {
                let last = failed.unwrap();
                assert_eq!(last.observed, Observed::Step);
                assert_eq!((last.function, last.site), ("write", "store"));
            } else {
                assert_eq!(failed, None);
            }
        }
    }
    assert_eq!(count, oracle.tick());
    assert_eq!(trace.len(), oracle.trace().len());
    for (a, b) in trace.iter().zip(oracle.trace()) {
        assert_eq!((a.function, a.site), (b.function.as_str(), b.site.as_str()));
        let word = |x: &[u8]| u128::from(u64::from_le_bytes(x.try_into().unwrap()));
        assert_eq!(
            a.observed,
            match &b.effect {
                Effect::Load(p, x) =>
                    Observed::Load(p.allocation as usize - 1, p.offset, x.len(), word(x)),
                Effect::Store(p, x) =>
                    Observed::Store(p.allocation as usize - 1, p.offset, x.len(), word(x)),
                Effect::Branch(choice) => Observed::Branch(*choice),
                Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) =>
                    Observed::Step,
                _ => panic!(),
            }
        );
    }
    result
}

#[test]
fn exact_sites_memory_ticks_and_failures() {
    let mut data = fresh(4, 4);
    for (op, args, answer) in [
        ("init", vec![4, 4], vec![0]),
        ("add", vec![4, 4, 0, 1], vec![0, 1]),
        ("add", vec![4, 4, 0, 2], vec![0, 1]),
        ("add", vec![4, 4, 1, 1], vec![0, 1]),
        ("add", vec![4, 4, 2, 0], vec![0, 1]),
        ("add", vec![4, 4, 0, 1], vec![0, 0]),
        ("add", vec![4, 4, 1, 2], vec![2, 0]),
        ("add", vec![4, 4, 0, 4], vec![1, 0]),
        ("has", vec![4, 4, 0, 1], vec![0, 1]),
        ("has", vec![4, 4, 0, 3], vec![0, 0]),
        ("degree", vec![4, 4, 0], vec![0, 2]),
        ("bfs", vec![4, 4, 0, 4], vec![0, 3]),
        ("bfs", vec![4, 4, 3, 6], vec![0, 1]),
        ("bfs", vec![4, 4, 4, 3], vec![2, 0]),
        ("bfs", vec![4, 4, 4, 4], vec![1, 0]),
        ("bfs", vec![4, 4, 0, u64::MAX], vec![3, 0]),
        ("remove", vec![4, 4, 0, 1], vec![0, 1]),
        ("remove", vec![4, 4, 0, 1], vec![1, 0]),
        ("add", vec![4, 4, 2, 3], vec![0, 1]),
        ("bfs", vec![4, 4, 0, 6], vec![0, 3]),
        ("init", vec![u64::MAX, 0], vec![3]),
        ("degree", vec![4, u64::MAX, 1], vec![3, 0]),
    ] {
        let old = data.clone();
        assert_eq!(
            compare(&mut data, op, &args, LIMIT, false, 8),
            Ok(answer.clone())
        );
        if answer[0] != 0 {
            assert_eq!(data, old)
        }
    }
    let mut corrupt = data.clone();
    corrupt[0][24..32].copy_from_slice(&5_u64.to_le_bytes());
    assert_eq!(
        compare(&mut corrupt, "bfs", &[4, 4, 0, 4], LIMIT, false, 8),
        Ok(vec![3, 0])
    );
    let mut init = fresh(4, 4);
    let (_, cost, _, _) = native::<true>(&mut init, "init", &[4, 4], LIMIT, false, 8);
    for fuel in [0, 1, 20, cost - 1, cost] {
        let result = compare(&mut fresh(4, 4), "init", &[4, 4], fuel, false, 8);
        if fuel < cost {
            assert_eq!(result, Err(Fault::Limit))
        } else {
            assert_eq!(result, Ok(vec![0]))
        }
    }
    assert_eq!(
        compare(&mut data.clone(), "bfs", &[4, 4, 0, 4], LIMIT, true, 8),
        Err(Fault::Access)
    );
    assert_eq!(
        compare(&mut data, "init", &[4, 4], LIMIT, false, 9),
        Err(Fault::Alignment)
    );
    let mut zero = fresh(0, 0);
    assert_eq!(
        compare(&mut zero, "init", &[0, 0], LIMIT, false, 8),
        Ok(vec![0])
    );
    assert_eq!(
        compare(&mut zero, "bfs", &[0, 0, 0, 0], LIMIT, false, 8),
        Ok(vec![1, 0])
    );
}

#[test]
fn tracked_free_destinations_and_scratch() {
    let mut buf = vec![0xa5; 12 * 8];
    let mut marks = vec![false; buf.len()];
    let (mut d, mut q) = ([0x55; 40], [0x66; 40]);
    let (mut dm, mut qm) = ([false; 40], [false; 40]);
    {
        let mut r = [
            Region::uninitialized(&mut buf, &mut marks, 8).unwrap(),
            Region::uninitialized(&mut d, &mut dm, 8).unwrap(),
            Region::uninitialized(&mut q, &mut qm, 8).unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut r, LIMIT).unwrap();
        let p = m.base(0).unwrap();
        assert_eq!(g::v_has(&mut m, p, 4, 3, 0, 0), Err(Fault::Uninitialized));
        assert_eq!(m.ticks(), 17);
        assert!(m.trace().is_empty());
        assert_eq!(m.failed_site(), None);
        drop(m);
        let mut m = Machine::<true>::new(&mut r, LIMIT).unwrap();
        let p = m.base(0).unwrap();
        assert_eq!(g::v_has(&mut m, p, 4, 3, 0, 0), Err(Fault::Uninitialized));
        let prefix = [
            ("has", "search"),
            ("lookup", "metadata"),
            ("header", "layout"),
            ("shape", "vertices"),
            ("shape", "capacity"),
            ("shape", "edges"),
            ("shape", "payload"),
            ("shape", "bound"),
            ("shape", "fits"),
            ("shape", "done"),
            ("header", "extent"),
            ("header", "head"),
            ("read", "locate"),
            ("slot", "scale"),
            ("slot", "widen"),
            ("slot", "position"),
            ("slot", "done"),
        ]
        .map(|(function, site)| Site {
            function,
            site,
            observed: if (function, site) == ("header", "extent") {
                Observed::Branch(true)
            } else {
                Observed::Step
            },
        });
        assert_eq!(m.ticks(), 17);
        assert_eq!(m.trace(), prefix);
        assert_eq!(
            m.failed_site(),
            Some(Site {
                function: "read",
                site: "load",
                observed: Observed::Step
            })
        );
    }
    {
        let mut r = [
            Region::uninitialized(&mut buf, &mut marks, 8).unwrap(),
            Region::uninitialized(&mut d, &mut dm, 8).unwrap(),
            Region::uninitialized(&mut q, &mut qm, 8).unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut r, LIMIT).unwrap();
        let [p, d, q] = [0, 1, 2].map(|i| m.base(i).unwrap());
        g::v_init(&mut m, p, 4, 3).unwrap();
        assert_eq!(g::v_add(&mut m, p, 4, 3, 0, 2), Ok((0, 1)));
        assert_eq!(g::v_bfs(&mut m, p, 4, 3, 0, d, q, 5), Ok((0, 2)));
    }
    for (i, &flag) in marks.iter().enumerate() {
        assert_eq!(flag, !matches!(i / 8, 8 | 10));
    }
    assert_eq!(dm, std::array::from_fn(|i| i < 32));
    assert_eq!(qm, std::array::from_fn(|i| i < 16));
    assert_eq!(&d[32..], &[0x55; 8]);
    assert_eq!(&q[16..], &[0x66; 24]);
}

fn history(n: usize, c: usize, ops: impl IntoIterator<Item = (bool, usize, usize)>, stride: usize) {
    let mut model = Model::new(n, c);
    let mut graph = vec![0xa5; (2 + n + 2 * c) * 8];
    let (mut d, mut q) = (vec![0x21; (n + 2) * 8], vec![0x41; (n + 2) * 8]);
    let mut r = [
        Region::owned(&mut graph, 8).unwrap(),
        Region::owned(&mut d, 8).unwrap(),
        Region::owned(&mut q, 8).unwrap(),
    ];
    let mut m = Machine::<false>::new(&mut r, 200_000_000).unwrap();
    let [p, d, q] = [0, 1, 2].map(|i| m.base(i).unwrap());
    let (nn, cc) = (n as u64, c as u64);
    assert_eq!(g::v_init(&mut m, p, nn, cc), Ok((0,)));
    model.partition(&words(m.bytes(0).unwrap()));
    let visit = |vm: &mut Machine<'_, '_, false>, root: usize, model: &Model| {
        let old = (words(vm.bytes(1).unwrap()), words(vm.bytes(2).unwrap()));
        let graph = vm.bytes(0).unwrap().to_vec();
        let result = g::v_bfs(vm, p, nn, cc, root as u64, d, q, nn + 2).unwrap();
        assert_eq!(vm.bytes(0).unwrap(), graph);
        model.traversal(
            root,
            result,
            &words(vm.bytes(1).unwrap()),
            &words(vm.bytes(2).unwrap()),
            (&old.0, &old.1),
        );
    };
    for (i, (add, u, v)) in ops.into_iter().enumerate() {
        let before = m.bytes(0).unwrap().to_vec();
        let (a, b) = (u as u64, v as u64);
        let got = if add {
            g::v_add(&mut m, p, nn, cc, a, b)
        } else {
            g::v_remove(&mut m, p, nn, cc, a, b)
        }
        .unwrap();
        assert_eq!(got, model.update(add, u, v), "step {i}");
        if got.1 == 0 {
            assert_eq!(m.bytes(0).unwrap(), before)
        }
        model.partition(&words(m.bytes(0).unwrap()));
        if i.is_multiple_of(stride) {
            visit(&mut m, i % n, &model)
        }
    }
    for u in 0..n {
        visit(&mut m, u, &model);
    }
}

#[test]
fn all_three_vertex_graphs_and_starts() {
    for mask in 0..512 {
        let ops = (0..9)
            .filter(|k| mask & (1 << k) != 0)
            .map(|k| (true, k / 3, k % 3));
        history(3, 9, ops, 9);
    }
}

#[test]
fn long_deterministic_reuse() {
    let mut x = 0x9e3779b97f4a7c15u64;
    let ops = (0..4096).map(|_| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (
            x & 1 == 0,
            ((x >> 8) % 32) as usize,
            ((x >> 32) % 32) as usize,
        )
    });
    history(32, 97, ops, 31);
    history(1, 1, (0..1024).map(|i| (i % 2 == 0, 0, 0)), 47);
    history(3, 0, [(true, 0, 1), (false, 0, 1)], 1);
}
