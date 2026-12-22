#![forbid(unsafe_code)]
use trame_native_bootstrap::{Machine, Observed, Region, adjacency as g};
#[test]
fn logical_cost_by_row_position() {
    let n = 64;
    let mut graph = vec![0; 8 * (2 + 3 * n)];
    {
        let mut r = [Region::owned(&mut graph, 8).unwrap()];
        let mut vm = Machine::<false>::new(&mut r, 200_000).unwrap();
        let p = vm.base(0).unwrap();
        assert_eq!(g::v_init(&mut vm, p, 64, 64), Ok((0,)));
        for v in 0..64 {
            assert_eq!(g::v_add(&mut vm, p, 64, 64, 0, v), Ok((0, 1)))
        }
    }
    for (name, k, expected) in [("head", 63, 1), ("tail", 0, 64), ("bfs", 0, 128)] {
        let mut d = vec![0; n * 8];
        let mut q = vec![0; n * 8];
        let mut r = [
            Region::input(&graph, 8).unwrap(),
            Region::owned(&mut d, 8).unwrap(),
            Region::owned(&mut q, 8).unwrap(),
        ];
        let mut vm = Machine::<true>::new(&mut r, 200_000).unwrap();
        let [p, d, q] = [0, 1, 2].map(|i| vm.base(i).unwrap());
        if name == "bfs" {
            assert_eq!(g::v_bfs(&mut vm, p, 64, 64, 0, d, q, 64), Ok((0, 64)));
        } else {
            // A duplicate must succeed without graph writes, even with no room.
            assert_eq!(g::v_add(&mut vm, p, 64, 64, 0, k), Ok((0, 0)));
        }
        let visits = vm
            .trace()
            .iter()
            .filter(|s| s.site == "destination" && matches!(s.function, "walk" | "bfs"))
            .count();
        let loads = vm
            .trace()
            .iter()
            .filter(|s| matches!(s.observed, Observed::Load(0, ..)))
            .count();
        assert_eq!(visits, expected);
        println!(
            "{name} visits={visits} graph_loads={loads} ticks={}",
            vm.ticks()
        );
    }
}
