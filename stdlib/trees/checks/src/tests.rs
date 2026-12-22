use super::*;
use trame_systems_ir_provisional::machine::Effect;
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
fn words(m: &Machine) -> Vec<u64> {
    let b = m.allocation(1).unwrap().bytes();
    b[8..b.len() - 8]
        .as_chunks::<8>()
        .0
        .iter()
        .map(|w| u64::from_le_bytes(*w))
        .collect()
}
fn run(module: &str, f: &str, nums: &[u64], buf: &[u64]) -> Machine {
    let mut args = vec![pointer(1)];
    args.extend(nums.iter().copied().map(uint));
    execute(module, f, args, &[buf.to_vec()], true, true).unwrap()
}
fn rng(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}
#[test]
fn exact_sources_validate() {
    for name in ["fenwick", "segment_tree", "treap"] {
        Module::decode(source(name))
            .unwrap()
            .validate(&contracts(name))
            .unwrap();
    }
}
#[test]
fn modular_range_models() {
    for n in [0, 1, 2, 3, 7, 8, 17, 32] {
        let mut model = vec![0u64; n];
        let mut f = words(&run("fenwick", "clear", &[n as u64], &vec![99; n]));
        let mut t = words(&run("segment_tree", "clear", &[n as u64], &vec![99; 2 * n]));
        let mut seed = 43;
        for step in 0..64 {
            if n > 0 {
                let i = (rng(&mut seed) % n as u64) as usize;
                let x = if step % 4 == 0 {
                    u64::MAX
                } else {
                    rng(&mut seed)
                };
                let old = model[i];
                model[i] = model[i].wrapping_add(x);
                let m = run("fenwick", "add", &[n as u64, i as u64, x], &f);
                assert_eq!(out(&m), [0, 0]);
                f = words(&m);
                let m = run("segment_tree", "set", &[n as u64, i as u64, model[i]], &t);
                assert_eq!(out(&m), [0, old]);
                t = words(&m);
            }
            for _ in 0..3 {
                let a = (rng(&mut seed) % (n + 1) as u64) as usize;
                let b = (rng(&mut seed) % (n + 1) as u64) as usize;
                let (l, r) = (a.min(b), a.max(b));
                let sum = model[l..r].iter().fold(0u64, |a, b| a.wrapping_add(*b));
                for (module, buf) in [("fenwick", &f), ("segment_tree", &t)] {
                    let m = run(module, "range", &[n as u64, l as u64, r as u64], buf);
                    assert_eq!(out(&m), [0, sum], "{module} n={n} [{l},{r})");
                    assert_eq!(words(&m), *buf);
                }
                let prefix = model[..r].iter().fold(0u64, |a, b| a.wrapping_add(*b));
                assert_eq!(
                    out(&run("fenwick", "prefix", &[n as u64, r as u64], &f)),
                    [0, prefix]
                );
            }
            for i in 0..n {
                let start = i & (i + 1);
                assert_eq!(
                    f[i],
                    model[start..=i]
                        .iter()
                        .fold(0u64, |a, b| a.wrapping_add(*b))
                );
            }
            if n > 0 {
                assert_eq!(&t[n..], &model);
                for i in 1..n {
                    assert_eq!(t[i], t[2 * i].wrapping_add(t[2 * i + 1]));
                }
            }
        }
    }
}
fn invariant(b: &[u64], n: u64, root: u64, model: &BTreeMap<u64, u64>) {
    assert_eq!(n as usize, model.len());
    if n == 0 {
        assert_eq!(root, 0);
        return;
    }
    let mut seen = vec![false; n as usize];
    let mut stack = vec![(root, 0, None, None)];
    while let Some((id, parent, lo, hi)) = stack.pop() {
        assert!(id > 0 && id <= n);
        let i = (id - 1) as usize;
        assert!(!seen[i]);
        seen[i] = true;
        let row = &b[6 * i..6 * i + 6];
        let k = row[0];
        assert!(lo.is_none_or(|v| v < k));
        assert!(hi.is_none_or(|v| k < v));
        assert_eq!(model.get(&k), Some(&row[1]));
        assert_eq!(row[4], parent);
        for (child, low, high) in [(row[2], lo, Some(k)), (row[3], Some(k), hi)] {
            if child > 0 {
                assert!(child <= n);
                assert!(row[5] <= b[6 * (child - 1) as usize + 5]);
                stack.push((child, id, low, high));
            }
        }
    }
    assert!(seen.into_iter().all(|v| v));
}
#[test]
fn treap_skewed_rotations_ties_full_updates_and_compacting_removal() {
    for mode in 0..4 {
        let c = 24;
        let mut b = vec![0xcafe; 6 * c];
        let (mut n, mut root) = (0, 0);
        let mut model = BTreeMap::new();
        let mut seed = 94;
        for step in 0..160 {
            let key = if step < c {
                if mode == 1 {
                    (c - step) as u64
                } else {
                    step as u64
                }
            } else {
                rng(&mut seed) % 32
            };
            let value = if step % 5 == 0 {
                u64::MAX
            } else {
                rng(&mut seed)
            };
            let priority = match mode {
                0 => step as u64,
                1 => (160 - step) as u64,
                2 => 0,
                _ => rng(&mut seed),
            };
            let remove = step >= c && step % 3 == 0;
            let old = model.get(&key).copied();
            let expected = if remove {
                if old.is_some() { 0 } else { 1 }
            } else if old.is_some() || n < c as u64 {
                0
            } else {
                2
            };
            let m = if remove {
                run("treap", "remove", &[c as u64, n, root, key], &b)
            } else {
                run(
                    "treap",
                    "put",
                    &[c as u64, n, root, key, value, priority],
                    &b,
                )
            };
            let result = out(&m);
            assert_eq!(result[0], expected, "mode={mode} step={step}");
            assert_eq!(result[3], if expected == 0 { old.unwrap_or(0) } else { 0 });
            if expected == 0 {
                if remove {
                    model.remove(&key);
                } else {
                    model.insert(key, value);
                }
            } else {
                assert_eq!(words(&m), b);
            }
            n = result[1];
            root = result[2];
            b = words(&m);
            invariant(&b, n, root, &model);
            for q in [0, key, 16, 31, u64::MAX] {
                let exact = model
                    .get_key_value(&q)
                    .map(|(k, v)| vec![0, *k, *v])
                    .unwrap_or(vec![1, 0, 0]);
                let lower = model
                    .range(q..)
                    .next()
                    .map(|(k, v)| vec![0, *k, *v])
                    .unwrap_or(vec![1, 0, 0]);
                for (f, want) in [("get", exact), ("lower_bound", lower)] {
                    let m = run("treap", f, &[c as u64, n, root, q], &b);
                    assert_eq!(out(&m), want);
                    assert_eq!(words(&m), b);
                }
            }
        }
        for key in model.keys().copied().collect::<Vec<_>>() {
            let m = run("treap", "remove", &[c as u64, n, root, key], &b);
            let result = out(&m);
            assert_eq!(result[0], 0);
            n = result[1];
            root = result[2];
            b = words(&m);
            model.remove(&key);
            invariant(&b, n, root, &model);
        }
        assert_eq!((n, root), (0, 0));
    }
}
#[test]
fn bounds_and_scalar_metadata_refuse_without_access() {
    for module in ["fenwick", "segment_tree"] {
        for (f, args, status) in [
            ("clear", vec![u64::MAX], 3),
            ("range", vec![0, 0, 1], 1),
            ("range", vec![1, 1, 0], 1),
        ] {
            let m = run(module, f, &args, &[0xface; 2]);
            assert_eq!(out(&m)[0], status);
            assert_eq!(words(&m), [0xface; 2]);
            assert!(
                !m.trace()
                    .iter()
                    .any(|e| matches!(e.effect, Effect::Load(..) | Effect::Store(..)))
            );
        }
        let f = if module == "fenwick" { "add" } else { "set" };
        for n in [0, 1] {
            let m = run(module, f, &[n, n, u64::MAX], &[0xface; 2]);
            assert_eq!(out(&m), [1, 0]);
            assert_eq!(words(&m), [0xface; 2]);
        }
    }
    for (c, n, r) in [(0, 1, 0), (1, 0, 1), (1, 1, 0), (1, 1, 2), (u64::MAX, 0, 0)] {
        for f in ["get", "lower_bound", "remove", "put"] {
            let mut args = vec![c, n, r, 0];
            if f == "put" {
                args.extend([0, 0]);
            }
            let m = run("treap", f, &args, &[0xface; 6]);
            assert_eq!(out(&m)[0], 3);
            assert_eq!(words(&m), [0xface; 6]);
            assert!(
                !m.trace()
                    .iter()
                    .any(|e| matches!(e.effect, Effect::Load(..) | Effect::Store(..)))
            );
        }
    }
    for f in ["get", "lower_bound", "remove", "put"] {
        let mut args = vec![0, 0, 0, 0];
        if f == "put" {
            args.extend([0, 0]);
        }
        let m = run("treap", f, &args, &[]);
        assert_eq!(out(&m)[0], if f == "put" { 2 } else { 1 });
    }
}
#[test]
fn explicit_memory_obligations_are_enforced() {
    let args = vec![pointer(1), uint(1), uint(0), uint(7)];
    assert!(execute("fenwick", "add", args.clone(), &[vec![0]], false, true).is_err());
    assert!(execute("fenwick", "add", args.clone(), &[vec![0]], true, false).is_err());
    assert!(execute("fenwick", "add", args, &[vec![]], true, true).is_err());
    let args = vec![
        Data::Ptr(Pointer {
            allocation: 1,
            offset: 9,
        }),
        uint(1),
        uint(0),
        uint(7),
    ];
    assert!(execute("fenwick", "add", args, &[vec![0; 2]], true, true).is_err());
}
#[test]
fn extreme_keys_and_full_capacity_update_are_distinct_from_absence() {
    let mut b = vec![0xbabe; 6];
    let m = run("treap", "put", &[1, 0, 0, u64::MAX, 0, u64::MAX], &b);
    assert_eq!(out(&m), [0, 1, 1, 0]);
    b = words(&m);
    let m = run("treap", "put", &[1, 1, 1, u64::MAX, u64::MAX, 0], &b);
    assert_eq!(out(&m), [0, 1, 1, 0]);
    b = words(&m);
    assert_eq!(b[5], u64::MAX);
    let m = run("treap", "put", &[1, 1, 1, 0, 99, 0], &b);
    assert_eq!(out(&m), [2, 1, 1, 0]);
    assert_eq!(words(&m), b);
    assert_eq!(
        out(&run("treap", "get", &[1, 1, 1, u64::MAX], &b)),
        [0, u64::MAX, u64::MAX]
    );
    assert_eq!(
        out(&run("treap", "lower_bound", &[1, 1, 1, 0], &b)),
        [0, u64::MAX, u64::MAX]
    );
    let m = run("treap", "remove", &[1, 1, 1, u64::MAX], &b);
    assert_eq!(out(&m), [0, 0, 0, u64::MAX]);
    b = words(&m);
    assert_eq!(
        out(&run("treap", "put", &[1, 0, 0, 0, 0, 0], &b)),
        [0, 1, 1, 0]
    );
}
#[test]
fn minimal_effect_grants_suffice() {
    for module in ["fenwick", "segment_tree"] {
        let n = 3;
        let size = if module == "fenwick" { n } else { 2 * n };
        let m = execute(
            module,
            "clear",
            vec![pointer(1), uint(n as u64)],
            &[vec![91; size]],
            false,
            true,
        )
        .unwrap();
        let b = words(&m);
        if module == "segment_tree" {
            assert_eq!(b[0], 91);
        }
        let m = execute(
            module,
            "range",
            vec![pointer(1), uint(n as u64), uint(0), uint(n as u64)],
            &[b],
            true,
            false,
        )
        .unwrap();
        assert_eq!(out(&m), [0, 0]);
        assert!(
            !m.trace()
                .iter()
                .any(|e| matches!(e.effect, Effect::Store(..)))
        );
    }
}
