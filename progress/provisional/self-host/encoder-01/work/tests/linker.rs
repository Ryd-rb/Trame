use num_traits::ToPrimitive;
use trame_bootstrap::{linker_frontend, linker_model};
use trame_systems_ir_provisional::machine::Data;

const ROOT: &[u8] = b"!s1 (name M entry f decls [[fn f [] [] c [[b [] [] [r ret []]]]]])";

fn link(lengths: &[u64], capacity: usize, words: usize) -> ([u64; 3], Vec<u8>) {
    let run = linker_model(ROOT, lengths, words, capacity, 250_000).unwrap();
    let values = run.result(0).expect("reader terminated");
    let status = std::array::from_fn(|i| match &values[i] {
        Data::Int(_, n) => n.to_u64().unwrap(),
        _ => panic!(),
    });
    assert_eq!(run.allocation(1).unwrap().bytes(), ROOT);
    (status, run.allocation(4).unwrap().bytes().to_vec())
}

#[test]
fn the_single_module_is_bound_exactly() {
    linker_frontend().unwrap();
    let n = ROOT.len();
    let (result, copy) = link(&[n as u64], n, 512);
    assert_eq!(result, [0, 1, n as u64]);
    assert_eq!(copy, ROOT);
    let (status, _) = link(&[n as u64], n - 1, 512);
    assert_eq!(status[0], 57);
    assert_eq!(link(&[n as u64], n, 0).0[0], 15);
    assert!(
        matches!(linker_model(ROOT,&[n as u64],512,n,1),Err(e) if e.0=="unresolved.step-budget")
    );
}

#[test]
fn table_is_untrusted_and_must_partition_the_entire_grant() {
    let n = ROOT.len() as u64;
    for sizes in [
        vec![],
        vec![0, n],
        vec![n, 0],
        vec![n - 1],
        vec![n + 1],
        vec![1, u64::MAX],
        vec![u64::MAX],
    ] {
        let (result, out) = link(&sizes, n as usize, 512);
        assert_eq!(result[0], 56, "{sizes:?}");
        assert!(out.iter().all(|v| *v == 0xa5))
    }
}
