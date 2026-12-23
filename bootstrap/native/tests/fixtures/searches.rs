use super::{Fault, Machine, Module, Region, interval_tree, lower, red_black};
use trame_native_bootstrap::{avl, treap};

// Width, field of the left link, continuing cost and exact-hit cost.
const SHAPES: [(usize, usize, u64, u64); 4] = [
    (5, 1, 30, 16),
    (6, 2, 38, 20),
    (7, 2, 38, 20),
    (8, 3, 56, 37),
];

fn seek<const TRACE: bool>(
    width: usize,
    data: &[u8],
    root: u64,
    key: u64,
    tag: u64,
    limit: u64,
) -> (Result<Vec<u64>, Fault>, u64) {
    let mut regions = [Region::input(data, 8).unwrap()];
    let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let p = m.base(0).unwrap();
    let answer = if width == 8 {
        interval_tree::v_seek(&mut m, p, root, key, tag)
            .map(|(x, parent, dir)| vec![x, parent, dir])
    } else {
        match width {
            5 => red_black::v_seek(&mut m, p, root, key),
            6 => treap::v_seek(&mut m, p, root, key),
            7 => avl::v_seek(&mut m, p, root, key),
            _ => unreachable!(),
        }
        .map(|(x, parent, dir, best)| vec![x, parent, dir, best])
    };
    (answer, m.ticks())
}

#[test]
fn selected_links_preserve_projections_partial_rows_and_fault_order() {
    for (width, left, step, hit) in SHAPES {
        let mut words = vec![0u64; 7 * width];
        for (i, key) in [5, 3, 7, 1, 4, 6, 9].into_iter().enumerate() {
            let row = &mut words[i * width..][..width];
            row[0] = key;
            if width == 8 {
                row[2] = 11
            }
            if i < 3 {
                row[left] = 2 * i as u64 + 2;
                row[left + 1] = 2 * i as u64 + 3;
            }
        }
        let data = words
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>();
        let bytes = width * 8;
        for (n, root, key, tag) in [
            (data.len(), 0, 1, 11),
            (data.len(), 1, 5, 11),
            (data.len(), 1, 6, 11),
            (data.len(), 1, 2, 11),
            (data.len(), 1, 10, 11),
            (data.len(), 1, 5, 10),
            (data.len(), 1, 5, 12),
            (7, 1, 5, 11),
            (8, 1, 5, 11),
            (bytes - 1, 1, 1, 11),
            (bytes * 6 + 8, 1, 9, 11),
            (bytes * 6 + 23, 1, 9, 11),
            (bytes * 6 + 24, 1, 9, 11),
            (bytes * 6, 1, 9, 11),
            (bytes, 1, 1, 11),
            (bytes * 2 - 1, 1, 3, 11),
            (data.len(), u64::MAX, 1, 11),
            (data.len(), u64::MAX / width as u64 + 1, 1, 11),
        ] {
            let expected = |limit| seek::<true>(width, &data[..n], root, key, tag, limit);
            let end = expected(1024);
            if n == data.len() && root == 1 && tag == 11 {
                let ticks = match key {
                    5 => 1 + hit,
                    6 => 1 + step * 2 + hit,
                    _ => 1 + 3 * step + 3,
                };
                assert!(end.0.is_ok());
                assert_eq!(end.1, ticks, "width {width}, key {key}");
            }
            for limit in (0..=end.1 + 1).chain([u64::MAX]) {
                assert_eq!(
                    seek::<false>(width, &data[..n], root, key, tag, limit),
                    expected(limit),
                    "width {width}, len {n}, root {root}, key {key}, tag {tag}, fuel {limit}"
                );
            }
        }
        let mut cycle = data[..bytes].to_vec();
        cycle[left * 8..][..8].copy_from_slice(&1u64.to_le_bytes());
        for limit in 0..=step * 5 + 1 {
            assert_eq!(
                seek::<false>(width, &cycle, 1, 1, 11, limit),
                seek::<true>(width, &cycle, 1, 1, 11, limit)
            );
        }
    }
}

#[test]
fn checked_word_searches_cover_scalar_keys_and_two_field_keys() {
    for (name, source, contract, probe) in [
        (
            "avl",
            trame_avl_checks::source("avl"),
            trame_avl_checks::contracts("avl"),
            "fuel.walk_rows::<7,38,20,",
        ),
        (
            "treap",
            trame_trees_checks::source("treap"),
            trame_trees_checks::contracts("treap"),
            "fuel.walk_rows::<6,38,20,",
        ),
        (
            "interval_tree",
            trame_interval_tree_checks::source("interval_tree"),
            trame_interval_tree_checks::contracts("interval_tree"),
            "fuel.walk_rows::<8,56,37,",
        ),
    ] {
        let emit = |text: &[u8]| {
            let mut code = String::new();
            lower::module(&mut code, name, &Module::decode(text).unwrap(), &contract);
            code
        };
        assert!(emit(source).contains(probe), "{name}");
        let changed = std::str::from_utf8(source)
            .unwrap()
            .replace("[add] [base f]", "[addw] [base f]");
        assert_ne!(changed.as_bytes(), source);
        assert!(!emit(changed.as_bytes()).contains(probe), "{name}");
    }
}

#[test]
fn require_stable_walk_decisions_and_complete_fields() {
    let src = std::str::from_utf8(trame_red_black_checks::source("red_black")).unwrap();
    let emit = |text: &str| {
        let module = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &module,
            &trame_red_black_checks::contracts("red_black"),
        );
        code
    };
    let probe = "fuel.walk_rows::<5,30,16,";
    assert!(emit(src).contains(probe));
    for (from, to) in [
        ("[mul] [index [u64 '40']]", "[mulw] [index [u64 '40']]"),
        ("[add] [base part]", "[add] [base column]"),
        ("[eq] [x [u64 '0']]", "[eq] [x [u64 '1']]"),
        ("[eq] [value key]", "[eq] [value parent]"),
        ("[lt] [key value]", "[lt] [key best]"),
        ("[left [u64 '1'] [u64 '2']]", "[left [u64 '1'] [u64 '5']]"),
        (
            "[visit [p child key x dir choice]]",
            "[visit [p child value x dir choice]]",
        ),
        (
            "[descend_child [[child u64]] [call get] [p x dir]]",
            "[descend_child [[child u64]] [call get] [p key dir]]",
        ),
        (
            "[descend [p x key value best]]",
            "[descend [p key x value best]]",
        ),
    ] {
        assert!(src.contains(from), "{from}");
        assert!(!emit(&src.replace(from, to)).contains(probe), "{from}");
    }
    let altered = src
        .replace("[lt] [key value]", "[le] [key value]")
        .replace("ret [x parent dir x]", "ret [x dir parent dir]");
    let code = emit(&altered);
    let body = code
        .split_once(probe)
        .unwrap()
        .1
        .split_once("loan::separate")
        .unwrap()
        .0;
    assert!(body.contains("v_key <= v_value"));
    assert!(body.contains("v_x,v_dir,v_parent,v_dir,"));
}
