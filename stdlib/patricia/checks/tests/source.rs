#![forbid(unsafe_code)]
use std::collections::BTreeMap;
use trame_patricia_checks::{Call, contracts, results, source};
use trame_systems_ir_provisional::{Module, machine::Effect};

const MAX: u64 = u64::MAX;
const LIMIT: u64 = MAX / 56;

fn execute(bytes: &mut [u8], entry: &str, args: &[u64], writable: bool) -> Vec<u64> {
    let before = bytes.to_vec();
    let grant = 8..bytes.len() as u64 - 8;
    let call = Call {
        entry,
        args,
        offset: 8,
        initialized: true,
        read: grant.clone(),
        write: if writable { grant } else { 0..0 },
    };
    let m = call.run(before.clone()).unwrap();
    let out = results(&m);
    bytes.copy_from_slice(m.allocation(1).unwrap().bytes());
    if !writable || out[0] != 0 {
        assert_eq!(bytes, before);
        assert!(
            m.trace()
                .iter()
                .all(|e| !matches!(e.effect, Effect::Store(..)))
        );
    }
    assert_eq!(bytes[..8], [0xa5; 8]);
    assert_eq!(bytes[bytes.len() - 8..], [0xa5; 8]);
    out
}

#[test]
fn registered_bytes_and_metadata_before_access() {
    let src = source("patricia");
    assert_eq!(src, include_bytes!("../../patricia.trame"));
    let module = Module::decode(src).unwrap();
    assert_eq!(module.entry, "put");
    module.validate(&contracts("patricia")).unwrap();
    for (c, n, r) in [
        (0, 1, 1),
        (1, 1, 0),
        (1, 0, 1),
        (3, 1, 2),
        (LIMIT + 1, 0, 0),
        (MAX, MAX, MAX),
    ] {
        for (f, args, want) in [
            ("put", vec![c, n, r, 0, MAX], vec![3, n, r, 0, 0]),
            ("remove", vec![c, n, r, 0], vec![3, n, r, 0]),
            ("get", vec![c, n, r, 0], vec![3, 0]),
            ("first", vec![c, n, r], vec![3, 0, 0]),
            ("last", vec![c, n, r], vec![3, 0, 0]),
        ] {
            let call = Call {
                entry: f,
                args: &args,
                offset: 8,
                initialized: false,
                read: 0..0,
                write: 0..0,
            };
            let m = call.run(vec![0xa5; 8]).unwrap();
            assert_eq!(results(&m), want);
            assert!(
                m.trace()
                    .iter()
                    .all(|e| !matches!(e.effect, Effect::Load(..) | Effect::Store(..)))
            );
        }
    }
    let mut guard = [0xa5; 16];
    assert_eq!(
        execute(&mut guard, "first", &[LIMIT, 0, 0], false),
        [1, 0, 0]
    );
    assert_eq!(
        execute(&mut guard, "put", &[0, 0, 0, 1, 1], false),
        [2, 0, 0, 0, 0]
    );
}

#[test]
fn leaf_without_reads_and_inactive_fields() {
    let call = Call {
        entry: "put",
        args: &[3, 0, 0, MAX, 0],
        offset: 8,
        initialized: false,
        read: 0..0,
        write: 8..56,
    };
    let m = call.run(vec![0xa5; 184]).unwrap();
    assert_eq!(results(&m), [0, 1, 1, 1, 0]);
    let mut buf = m.allocation(1).unwrap().bytes().to_vec();
    assert!(buf[56..].iter().all(|&b| b == 0xa5));
    assert_eq!(
        execute(&mut buf, "put", &[3, 1, 1, MAX - 1, MAX], true),
        [0, 3, 3, 1, 0]
    );
    for start in [56, 112, 128, 136] {
        assert_eq!(buf[start..start + 8], [0xa5; 8]);
    }
    assert_eq!(execute(&mut buf, "get", &[3, 3, 3, 1], false), [1, 0]);
    assert_eq!(
        execute(&mut buf, "put", &[3, 3, 3, MAX, MAX], true),
        [0, 3, 3, 0, 0]
    );
    assert_eq!(
        execute(&mut buf, "put", &[3, 3, 3, 0, 1], false),
        [2, 3, 3, 0, 0]
    );
    assert_eq!(
        execute(&mut buf, "remove", &[3, 3, 3, 0], false),
        [1, 3, 3, 0]
    );
    assert_eq!(
        execute(&mut buf, "remove", &[3, 3, 3, MAX], true),
        [0, 1, 1, MAX]
    );
    assert_eq!(
        execute(&mut buf, "last", &[3, 1, 1], false),
        [0, MAX - 1, MAX]
    );
}

#[test]
fn source_history_against_ordered_map() {
    let mut bytes = vec![0xa5; 16 + 56 * 8];
    let (mut n, mut r) = (0, 0);
    let mut map = BTreeMap::new();
    for (put, k) in [
        (true, 0),
        (true, 1),
        (true, 1 << 63),
        (true, 8),
        (true, MAX),
        (true, 1),
        (false, 9),
        (false, 0),
        (true, MAX),
        (false, 8),
        (false, 1 << 63),
        (false, MAX),
        (false, 1),
        (true, 0),
    ] {
        let v = k ^ n;
        let mut args = vec![8, n, r, k];
        let old = map.get(&k).copied();
        let op = if put { "put" } else { "remove" };
        if put {
            args.push(v);
        }
        let out = execute(&mut bytes, op, &args, true);
        if put && old.is_none() && map.len() == 4 {
            assert_eq!(out, [2, n, r, 0, 0]);
        } else if put {
            assert_eq!(out[0], 0);
            assert_eq!(
                out[3..],
                [u64::from(old.is_none()), old.unwrap_or_default()]
            );
            map.insert(k, v);
        } else {
            assert_eq!(out[0], u64::from(old.is_none()));
            assert_eq!(out[3], map.remove(&k).unwrap_or_default());
            if old.is_none() {
                assert_eq!(out[1..3], [n, r]);
            }
        }
        (n, r) = (out[1], out[2]);
        assert_eq!(n, (2 * map.len() as u64).saturating_sub(1));
        assert_eq!(r == 0, n == 0);
        for (entry, bound) in [
            ("first", map.first_key_value()),
            ("last", map.last_key_value()),
        ] {
            let want = bound.map_or([1, 0, 0], |(&k, &v)| [0, k, v]);
            assert_eq!(execute(&mut bytes, entry, &[8, n, r], false), want);
        }
        for (&key, &value) in &map {
            assert_eq!(
                execute(&mut bytes, "get", &[8, n, r, key], false),
                [0, value]
            );
        }
    }
}
