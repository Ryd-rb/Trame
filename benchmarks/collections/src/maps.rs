use crate::measure::{Case, Input, Outcome, Side, batch};
use std::collections::{HashMap, hash_map::RandomState};
use std::sync::OnceLock;
use trame_native_bootstrap::{Machine, Region, chain_map, hash_map};

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            structure: "hash_map",
            rust: "HashMap<u64,u64>",
            workload: "reset, put, update, lookup, remove at 50% load",
            sizes: [32, 512],
            ops: |n| 1 + 4 * n,
            run: run::<false>,
        },
        Case {
            structure: "chain_map",
            rust: "HashMap<u64,u64>",
            workload: "reset, put, update, lookup, remove at 50% load",
            sizes: [32, 512],
            ops: |n| 1 + 4 * n,
            run: run::<true>,
        },
    ]
}
fn run<const CHAIN: bool>(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let capacity = i.n * 2;
    if side == Side::Trame {
        let words = if CHAIN {
            capacity * 4 + 1
        } else {
            capacity * 3
        };
        let mut bytes = vec![0; words * 8];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let c = capacity as u64;
        macro_rules! invoke {
            ($op:ident $(,$arg:expr)*)=>{
                if CHAIN{chain_map::$op(&mut m,p,c $(,$arg)*)}
                else{hash_map::$op(&mut m,p,c $(,$arg)*)}.unwrap()
            }
        }
        let mut out = batch(reps, trace, |sink| {
            assert_eq!(invoke!(v_clear), (0,));
            for update in [false, true] {
                for (&k, &v) in i.keys.iter().zip(&i.values) {
                    let x = if update { !v } else { v };
                    let (status, inserted, old) = invoke!(v_put, k, x);
                    assert_eq!(status, 0);
                    sink.take(inserted);
                    sink.take(old);
                }
            }
            for &k in i.keys.iter().rev() {
                let (s, v) = invoke!(v_get, k);
                assert_eq!(s, 0);
                sink.take(v)
            }
            for &k in &i.keys {
                let (s, v) = invoke!(v_remove, k);
                assert_eq!(s, 0);
                sink.take(v)
            }
        });
        out.ticks = m.ticks();
        out
    } else {
        // Reuse a single standard random state across paired measurements.
        static HASHER: OnceLock<RandomState> = OnceLock::new();
        let mut map = HashMap::with_capacity_and_hasher(
            capacity,
            HASHER.get_or_init(RandomState::new).clone(),
        );
        batch(reps, trace, |sink| {
            map.clear();
            for update in [false, true] {
                for (&k, &v) in i.keys.iter().zip(&i.values) {
                    let old = map.insert(k, if update { !v } else { v });
                    sink.take(old.is_none().into());
                    sink.take(old.unwrap_or(0));
                }
            }
            for k in i.keys.iter().rev() {
                sink.take(map[k]);
            }
            for k in &i.keys {
                sink.take(map.remove(k).unwrap())
            }
        })
    }
}
