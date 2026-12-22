use trame_rank_select_checks::{Buffer, contracts, execute, result, source};
use trame_systems_ir_provisional::{Module, machine::Effect};
mod support;
use support::Example;

#[test]
fn exact_module_and_entry() {
    let src = source("rank_select");
    assert_eq!(src, include_bytes!("../../rank_select.trame"));
    let m = Module::decode(src).unwrap();
    assert_eq!(m.name, "rank_select");
    assert_eq!(m.entry, "build");
    m.validate(&contracts("rank_select")).unwrap();
}

fn check(bits: &[bool], exhaustive: bool) {
    let x = Example::new(bits);
    let len = x.directory.len();
    let mut q = vec![0xbadcafe; len + 2];
    let mut out = Buffer::guarded(&q, true);
    out.write.end = 8 + len * 8;
    let input = Buffer::guarded(&x.words, false);
    let cap = q.len() as u64;
    let build = execute("build", &[x.n, cap], &[input.clone(), out]).unwrap();
    assert_eq!(result(&build), (0, x.positions[1].len() as u64));
    assert_eq!(build.allocation(1).unwrap().bytes(), input.bytes);
    q[..len].copy_from_slice(&x.directory);
    let mut index = Buffer::guarded(&q, false);
    assert_eq!(build.allocation(2).unwrap().bytes(), index.bytes);
    index.read.end = 8 + len * 8;
    let buffers = [input, index];
    let query = |name: &str, arg: u64| {
        let run = execute(name, &[x.n, cap, arg], &buffers).unwrap();
        let loads = run
            .trace()
            .iter()
            .filter(|e| matches!(&e.effect,Effect::Load(p,_) if p.allocation==1))
            .count();
        assert!(loads <= if name.starts_with("rank") { 1 } else { 8 });
        for (i, b) in buffers.iter().enumerate() {
            assert_eq!(run.allocation(i as u64 + 1).unwrap().bytes(), b.bytes);
        }
        result(&run)
    };
    for pos in 0..=x.n {
        if !exhaustive && ![0, 63, 64, 65, 448, 511, 512, 513, x.n - 1, x.n].contains(&pos) {
            continue;
        }
        let ones = bits[..pos as usize].iter().filter(|&&b| b).count() as u64;
        let a = query("rank1", pos);
        let b = query("rank0", pos);
        assert_eq!((a, b), ((0, ones), (0, pos - ones)));
        assert_eq!(a.1 + b.1, pos);
    }
    for (symbol, (rank, select)) in [("rank0", "select0"), ("rank1", "select1")]
        .into_iter()
        .enumerate()
    {
        let set = &x.positions[symbol];
        for (k, &pos) in set.iter().enumerate() {
            if !exhaustive && ![0, 63, 64, 511, 512, set.len() - 1].contains(&k) {
                continue;
            }
            let hit = query(select, k as u64);
            assert_eq!(hit, (0, pos));
            assert_eq!(query(rank, hit.1), (0, k as u64));
        }
        assert_eq!(query(select, set.len() as u64), (1, 0));
        assert_eq!(query(rank, x.n + 1), (1, 0));
    }
}

#[test]
fn exhaustive_short() {
    for n in 0..=3 {
        for mask in 0..1 << n {
            check(
                &(0..n).map(|i| mask & (1 << i) != 0).collect::<Vec<_>>(),
                true,
            );
        }
    }
}

#[test]
fn blocks_and_padding() {
    for n in [63, 64, 65, 511, 512, 513, 2053] {
        let bits: Vec<_> = (0..n)
            .map(|i| match i / 512 {
                1 => false,
                2 => true,
                _ => i % 5 < 2,
            })
            .collect();
        check(&bits, false);
    }
}

#[test]
fn rejected_scalars_use_no_grants() {
    let mut b = Buffer::guarded(&[], false);
    b.initialized = false;
    let buffers = [b.clone(), b];
    let max = u64::MAX;
    let limit = max / 8;
    let required = (1u64 << 56) + 1;
    for entry in ["build", "rank0", "rank1", "select0", "select1"] {
        for (n, cap, code) in [
            (0, 0, 2),
            (1, 2, 2),
            (513, 4, 2),
            (max, required - 1, 2),
            (max, max, 3),
            (0, limit + 1, 3),
        ] {
            let args = [n, cap, max];
            let run = execute(
                entry,
                &args[..if entry == "build" { 2 } else { 3 }],
                &buffers,
            )
            .unwrap();
            assert_eq!(result(&run), (code, 0));
            assert!(
                run.trace()
                    .iter()
                    .all(|e| !matches!(e.effect, Effect::Load(..) | Effect::Store(..)))
            );
            for id in 1..=2 {
                assert_eq!(run.allocation(id).unwrap().bytes(), buffers[0].bytes);
            }
        }
    }
    for entry in ["rank0", "rank1", "select0", "select1"] {
        let run = execute(entry, &[max - 1, limit, max], &buffers).unwrap();
        assert_eq!(result(&run), (1, 0));
    }
    // The representable ceiling passes shape, then faults on the first input word.
    assert_eq!(
        execute("build", &[max, required], &buffers)
            .err()
            .unwrap()
            .0,
        "memory.uninitialized"
    );
}

#[test]
fn directory_only_queries_do_not_touch_input() {
    let x = Example::new(&[false; 65]);
    let mut p = Buffer::guarded(&x.words, false);
    p.read = 0..0;
    let q = Buffer::guarded(&x.directory, false);
    let buffers = [p, q];
    for (name, arg, expected) in [
        ("rank1", 0, (0, 0)),
        ("rank0", 64, (0, 64)),
        ("rank0", 65, (0, 65)),
        ("select1", 0, (1, 0)),
    ] {
        let run = execute(name, &[65, 3, arg], &buffers).unwrap();
        assert_eq!(result(&run), expected);
    }
    let error = execute("rank1", &[65, 3, 63], &buffers).err().unwrap();
    assert_eq!(error.0, "contract.effect");
}

#[test]
fn distinct_read_write_initialization_and_alignment_faults() {
    let p = Buffer::guarded(&[7], false);
    let q = Buffer::guarded(&[0; 3], true);
    let fault = |name: &str, args: &[u64], a: Buffer, b: Buffer, code: &str| {
        assert_eq!(execute(name, args, &[a, b]).err().unwrap().0, code);
    };
    let mut x = p.clone();
    x.initialized = false;
    fault("build", &[3, 3], x, q.clone(), "memory.uninitialized");
    let mut x = p.clone();
    x.read = 0..0;
    fault("build", &[3, 3], x, q.clone(), "contract.effect");
    let mut x = p.clone();
    x.offset = 1;
    fault("build", &[3, 3], x, q.clone(), "memory.alignment");
    let mut y = q.clone();
    y.write = 0..0;
    fault("build", &[3, 3], p.clone(), y, "contract.effect");
    let mut y = q;
    y.read = 8..32;
    fault("rank1", &[3, 3, 3], p.clone(), y, "memory.uninitialized");
    let mut y = Buffer::guarded(&[0, 0, 3], false);
    y.read = 0..0;
    fault("select1", &[3, 3, 1], p, y, "contract.effect");
}
