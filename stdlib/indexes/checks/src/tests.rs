use super::*;
#[test]
fn source_validates() {
    for module in ["radix_prefix", "sparse_min"] {
        Module::decode(source(module))
            .unwrap()
            .validate(&contracts(module))
            .unwrap();
    }
}
fn out(m: &Machine) -> Vec<u64> {
    m.result(0)
        .unwrap()
        .iter()
        .map(|x| match x {
            Data::Int(_, n) => n.to_string().parse().unwrap(),
            _ => panic!("integer result"),
        })
        .collect()
}
fn words(m: &Machine, id: u64) -> Vec<u64> {
    let b = m.allocation(id).unwrap().bytes();
    b[8..b.len() - 8]
        .as_chunks::<8>()
        .0
        .iter()
        .map(|x| u64::from_le_bytes(*x))
        .collect()
}
fn radix(f: &str, nums: &[u64], buf: &[u64]) -> Machine {
    let mut args = vec![pointer(1)];
    args.extend(nums.iter().copied().map(uint));
    execute(
        "radix_prefix",
        f,
        args,
        &[buf.to_vec()],
        true,
        matches!(f, "init" | "put"),
    )
    .unwrap()
}
fn sparse(f: &str, nums: &[u64], src: &[u64], table: &[u64]) -> Machine {
    let mut args = vec![pointer(1), pointer(2)];
    args.extend(nums.iter().copied().map(uint));
    execute(
        "sparse_min",
        f,
        args,
        &[src.to_vec(), table.to_vec()],
        true,
        f == "build",
    )
    .unwrap()
}
fn rng(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}
fn canonical(a: u64, bits: u64) -> u64 {
    if bits == 0 {
        0
    } else {
        a & (u64::from(u32::MAX) << (32 - bits))
    }
}
#[test]
fn radix_overlaps_default_route_update_and_full_width() {
    let c = 100;
    let mut buf = vec![0xcafe; c * 4];
    let init = radix("init", &[c as u64], &buf);
    assert_eq!(out(&init), [0, 1]);
    buf = words(&init, 1);
    let mut n = 1;
    for (a, b, x) in [
        (0, 0, 9),
        (0x80000000, 1, 7),
        (0xabcdef00, 24, 3),
        (0xabcdef89, 32, u64::MAX),
        (0xffffffff, 32, 0),
    ] {
        let m = radix("put", &[c as u64, n, a, b, x], &buf);
        assert_eq!(out(&m)[0], 0);
        n = out(&m)[1];
        buf = words(&m, 1);
    }
    for (a, x, b) in [
        (0, 9, 0),
        (0x80000001, 7, 1),
        (0xabcdef15, 3, 24),
        (0xabcdef89, u64::MAX, 32),
        (0xffffffff, 0, 32),
    ] {
        let m = radix("longest", &[c as u64, n, a], &buf);
        assert_eq!(out(&m), [0, x, b]);
        assert_eq!(words(&m, 1), buf);
    }
    let m = radix("get", &[c as u64, n, 0xabcdef55, 24], &buf);
    assert_eq!(out(&m), [0, 3, 24]);
    let m = radix("get", &[c as u64, n, 0xabcdef55, 25], &buf);
    assert_eq!(out(&m), [1, 0, 0]);
    let m = radix("put", &[n, n, 0xabcdef7f, 24, 55], &buf);
    assert_eq!(out(&m), [0, n, 3]);
    buf = words(&m, 1);
    let m = radix("get", &[n, n, 0xabcdef00, 24], &buf);
    assert_eq!(out(&m), [0, 55, 24]);
}
#[test]
fn radix_differential_prefix_map() {
    let c = 700;
    let m = radix("init", &[c], &vec![0; c as usize * 4]);
    let mut buf = words(&m, 1);
    let mut n = 1;
    let mut model = BTreeMap::new();
    let mut seed = 17;
    for i in 0..80 {
        let a = rng(&mut seed) & u64::from(u32::MAX);
        let b = i % 33;
        let x = if i % 7 == 0 { u64::MAX } else { rng(&mut seed) };
        let m = radix("put", &[c, n, a, b, x], &buf);
        let actual = out(&m);
        if actual[0] == 0 {
            let old = model.insert((canonical(a, b), b), x).unwrap_or(0);
            assert_eq!(actual[2], old);
            n = actual[1];
            buf = words(&m, 1);
        } else {
            assert_eq!(actual, [2, n, 0]);
            assert_eq!(words(&m, 1), buf);
        }
        for probe in [a, rng(&mut seed) & u64::from(u32::MAX)] {
            let expected = model
                .iter()
                .filter(|((prefix, bits), _)| canonical(probe, *bits) == *prefix)
                .max_by_key(|((_, bits), _)| *bits);
            let expected = expected.map_or(vec![1, 0, 0], |((_, bits), v)| vec![0, *v, *bits]);
            assert_eq!(out(&radix("longest", &[c, n, probe], &buf)), expected);
        }
        let exact = model.get(&(canonical(a, b), b));
        assert_eq!(
            out(&radix("get", &[c, n, a, b], &buf)),
            exact.map_or(vec![1, 0, 0], |v| vec![0, *v, b])
        );
    }
}
#[test]
fn radix_failure_atomic_capacity_and_bad_metadata() {
    let c = 5;
    let init = radix("init", &[c], &[0xa5; 20]);
    let buf = words(&init, 1);
    let m = radix("put", &[c, 1, 0, 5, 7], &buf);
    assert_eq!(out(&m), [2, 1, 0]);
    assert_eq!(words(&m, 1), buf);
    let m = radix("put", &[c, 1, 0, 4, 7], &buf);
    assert_eq!(out(&m), [0, 5, 0]);
    let buf = words(&m, 1);
    let m = radix("put", &[c, 5, 0, 4, 8], &buf);
    assert_eq!(out(&m), [0, 5, 7]);
    for nums in [
        [c, 6, 0, 1, 7],
        [c, 0, 0, 1, 7],
        [u64::MAX, 1, 0, 1, 7],
        [c, 1, 1 << 32, 1, 7],
        [c, 1, 0, 33, 7],
    ] {
        let m = radix("put", &nums, &buf);
        assert_eq!(out(&m), [3, nums[1], 0]);
        assert_eq!(words(&m, 1), buf);
    }
    for (cap, status) in [(0, 2), (u64::MAX, 3)] {
        let m = radix("init", &[cap], &buf);
        assert_eq!(out(&m), [status, 0]);
        assert_eq!(words(&m, 1), buf);
    }
    let mut corrupt = buf.clone();
    corrupt[0] = 1;
    let m = radix("put", &[c, 5, 0, 1, 2], &corrupt);
    assert_eq!(out(&m), [3, 5, 0]);
    assert_eq!(words(&m, 1), corrupt);
    corrupt[0] = 6;
    assert_eq!(out(&radix("longest", &[c, 5, 0], &corrupt)), [3, 0, 0]);
    let mut bad_flag = buf.clone();
    bad_flag[2] = 2;
    let m = radix("put", &[c, 5, 0, 0, 8], &bad_flag);
    assert_eq!(out(&m), [3, 5, 0]);
    assert_eq!(words(&m, 1), bad_flag);
}
#[test]
fn sparse_all_ranges_and_leftmost_ties() {
    let mut seed = 91;
    for n in [0usize, 1, 2, 3, 7, 8, 17, 32] {
        let src = (0..n)
            .map(|i| {
                if i % 7 == 0 {
                    u64::MAX
                } else {
                    rng(&mut seed) % 13
                }
            })
            .collect::<Vec<_>>();
        let levels = if n == 0 {
            0
        } else {
            usize::BITS as usize - n.leading_zeros() as usize
        };
        let c = n * levels;
        let m = sparse("build", &[c as u64, n as u64], &src, &vec![0xfeed; c + 3]);
        assert_eq!(out(&m), [0, c as u64]);
        assert_eq!(words(&m, 1), src);
        let table = words(&m, 2);
        assert_eq!(&table[c..], &[0xfeed; 3]);
        for k in 0..levels {
            for i in 0..n {
                if i + (1 << k) <= n {
                    let best = (i..i + (1 << k)).min_by_key(|j| (src[*j], *j)).unwrap();
                    assert_eq!(table[k * n + i], best as u64);
                } else {
                    assert_eq!(table[k * n + i], 0xfeed);
                }
            }
        }
        for l in 0..=n + 1 {
            for r in l..=n + 1 {
                let m = sparse(
                    "query",
                    &[c as u64, n as u64, l as u64, r as u64],
                    &src,
                    &table,
                );
                let expected = if l < r && r <= n {
                    let i = (l..r).min_by_key(|i| (src[*i], *i)).unwrap();
                    vec![0, src[i], i as u64]
                } else {
                    vec![1, 0, 0]
                };
                assert_eq!(out(&m), expected, "n={n} [{l},{r})");
                assert_eq!(words(&m, 1), src);
                assert_eq!(words(&m, 2), table);
            }
        }
    }
    let src = [u64::MAX, u64::MAX, 0, 0, 1];
    let c = 15;
    let m = sparse("build", &[c, 5], &src, &[99; 15]);
    let table = words(&m, 2);
    assert_eq!(
        out(&sparse("query", &[c, 5, 0, 2], &src, &table)),
        [0, u64::MAX, 0]
    );
    assert_eq!(
        out(&sparse("query", &[c, 5, 0, 5], &src, &table)),
        [0, 0, 2]
    );
}
#[test]
fn sparse_failures_preserve_bytes_and_validate_before_access() {
    let src = [4, 3, 2];
    let table = [99; 9];
    for (c, n, status) in [(5, 3, 2), (u64::MAX, 3, 3), (9, u64::MAX, 3)] {
        let m = sparse("build", &[c, n], &src, &table);
        assert_eq!(out(&m), [status, 0]);
        assert_eq!(words(&m, 1), src);
        assert_eq!(words(&m, 2), table);
    }
    let m = sparse("build", &[6, 3], &src, &table);
    let mut table = words(&m, 2);
    for (l, r) in [(3, 2), (0, 4), (u64::MAX, u64::MAX), (0, 0)] {
        assert_eq!(
            out(&sparse("query", &[6, 3, l, r], &src, &table)),
            [1, 0, 0]
        );
    }
    table[0] = 3;
    assert_eq!(
        out(&sparse("query", &[6, 3, 0, 1], &src, &table)),
        [3, 0, 0]
    );
    // Deny every read and write grant. Scalar refusal must still execute.
    let args = vec![pointer(1), pointer(2), uint(5), uint(3)];
    assert_eq!(
        out(&execute(
            "sparse_min",
            "build",
            args,
            &[src.to_vec(), table],
            false,
            false
        )
        .unwrap()),
        [2, 0]
    );
    let args = vec![pointer(1), uint(4), uint(5), uint(0), uint(1), uint(8)];
    assert_eq!(
        out(&execute("radix_prefix", "put", args, &[vec![0; 16]], false, false).unwrap()),
        [3, 5, 0]
    );
}

