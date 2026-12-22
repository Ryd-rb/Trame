//! Compare the generated paths against the site-by-site scalar lowering.
#![forbid(unsafe_code)]
use std::ops::Range;
use trame_native_bootstrap::{Fault, Machine, Region, vector};

#[derive(Debug, Clone, Copy)]
enum Operation {
    Set,
    Find,
    LowerBound,
}

type Snapshot = (Result<(u16, u64, u64), Fault>, u64, [[u8; 8]; 5]);

fn execute<const TRACE: bool>(
    op: Operation,
    base: i128,
    read: Range<usize>,
    write: Range<usize>,
    limit: u64,
) -> Snapshot {
    let mut data = [11u64, 22, 33, 44, 55].map(u64::to_le_bytes);
    let mut regions = [
        Region::input(&[1, 2, 3], 1).unwrap(),
        Region::owned(data.as_flattened_mut(), 8)
            .unwrap()
            .restrict(read, write)
            .unwrap(),
    ];
    let mut vm = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let p = vm.off(vm.base(1).unwrap(), base).unwrap();
    let answer = match op {
        Operation::Set => vector::v_set(&mut vm, p, 3, 3, 1, 123),
        Operation::Find => vector::v_find(&mut vm, p, 3, 3, 44),
        Operation::LowerBound => vector::v_lower_bound(&mut vm, p, 3, 3, 40),
    };
    (answer, vm.ticks(), data)
}

#[test]
fn typed_calls_preserve_fault_order_partial_writes_and_budgets() {
    for op in [Operation::Set, Operation::Find, Operation::LowerBound] {
        for base in [0, 1, 8, 16, 24, 40] {
            for (read, write) in [
                (0..40, 0..40),
                (8..32, 16..24),
                (8..31, 16..23),
                (16..32, 16..24),
                (9..40, 17..40),
                (8..8, 0..40),
                (0..40, 0..0),
            ] {
                let run = |limit| execute::<true>(op, base, read.clone(), write.clone(), limit);
                let (_, ticks, _) = run(u64::MAX);
                for limit in (0..=ticks + 1).chain([u64::MAX]) {
                    assert_eq!(
                        execute::<false>(op, base, read.clone(), write.clone(), limit),
                        run(limit),
                        "{op:?} at {base} read {read:?} write {write:?} budget {limit}"
                    );
                }
            }
        }
    }
}

#[test]
fn complete_word_required_without_changing_the_index_origin() {
    let search = |range| execute::<false>(Operation::Find, 8, range, 0..0, u64::MAX).0;
    assert_eq!(search(8..32), Ok((0, 3, 2)));
    assert_eq!(search(8..31), Err(Fault::Access));
    assert_eq!(search(16..40), Err(Fault::Access));

    // This operation only touches index 1. Its base can precede both grants.
    let (answer, _, data) = execute::<false>(Operation::Set, 8, 16..24, 16..24, u64::MAX);
    assert_eq!(answer, Ok((0, 3, 33)));
    assert_eq!(data.map(u64::from_le_bytes), [11, 22, 123, 44, 55]);
}
