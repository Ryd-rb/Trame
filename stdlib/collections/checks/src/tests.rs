use super::*;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};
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
fn words(m: &Machine, id: u64) -> Vec<u64> {
    let b = m.allocation(id).unwrap().bytes();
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
fn all_source_and_explicit_contracts_validate() {
    for module in ["vector", "deque", "heap", "ordered_map", "bitset"] {
        let m = Module::decode(source(module)).unwrap();
        m.validate(&contracts(module)).unwrap();
    }
}
#[test]
fn vector_stack_insert_remove_and_access_models() {
    for c in 0..=9usize {
        let mut b = vec![0xcafe; c];
        let mut model = vec![];
        let mut seed = 43;
        for step in 0..120 {
            let n = model.len();
            let x = rng(&mut seed);
            let i = (x as usize) % (n + 2);
            let (f, nums, expected) = match step % 6 {
                0 => {
                    if n < c {
                        model.push(x);
                        (
                            "push",
                            vec![c as u64, n as u64, x],
                            vec![0, n as u64 + 1, x],
                        )
                    } else {
                        ("push", vec![c as u64, n as u64, x], vec![2, n as u64, 0])
                    }
                }
                1 => {
                    if i <= n && n < c {
                        model.insert(i, x);
                        (
                            "insert",
                            vec![c as u64, n as u64, i as u64, x],
                            vec![0, n as u64 + 1, x],
                        )
                    } else {
                        (
                            "insert",
                            vec![c as u64, n as u64, i as u64, x],
                            vec![if i > n { 1 } else { 2 }, n as u64, 0],
                        )
                    }
                }
                2 => {
                    let v = if i < n { model.remove(i) } else { 0 };
                    (
                        "remove",
                        vec![c as u64, n as u64, i as u64],
                        vec![u64::from(i >= n), model.len() as u64, v],
                    )
                }
                3 => {
                    let v = model.pop();
                    (
                        "pop",
                        vec![c as u64, n as u64],
                        vec![u64::from(v.is_none()), model.len() as u64, v.unwrap_or(0)],
                    )
                }
                4 => {
                    let v = if i < n {
                        std::mem::replace(&mut model[i], x)
                    } else {
                        0
                    };
                    (
                        "set",
                        vec![c as u64, n as u64, i as u64, x],
                        vec![u64::from(i >= n), n as u64, v],
                    )
                }
                _ => (
                    "get",
                    vec![c as u64, n as u64, i as u64],
                    vec![
                        u64::from(i >= n),
                        n as u64,
                        model.get(i).copied().unwrap_or(0),
                    ],
                ),
            };
            let m = run("vector", f, &nums, &b);
            assert_eq!(out(&m), expected, "{f} c={c}");
            let next = words(&m, 1);
            assert_eq!(&next[..model.len()], model.as_slice());
            if expected[0] != 0 {
                assert_eq!(next, b);
            }
            b = next;
        }
    }
}
#[test]
fn ordered_set_lower_bound_and_find_models() {
    for c in 0..=8usize {
        let mut b = vec![0; c];
        let mut model = BTreeSet::new();
        let mut seed = 4;
        for step in 0..100 {
            let x = rng(&mut seed) % 13;
            let n = model.len();
            let f = if step % 3 == 0 {
                "set_remove"
            } else {
                "set_insert"
            };
            let (status, changed) = if f == "set_remove" {
                let yes = model.remove(&x);
                (u64::from(!yes), u64::from(yes))
            } else if model.contains(&x) {
                (0, 0)
            } else if n == c {
                (2, 0)
            } else {
                model.insert(x);
                (0, 1)
            };
            let m = run("vector", f, &[c as u64, n as u64, x], &b);
            assert_eq!(out(&m), [status, model.len() as u64, changed]);
            b = words(&m, 1);
            let sorted: Vec<_> = model.iter().copied().collect();
            assert_eq!(&b[..sorted.len()], sorted.as_slice());
            let m = run(
                "vector",
                "set_contains",
                &[c as u64, sorted.len() as u64, x],
                &b,
            );
            let yes = model.contains(&x);
            assert_eq!(
                out(&m),
                [u64::from(!yes), sorted.len() as u64, u64::from(yes)]
            );
            let pos = sorted.partition_point(|v| *v < x) as u64;
            assert_eq!(
                out(&run(
                    "vector",
                    "lower_bound",
                    &[c as u64, sorted.len() as u64, x],
                    &b
                )),
                [0, sorted.len() as u64, pos]
            );
            assert_eq!(
                out(&run(
                    "vector",
                    "find",
                    &[c as u64, sorted.len() as u64, x],
                    &b
                )),
                [
                    u64::from(!yes),
                    sorted.len() as u64,
                    if yes { pos } else { sorted.len() as u64 }
                ]
            );
        }
    }
}
#[test]
fn deque_wrap_and_both_ends_against_vecdeque() {
    for c in 0..=7usize {
        let mut b = vec![0; c];
        let mut model = VecDeque::new();
        let mut head = 0;
        let mut seed = 9;
        for step in 0..150 {
            let n = model.len();
            let x = rng(&mut seed);
            let f = match step % 5 {
                0 | 1 => "push_back",
                2 => "push_front",
                3 => "pop_front",
                _ => "pop_back",
            };
            let mut nums = vec![c as u64, n as u64, head];
            let (status, value) = if f.starts_with("push") {
                nums.push(x);
                if n == c {
                    (2, 0)
                } else {
                    if f == "push_back" {
                        model.push_back(x);
                    } else {
                        model.push_front(x);
                    }
                    (0, x)
                }
            } else {
                let v = if f == "pop_front" {
                    model.pop_front()
                } else {
                    model.pop_back()
                };
                (u64::from(v.is_none()), v.unwrap_or(0))
            };
            let m = run("deque", f, &nums, &b);
            let o = out(&m);
            assert_eq!([o[0], o[2], o[3]], [status, model.len() as u64, value]);
            head = o[1];
            b = words(&m, 1);
            let logical: Vec<_> = (0..model.len())
                .map(|i| b[(head as usize + i) % c])
                .collect();
            assert_eq!(logical, model.iter().copied().collect::<Vec<_>>());
            for i in [0, model.len()] {
                let o = out(&run(
                    "deque",
                    "get",
                    &[c as u64, model.len() as u64, head, i as u64],
                    &b,
                ));
                assert_eq!(
                    [o[0], o[2], o[3]],
                    [
                        u64::from(i >= model.len()),
                        model.len() as u64,
                        model.get(i).copied().unwrap_or(0)
                    ]
                );
            }
        }
    }
}
#[test]
fn min_heap_models_and_invariant() {
    for c in 0..=12usize {
        let mut b = vec![0; c];
        let mut model = BinaryHeap::<Reverse<u64>>::new();
        let mut seed = 12;
        for step in 0..180 {
            let n = model.len();
            let x = if step % 17 == 0 {
                u64::MAX
            } else {
                rng(&mut seed) % 97
            };
            let f = if step % 7 < 4 {
                "push"
            } else if step % 7 == 4 {
                "replace"
            } else {
                "pop"
            };
            let mut nums = vec![c as u64, n as u64];
            let (status, value) = match f {
                "push" => {
                    nums.push(x);
                    if n == c {
                        (2, 0)
                    } else {
                        model.push(Reverse(x));
                        (0, x)
                    }
                }
                "replace" => {
                    nums.push(x);
                    if let Some(Reverse(y)) = model.pop() {
                        model.push(Reverse(x));
                        (0, y)
                    } else {
                        (1, 0)
                    }
                }
                _ => {
                    let v = model.pop();
                    (u64::from(v.is_none()), v.map(|v| v.0).unwrap_or(0))
                }
            };
            let m = run("heap", f, &nums, &b);
            assert_eq!(out(&m), [status, model.len() as u64, value]);
            b = words(&m, 1);
            for i in 1..model.len() {
                assert!(b[(i - 1) / 2] <= b[i]);
            }
            assert_eq!(
                out(&run("heap", "peek", &[c as u64, model.len() as u64], &b)),
                [
                    u64::from(model.is_empty()),
                    model.len() as u64,
                    model.peek().map(|v| v.0).unwrap_or(0)
                ]
            );
        }
    }
}
#[test]
fn ordered_map_models_update_full_and_shift() {
    for c in 0..=8usize {
        let mut keys = vec![0; c];
        let mut vals = vec![0; c];
        let mut model = BTreeMap::new();
        let mut seed = 8;
        for step in 0..120 {
            let n = model.len();
            let key = rng(&mut seed) % 13;
            let val = rng(&mut seed);
            let f = if step % 3 == 0 { "remove" } else { "put" };
            let mut args = vec![
                pointer(1),
                pointer(2),
                uint(c as u64),
                uint(n as u64),
                uint(key),
            ];
            let (status, old) = if f == "put" {
                args.push(uint(val));
                if model.contains_key(&key) || n < c {
                    (0, model.insert(key, val).unwrap_or(0))
                } else {
                    (2, 0)
                }
            } else {
                let v = model.remove(&key);
                (u64::from(v.is_none()), v.unwrap_or(0))
            };
            let m = execute(
                "ordered_map",
                f,
                args,
                &[keys.clone(), vals.clone()],
                true,
                true,
            )
            .unwrap();
            assert_eq!(out(&m), [status, model.len() as u64, old]);
            keys = words(&m, 1);
            vals = words(&m, 2);
            assert_eq!(
                &keys[..model.len()],
                model.keys().copied().collect::<Vec<_>>()
            );
            assert_eq!(
                &vals[..model.len()],
                model.values().copied().collect::<Vec<_>>()
            );
            let args = vec![
                pointer(1),
                pointer(2),
                uint(c as u64),
                uint(model.len() as u64),
                uint(key),
            ];
            let m = execute(
                "ordered_map",
                "get",
                args,
                &[keys.clone(), vals.clone()],
                true,
                false,
            )
            .unwrap();
            let value = model.get(&key);
            assert_eq!(
                out(&m),
                [
                    u64::from(value.is_none()),
                    model.len() as u64,
                    value.copied().unwrap_or(0)
                ]
            );
        }
    }
}
#[test]
fn bitset_mutations_count_clear_and_boundaries() {
    for c in 0..=3usize {
        let mut b = vec![0; c];
        let mut model = BTreeSet::new();
        let mut seed = 19;
        for step in 0..160 {
            let bit = rng(&mut seed) % (c as u64 * 64 + 3);
            let old = model.contains(&bit);
            let valid = bit < c as u64 * 64;
            let f = if step % 3 == 0 { "assign" } else { "toggle" };
            let value = step % 2 == 0;
            let mut args = vec![pointer(1), uint(c as u64), uint(bit)];
            if f == "assign" {
                args.push(Data::Bool(value));
            }
            let m = execute("bitset", f, args, &[b.clone()], true, true).unwrap();
            assert_eq!(out(&m), [u64::from(!valid), u64::from(valid && old)]);
            b = words(&m, 1);
            if valid {
                if (f == "assign" && value) || (f == "toggle" && !old) {
                    model.insert(bit);
                } else {
                    model.remove(&bit);
                }
            }
            for (i, word) in b.iter().enumerate() {
                let expected = (0..64).fold(0, |v, j| {
                    v | if model.contains(&(i as u64 * 64 + j)) {
                        1 << j
                    } else {
                        0
                    }
                });
                assert_eq!(*word, expected);
            }
            assert_eq!(
                out(&run("bitset", "count", &[c as u64], &b)),
                [0, model.len() as u64]
            );
            assert_eq!(
                out(&run("bitset", "test", &[c as u64, bit], &b)),
                [u64::from(!valid), u64::from(model.contains(&bit))]
            );
        }
        let m = run("bitset", "clear", &[c as u64], &b);
        assert_eq!(out(&m), [0, 0]);
        assert_eq!(words(&m, 1), vec![0; c]);
    }
    let b = [u64::MAX, u64::MAX, 1];
    assert_eq!(out(&run("bitset", "count", &[3], &b)), [0, 129]);
}
#[test]
fn metadata_failure_is_effect_free_and_permissions_are_enforced() {
    for module in ["vector", "heap"] {
        for (c, n) in [(0, 1), (u64::MAX, 0), (2, 3)] {
            let m = execute(
                module,
                "push",
                vec![pointer(1), uint(c), uint(n), uint(5)],
                &[vec![9]],
                false,
                false,
            )
            .unwrap();
            assert_eq!(out(&m), [3, n, 0]);
            assert!(
                m.trace()
                    .iter()
                    .all(|e| !matches!(e.effect, Effect::Load(..) | Effect::Store(..)))
            );
        }
    }
    for module in ["vector", "heap"] {
        let e = execute(
            module,
            "push",
            vec![pointer(1), uint(1), uint(0), uint(5)],
            &[vec![9]],
            true,
            false,
        )
        .err()
        .unwrap();
        assert!(e.0 == "contract.effect", "{e}");
    }
    let m = execute(
        "deque",
        "push_back",
        vec![pointer(1), uint(2), uint(0), uint(2), uint(9)],
        &[vec![0; 2]],
        false,
        false,
    )
    .unwrap();
    assert_eq!(out(&m), [3, 2, 0, 0]);
    let m = execute(
        "bitset",
        "count",
        vec![pointer(1), uint(u64::MAX)],
        &[vec![0]],
        false,
        false,
    )
    .unwrap();
    assert_eq!(out(&m), [3, 0]);
    let m = execute(
        "bitset",
        "test",
        vec![pointer(1), uint(1), uint(u64::MAX)],
        &[vec![0]],
        false,
        false,
    )
    .unwrap();
    assert_eq!(out(&m), [1, 0]);
    let e = execute(
        "vector",
        "get",
        vec![pointer(1), uint(2), uint(2), uint(1)],
        &[vec![9]],
        true,
        false,
    )
    .err()
    .unwrap();
    assert!(e.0 == "contract.effect" || e.0.starts_with("memory."));
}

#[test]
fn bitset_algebra_models_alias_and_readonly_source() {
    for c in 0..=4usize {
        let a = vec![0x55aa_f00f_0ff0_aaaa; c];
        let b = vec![0x3c3c_3c3c_3c3c_3c3c; c];
        for f in [
            "union",
            "intersection",
            "difference",
            "symmetric_difference",
        ] {
            let expected: Vec<_> = a
                .iter()
                .zip(&b)
                .map(|(x, y)| match f {
                    "union" => x | y,
                    "intersection" => x & y,
                    "difference" => x & !y,
                    _ => x ^ y,
                })
                .collect();
            let args = vec![pointer(1), pointer(2), uint(c as u64)];
            let m = execute("bitset", f, args, &[a.clone(), b.clone()], true, true).unwrap();
            assert_eq!(
                out(&m),
                [
                    0,
                    expected.iter().zip(&a).filter(|(x, y)| x != y).count() as u64
                ]
            );
            assert_eq!(words(&m, 1), expected);
            assert_eq!(words(&m, 2), b);
            assert!(
                m.trace()
                    .iter()
                    .all(|e| !matches!(&e.effect,Effect::Store(p,_) if p.allocation==2))
            );
            let m = execute(
                "bitset",
                f,
                vec![pointer(1), pointer(1), uint(c as u64)],
                std::slice::from_ref(&a),
                true,
                true,
            )
            .unwrap();
            assert_eq!(
                words(&m, 1),
                if f == "union" || f == "intersection" {
                    a.clone()
                } else {
                    vec![0; c]
                }
            );
        }
    }
}
#[test]
fn vector_exhaustive_small_shift_positions_and_extreme_index() {
    for c in 0..=6usize {
        for n in 0..=c {
            let initial: Vec<_> = (0..c).map(|i| (i as u64 + 1) * 11).collect();
            for i in (0..=n + 1).map(|i| i as u64).chain([u64::MAX]) {
                for f in ["insert", "remove", "get", "set"] {
                    let mut expected = initial.clone();
                    let mut args = vec![c as u64, n as u64, i];
                    if f == "insert" || f == "set" {
                        args.push(u64::MAX);
                    }
                    let (status, len, value) = match f {
                        "insert" if i <= n as u64 && n < c => {
                            expected.copy_within(i as usize..n, i as usize + 1);
                            expected[i as usize] = u64::MAX;
                            (0, n + 1, u64::MAX)
                        }
                        "insert" => (if i > n as u64 { 1 } else { 2 }, n, 0),
                        "remove" if i < n as u64 => {
                            let old = expected[i as usize];
                            expected.copy_within(i as usize + 1..n, i as usize);
                            (0, n - 1, old)
                        }
                        "set" if i < n as u64 => {
                            let old = std::mem::replace(&mut expected[i as usize], u64::MAX);
                            (0, n, old)
                        }
                        "get" if i < n as u64 => (0, n, expected[i as usize]),
                        _ => (1, n, 0),
                    };
                    let m = run("vector", f, &args, &initial);
                    assert_eq!(
                        out(&m),
                        [status, len as u64, value],
                        "{f} c={c} n={n} i={i}"
                    );
                    assert_eq!(words(&m, 1), expected, "{f} c={c} n={n} i={i}");
                }
            }
        }
    }
}
#[test]
fn initialization_alignment_and_exact_effect_ranges() {
    let mut module = Module::decode(source("vector")).unwrap();
    let contract = contracts("vector");
    let allocation = || BTreeMap::from([(1, Allocation::owned(vec![0; 32], false, 8, 0).unwrap())]);
    let narrow = Effects {
        reads: vec![],
        writes: vec![Range {
            allocation: 1,
            start: 8,
            end: 16,
        }],
    };
    module.entry = "push".into();
    let mut machine = Machine::new(
        module.clone(),
        &contract,
        vec![pointer(1), uint(2), uint(1), uint(42)],
        allocation(),
        narrow,
    )
    .unwrap();
    // Use offset zero so n=1 writes exactly byte range 8..16, without reading prefix.
    let mut zero_args = vec![
        Data::Ptr(Pointer {
            allocation: 1,
            offset: 0,
        }),
        uint(2),
        uint(1),
        uint(42),
    ];
    let mut exact = Machine::new(
        module.clone(),
        &contract,
        zero_args.clone(),
        allocation(),
        Effects {
            reads: vec![],
            writes: vec![Range {
                allocation: 1,
                start: 8,
                end: 16,
            }],
        },
    )
    .unwrap();
    exact.run_isolated(100).unwrap();
    assert_eq!(out(&exact), [0, 2, 42]);
    assert!(
        matches!(&exact.trace().iter().find(|e|matches!(e.effect,Effect::Store(..))).unwrap().effect,Effect::Store(p,bytes) if p.offset==8 && bytes==&42u64.to_le_bytes())
    );
    assert_eq!(machine.run_isolated(100).unwrap_err().0, "contract.effect");
    module.entry = "get".into();
    zero_args = vec![
        Data::Ptr(Pointer {
            allocation: 1,
            offset: 0,
        }),
        uint(2),
        uint(1),
        uint(0),
    ];
    let mut m = Machine::new(
        module.clone(),
        &contract,
        zero_args,
        allocation(),
        Effects {
            reads: vec![Range {
                allocation: 1,
                start: 0,
                end: 16,
            }],
            writes: vec![],
        },
    )
    .unwrap();
    assert_eq!(m.run_isolated(100).unwrap_err().0, "memory.uninitialized");
    let mut m = Machine::new(
        module,
        &contract,
        vec![
            Data::Ptr(Pointer {
                allocation: 1,
                offset: 1,
            }),
            uint(2),
            uint(1),
            uint(0),
        ],
        allocation(),
        Effects {
            reads: vec![Range {
                allocation: 1,
                start: 0,
                end: 32,
            }],
            writes: vec![],
        },
    )
    .unwrap();
    assert_eq!(m.run_isolated(100).unwrap_err().0, "memory.alignment");
}