#[test]
fn empty_and_scalar_refusals_need_no_memory_grants() {
    for (module, f, args, expected) in [
        (
            "radix_prefix",
            "init",
            vec![pointer(1), uint(0)],
            vec![2, 0],
        ),
        (
            "radix_prefix",
            "get",
            vec![pointer(1), uint(1), uint(0), uint(0), uint(0)],
            vec![3, 0, 0],
        ),
        (
            "radix_prefix",
            "longest",
            vec![pointer(1), uint(1), uint(1), uint(u64::MAX)],
            vec![3, 0, 0],
        ),
        (
            "sparse_min",
            "build",
            vec![pointer(1), pointer(2), uint(0), uint(0)],
            vec![0, 0],
        ),
        (
            "sparse_min",
            "query",
            vec![pointer(1), pointer(2), uint(0), uint(0), uint(0), uint(0)],
            vec![1, 0, 0],
        ),
        (
            "sparse_min",
            "query",
            vec![pointer(1), pointer(2), uint(0), uint(1), uint(0), uint(1)],
            vec![2, 0, 0],
        ),
    ] {
        let buffers = [vec![], vec![]];
        let m = execute(module, f, args, &buffers, false, false).unwrap();
        assert_eq!(out(&m), expected);
    }
}
#[test]
fn uninitialized_unused_storage_and_explicit_effects() {
    let mut module = Module::decode(source("radix_prefix")).unwrap();
    let allocation = Allocation::owned(vec![0xa5; 33 * 32 + 16], false, 8, 0).unwrap();
    let range = Range {
        allocation: 1,
        start: 8,
        end: 33 * 32 + 8,
    };
    let mut m = Machine::new(
        module.clone(),
        &contracts("radix_prefix"),
        vec![pointer(1), uint(33)],
        BTreeMap::from([(1, allocation)]),
        Effects {
            reads: vec![],
            writes: vec![range.clone()],
        },
    )
    .unwrap();
    m.run_isolated(2_000_000).unwrap();
    assert_eq!(out(&m), [0, 1]);
    module.entry = "put".into();
    let mut m = Machine::new(
        module.clone(),
        &contracts("radix_prefix"),
        vec![
            pointer(1),
            uint(33),
            uint(1),
            uint(0xffffffff),
            uint(32),
            uint(u64::MAX),
        ],
        BTreeMap::from([(1, m.allocation(1).unwrap().clone())]),
        Effects {
            reads: vec![range.clone()],
            writes: vec![range.clone()],
        },
    )
    .unwrap();
    m.run_isolated(2_000_000).unwrap();
    assert_eq!(out(&m), [0, 33, 0]);
    module.entry = "longest".into();
    let mut m = Machine::new(
        module,
        &contracts("radix_prefix"),
        vec![pointer(1), uint(33), uint(33), uint(0xffffffff)],
        BTreeMap::from([(1, m.allocation(1).unwrap().clone())]),
        Effects {
            reads: vec![range],
            writes: vec![],
        },
    )
    .unwrap();
    m.run_isolated(2_000_000).unwrap();
    assert_eq!(out(&m), [0, u64::MAX, 32]);

    let src = [9u64, 3, 3, 7, 0];
    let mut bytes = vec![0xa5; 8];
    for x in src {
        bytes.extend_from_slice(&x.to_le_bytes());
    }
    bytes.extend_from_slice(&[0xa5; 8]);
    let allocations = BTreeMap::from([
        (1, Allocation::owned(bytes, true, 8, 0).unwrap()),
        (
            2,
            Allocation::owned(vec![0xa5; 15 * 8 + 16], false, 8, 0).unwrap(),
        ),
    ]);
    let src_range = Range {
        allocation: 1,
        start: 8,
        end: 48,
    };
    let table_range = Range {
        allocation: 2,
        start: 8,
        end: 128,
    };
    let mut m = Machine::new(
        Module::decode(source("sparse_min")).unwrap(),
        &contracts("sparse_min"),
        vec![pointer(1), pointer(2), uint(15), uint(5)],
        allocations,
        Effects {
            reads: vec![src_range.clone(), table_range.clone()],
            writes: vec![table_range.clone()],
        },
    )
    .unwrap();
    m.run_isolated(2_000_000).unwrap();
    assert_eq!(out(&m), [0, 15]);
    let mut module = Module::decode(source("sparse_min")).unwrap();
    module.entry = "query".into();
    let mut m = Machine::new(
        module,
        &contracts("sparse_min"),
        vec![pointer(1), pointer(2), uint(15), uint(5), uint(0), uint(5)],
        BTreeMap::from([
            (1, m.allocation(1).unwrap().clone()),
            (2, m.allocation(2).unwrap().clone()),
        ]),
        Effects {
            reads: vec![src_range, table_range],
            writes: vec![],
        },
    )
    .unwrap();
    m.run_isolated(2_000_000).unwrap();
    assert_eq!(out(&m), [0, 0, 4]);
}
