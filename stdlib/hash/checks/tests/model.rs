use std::collections::{BTreeMap, HashMap};
use trame_hash_checks::{contracts, source};
use trame_systems_ir_provisional::{
    Module,
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

const MODULES: [&str; 2] = ["hash_map", "chain_map"];
struct Map {
    name: &'static str,
    cap: u64,
    module: Module,
    bytes: Vec<u8>,
}
impl Map {
    fn new(name: &'static str, cap: u64) -> Self {
        let module = Module::decode(source(name)).unwrap();
        module.validate(&contracts(name)).unwrap();
        let size = if name == "chain_map" {
            4 * cap + 1
        } else {
            3 * cap
        };
        let mut m = Self {
            name,
            cap,
            module,
            bytes: vec![0xb7; 16 + 8 * size as usize],
        };
        assert_eq!(m.op("clear", &[]), [0]);
        m
    }
    fn op(&mut self, entry: &str, args: &[u64]) -> Vec<u64> {
        let mut module = self.module.clone();
        module.entry = entry.to_owned();
        let mut actual = vec![
            Data::Ptr(Pointer {
                allocation: 1,
                offset: 8,
            }),
            Data::integer("u64", self.cap).unwrap(),
        ];
        actual.extend(args.iter().map(|&v| Data::integer("u64", v).unwrap()));
        let len = self.bytes.len();
        let range = Range {
            allocation: 1,
            start: 8,
            end: len as u64 - 8,
        };
        let effects = Effects {
            reads: if entry == "clear" {
                vec![]
            } else {
                vec![range.clone()]
            },
            writes: if entry == "get" { vec![] } else { vec![range] },
        };
        let alloc = Allocation::owned(self.bytes.clone(), true, 8, 0).unwrap();
        let mut machine = Machine::new(
            module,
            &contracts(self.name),
            actual,
            BTreeMap::from([(1, alloc)]),
            effects,
        )
        .unwrap();
        machine.run_isolated(100_000).unwrap();
        let output: Vec<_> = machine
            .result(0)
            .unwrap()
            .iter()
            .map(|v| match v {
                Data::Int(_, n) => u64::try_from(n).unwrap(),
                _ => panic!(),
            })
            .collect();
        let after = machine.allocation(1).unwrap().bytes();
        if output[0] != 0 || entry == "get" {
            assert_eq!(after, self.bytes)
        }
        assert_eq!(&after[..8], &[0xb7; 8]);
        assert_eq!(&after[len - 8..], &[0xb7; 8]);
        self.bytes.copy_from_slice(after);
        output
    }
    fn corrupt(&mut self, index: usize, value: u64) {
        self.bytes[8 + index * 8..16 + index * 8].copy_from_slice(&value.to_le_bytes());
    }
}

fn bucket(k: u64, c: u64) -> u64 {
    let folded = k ^ (k >> 32);
    let mix = folded.wrapping_mul(11400714819323198485);
    (mix ^ (mix >> 32)) % c
}

#[test]
fn same_bucket_wraparound_delete_and_reuse_without_duplicates() {
    for name in MODULES {
        let cap = 5;
        let mut m = Map::new(name, cap);
        let keys: Vec<u64> = (0..)
            .filter(|&k| bucket(k, cap) == cap - 1)
            .take(7)
            .collect();
        for (i, &k) in keys[..5].iter().enumerate() {
            assert_eq!(m.op("put", &[k, i as u64]), [0, 1, 0]);
        }
        assert_eq!(m.op("put", &[keys[5], 99]), [2, 0, 0]);
        assert_eq!(m.op("get", &[keys[6]]), [1, 0]);
        assert_eq!(m.op("put", &[keys[2], 100]), [0, 0, 2]);
        assert_eq!(m.op("remove", &[keys[1]]), [0, 1]);
        assert_eq!(m.op("remove", &[keys[1]]), [1, 0]);
        assert_eq!(m.op("put", &[keys[4], 77]), [0, 0, 4]);
        assert_eq!(m.op("put", &[keys[5], 99]), [0, 1, 0]);
        for (i, v) in [(0, 0), (2, 100), (3, 3), (4, 77), (5, 99)] {
            assert_eq!(m.op("get", &[keys[i]]), [0, v]);
        }
        for i in [3, 0, 5, 4, 2] {
            assert_eq!(m.op("remove", &[keys[i]])[0], 0);
        }
        for &k in &keys[..5] {
            assert_eq!(m.op("put", &[k, 0]), [0, 1, 0]);
        }
        assert_eq!(m.op("clear", &[]), [0]);
        for &k in &keys {
            assert_eq!(m.op("get", &[k]), [1, 0]);
        }
    }
}
#[test]
fn full_range_zero_capacity_and_repeated_lifetimes() {
    for name in MODULES {
        for c in [0, 1, 3, 7] {
            let mut m = Map::new(name, c);
            let mut model = HashMap::new();
            for i in 0..28 {
                let k = [0, u64::MAX, 123, 15, 3, 0, 456, 7, 9][i % 9];
                let v = u64::MAX - i as u64;
                let expected = if let Some(slot) = model.get_mut(&k) {
                    [0, 0, std::mem::replace(slot, v)]
                } else if model.len() < c as usize {
                    model.insert(k, v);
                    [0, 1, 0]
                } else {
                    [2, 0, 0]
                };
                assert_eq!(m.op("put", &[k, v]), expected);
                assert_eq!(m.op("get", &[k]), model.get(&k).map_or([1, 0], |&v| [0, v]));
                if i % 3 == 0 {
                    let del = if i % 2 == 0 { 0 } else { k };
                    assert_eq!(
                        m.op("remove", &[del]),
                        model.remove(&del).map_or([1, 0], |v| [0, v])
                    );
                }
            }
        }
    }
}

#[test]
fn bad_capacity_state_index_or_cycle_rejects_without_write() {
    for name in MODULES {
        let mut m = Map::new(name, 1);
        m.cap = u64::MAX;
        assert_eq!(m.op("clear", &[]), [3]);
        assert_eq!(m.op("put", &[1, 1]), [3, 0, 0]);
        assert_eq!(m.op("get", &[1]), [3, 0]);
        assert_eq!(m.op("remove", &[1]), [3, 0]);
        m.cap = 1;
        m.corrupt(0, 42);
        assert_eq!(m.op("put", &[2, 2]), [3, 0, 0]);
        assert_eq!(m.op("get", &[3]), [3, 0]);
        assert_eq!(m.op("remove", &[1]), [3, 0]);
    }
    let mut m = Map::new("chain_map", 1);
    m.corrupt(1, 1);
    assert_eq!(m.op("put", &[7, 1]), [3, 0, 0]);
    m.op("clear", &[]);
    m.op("put", &[42, 99]);
    m.corrupt(1, 1);
    assert_eq!(m.op("get", &[7]), [3, 0]);
    assert_eq!(m.op("remove", &[42]), [3, 0]);
}
