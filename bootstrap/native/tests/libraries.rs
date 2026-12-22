use trame_native_bootstrap::{Machine, Observed, Ptr, Region};
use trame_systems_ir_provisional::{
    Module,
    ir::Contracts,
    machine::{Allocation, Data, Effect, Effects, Pointer, Range},
};

#[derive(Clone, Copy)]
enum Arg {
    P(usize),
    U(u64),
}
use Arg::*;
struct Guest {
    module: Module,
    contracts: Contracts,
    storage: Vec<Vec<u8>>,
}
impl Guest {
    fn new(src: &[u8], contracts: Contracts, sizes: &[usize]) -> Self {
        let module = Module::decode(src).unwrap();
        module.validate(&contracts).unwrap();
        Self {
            module,
            contracts,
            storage: sizes.iter().map(|n| vec![0; 8 * (*n).max(1)]).collect(),
        }
    }
    fn call(
        &mut self,
        entry: &str,
        args: &[Arg],
        op: impl FnOnce(&mut Machine<'_, '_, true>, &[Ptr]) -> Vec<u64>,
    ) {
        let inputs = args
            .iter()
            .map(|a| match *a {
                P(i) => Data::Ptr(Pointer {
                    allocation: i as u64 + 1,
                    offset: 0,
                }),
                U(v) => Data::integer("u64", v).unwrap(),
            })
            .collect();
        let alloc = self
            .storage
            .iter()
            .enumerate()
            .map(|(i, b)| {
                (
                    i as u64 + 1,
                    Allocation::owned(b.clone(), true, 8, 0).unwrap(),
                )
            })
            .collect();
        let ranges: Vec<_> = self
            .storage
            .iter()
            .enumerate()
            .map(|(i, b)| Range {
                allocation: i as u64 + 1,
                start: 0,
                end: b.len() as u64,
            })
            .collect();
        let mut module = self.module.clone();
        module.entry = entry.to_owned();
        let mut oracle = trame_systems_ir_provisional::machine::Machine::new(
            module,
            &self.contracts,
            inputs,
            alloc,
            Effects {
                reads: ranges.clone(),
                writes: ranges,
            },
        )
        .unwrap();
        oracle.run_isolated(150_000).unwrap();
        let mut r: Vec<_> = self
            .storage
            .iter_mut()
            .map(|b| Region::owned(b, 8).unwrap())
            .collect();
        let count = r.len();
        let mut guest = Machine::<true>::new(&mut r, 150_000).unwrap();
        let p: Vec<_> = (0..count).map(|i| guest.base(i).unwrap()).collect();
        let result = op(&mut guest, &p);
        assert_eq!(
            result,
            oracle
                .result(0)
                .unwrap()
                .iter()
                .map(|v| match v {
                    Data::Int(_, n) => u64::try_from(n).unwrap(),
                    Data::Bool(b) => u64::from(*b),
                    _ => panic!(),
                })
                .collect::<Vec<_>>(),
            "{entry} results"
        );
        assert_eq!(guest.ticks(), oracle.tick(), "{entry} ticks");
        assert_eq!(guest.trace().len(), oracle.trace().len());
        for (i, (a, b)) in guest.trace().iter().zip(oracle.trace()).enumerate() {
            assert_eq!(
                (a.function, a.site),
                (b.function.as_str(), b.site.as_str()),
                "{entry} #{i}"
            );
            let mem = |v: &[u8]| {
                let mut out = [0; 16];
                out[..v.len()].copy_from_slice(v);
                u128::from_le_bytes(out)
            };
            let event = match &b.effect {
                Effect::Load(p, v) => {
                    Observed::Load(p.allocation as usize - 1, p.offset, v.len(), mem(v))
                }
                Effect::Store(p, v) => {
                    Observed::Store(p.allocation as usize - 1, p.offset, v.len(), mem(v))
                }
                Effect::Branch(b) => Observed::Branch(*b),
                Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => {
                    Observed::Step
                }
                _ => panic!(),
            };
            assert_eq!(a.observed, event, "{entry} #{i}");
        }
        for i in 0..count {
            assert_eq!(
                guest.bytes(i).unwrap(),
                oracle.allocation(i as u64 + 1).unwrap().bytes(),
                "{entry} allocation {i}"
            );
        }
    }
}

#[test]
fn collision_path_reuse_and_update() {
    use trame_native_bootstrap::{chain_map, hash_map};
    for (name, chain) in [("hash_map", false), ("chain_map", true)] {
        let mut g = Guest::new(
            trame_hash_checks::source(name),
            trame_hash_checks::contracts(name),
            &[13],
        );
        macro_rules! invoke{
            ($name:ident,$vm:expr,$p:expr $(,$arg:expr)*)=>{
                if chain {chain_map::$name($vm,$p[0],3 $(,$arg)*)}else{hash_map::$name($vm,$p[0],3 $(,$arg)*)}.unwrap()
            }
        }
        g.call("clear", &[P(0), U(3)], |m, p| {
            vec![invoke!(v_clear, m, p).0 as u64]
        });
        for k in [0, u64::MAX, 37, 42, u64::MAX] {
            g.call("put", &[P(0), U(3), U(k), U(!k)], |m, p| {
                let (s, i, v) = invoke!(v_put, m, p, k, !k);
                vec![s.into(), i, v]
            });
            g.call("get", &[P(0), U(3), U(k)], |m, p| {
                let (s, v) = invoke!(v_get, m, p, k);
                vec![s.into(), v]
            });
        }
        for k in [0, 0, 37, u64::MAX] {
            g.call("remove", &[P(0), U(3), U(k)], |m, p| {
                let (s, v) = invoke!(v_remove, m, p, k);
                vec![s.into(), v]
            });
        }
        g.call("put", &[P(0), U(3), U(5), U(20)], |m, p| {
            let (s, i, v) = invoke!(v_put, m, p, 5, 20);
            vec![s.into(), i, v]
        });
    }
}
