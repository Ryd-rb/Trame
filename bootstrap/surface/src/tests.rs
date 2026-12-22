use super::plan::*;
#[cfg(feature = "reference")]
#[path = "differential.rs"]
mod differential;
#[cfg(trame_surface_sample)]
#[path = "scalar_test.rs"]
mod scalar_test;
#[test]
fn rendered_workloads_are_bounded_and_opt_in() {
    let read = |s: &str| super::Options::read(s.split_ascii_whitespace().map(str::to_string));
    for args in [
        "--workload",
        "--probe 0 --workload",
        "--profile 60 --workload",
        "--probe 200001",
        "--check --probe 2",
        "--validation",
    ] {
        assert!(read(args).is_err(), "{args}");
    }
    assert!(!read("").unwrap().workload);
    assert!(!read("--probe 60").unwrap().workload);
    let o = read("--probe 720 --workload --validation --case 1 --seed -2").unwrap();
    assert_eq!((o.probe, o.case, o.seed()), (Some(720), 1, -2));
    assert!(o.workload && o.validation);
}
#[test]
fn application_self_check() {
    let mut m = allocate(6221105, 0);
    checked(|f| start(&mut m, f), START_FUEL).unwrap();
    assert_eq!(checked(|f| check(&mut m, f), TEST_FUEL).unwrap(), 0);
}
#[test]
fn finite_native_replay() {
    replay().unwrap();
}

#[cfg(trame_surface_sample)]
#[test]
fn device_loans_match_the_program() {
    let mut m = allocate(0, 0);
    checked(|f| start(&mut m, f), START_FUEL).unwrap();
    assert_eq!(
        checked(|f| frame(&mut m, f), FRAME_FUEL).unwrap(),
        Action::Present
    );
    put(&mut m[EVENTS], 4, &[16]);
    assert_eq!(
        checked(|f| frame(&mut m, f), FRAME_FUEL).unwrap(),
        Action::Quit
    );
}
#[cfg(trame_surface_sample)]
#[test]
fn signed_scaling_has_precise_fuel_and_faults() {
    use trame_native::{Fault, flat};
    for (a, b, c) in [
        (65536, 65536, 65536),
        (-5, 7, 3),
        (5, 7, -3),
        (i32::MIN, i32::MIN, i32::MIN),
        (i32::MAX, i32::MAX, i32::MAX),
        (i32::MIN, 1, -1),
        (i32::MAX, 2, 1),
        (0, 1, 0),
    ] {
        let expected = (i64::from(a) * i64::from(b))
            .checked_div(i64::from(c))
            .and_then(|v| i32::try_from(v).ok());
        for budget in 0..10 {
            let mut left = budget;
            let result = flat::v_scale(&mut left, a, b, c);
            let steps = if c == 0 {
                4
            } else if expected.is_none() {
                5
            } else {
                7
            };
            if budget < steps || budget == steps && expected.is_none() {
                assert_eq!(result, Err(Fault::Limit));
                assert_eq!(left, 0);
            } else {
                assert_eq!(result, expected.map(|n| (n,)).ok_or(Fault::Integer));
                assert_eq!(left, budget - steps);
            }
        }
    }
}
