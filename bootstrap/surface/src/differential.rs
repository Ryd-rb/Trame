//! Compare only declared application state, results, typed faults and UM-S
//! clocks. No display, graphics device, draw lists or image output involved.
use super::*;
use trame_native::Fault;
type Entry<T> = fn(&mut Memory, &mut u64) -> Result<T, Fault>;

fn compare<T: std::fmt::Debug + Eq>(
    fast: Entry<T>,
    standard: Entry<T>,
    a: &mut Memory,
    b: &mut Memory,
    fuel: u64,
) -> Result<T, Fault> {
    let (mut f, mut g) = (fuel, fuel);
    let result = fast(a, &mut f);
    let other = standard(b, &mut g);
    assert_eq!(result, other, "outcome at fuel={fuel}");
    assert_eq!(f, g, "clock at fuel={fuel}");
    for &slot in STATE {
        if a[slot] != b[slot] {
            let i = a[slot].iter().zip(&b[slot]).position(|(x, y)| x != y);
            panic!("state mismatch at array {slot}, word {i:?}, fuel {fuel}");
        }
    }
    result
}
#[test]
fn initial_loans_stops_and_resume_workloads() {
    for limit in [0, 1, 2, 4, 8, 31, 255, 8192, 100_000] {
        let mut a = allocate(-1, 0);
        let mut b = a.clone();
        let _ = compare(start, reference_start, &mut a, &mut b, limit);
    }
    for (seed, mode) in [(6221105, 0), (-115, 1)] {
        let mut a = allocate(seed, mode);
        let mut b = a.clone();
        compare(start, reference_start, &mut a, &mut b, START_FUEL).unwrap();
        for budget in [0, 1, 12, 255, 10000, 1000000] {
            let _ = compare(
                bench,
                reference_bench,
                &mut a.clone(),
                &mut b.clone(),
                budget,
            );
        }
        for i in 0..192 {
            for m in [&mut a, &mut b] {
                put(&mut m[EVENTS], 14, &[i]);
            }
            compare(bench, reference_bench, &mut a, &mut b, FRAME_FUEL).unwrap();
        }
        for dt in [0, 1000, 8333, 16667, 50000] {
            for m in [&mut a, &mut b] {
                put(&mut m[EVENTS], 2, &[dt]);
            }
            compare(frame, reference_frame, &mut a, &mut b, FRAME_FUEL).unwrap();
        }
    }
}
#[test]
fn exact_state_after_application_checks() {
    let mut a = allocate(6221105, 0);
    let mut b = a.clone();
    compare(start, reference_start, &mut a, &mut b, START_FUEL).unwrap();
    let result = compare(check, reference_check, &mut a, &mut b, TEST_FUEL);
    assert_eq!(result, Ok(0));
}
