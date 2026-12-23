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
fn benchmark_samples_require_a_bounded_headless_profile() {
    let read = |s: &str| super::Options::read(s.split_ascii_whitespace().map(str::to_string));
    for args in [
        "--samples",
        "--check --samples",
        "--probe 64 --workload --samples",
        "--profile 0 --samples",
        "--samples --profile 200001",
        "--profile 60 --samples --check",
    ] {
        assert!(read(args).is_err(), "{args}");
    }
    assert!(!read("--profile 1").unwrap().samples);
    let opt = read("--samples --profile 200000 --case -7 --seed 3").unwrap();
    assert!(opt.samples);
    assert_eq!((opt.profile, opt.case, opt.seed()), (Some(200000), -7, 3));
}

#[test]
fn sample_rows_preserve_order_offsets_and_signed_extremes() {
    let mut values: Vec<i32> = (-63..=63).collect();
    values.extend([i32::MIN, i32::MAX]);
    let mut out = vec![];
    super::write_samples(&mut out, &values).unwrap();
    let text = String::from_utf8(out).unwrap();
    let mut recovered = vec![];
    for row in text.lines() {
        let mut columns = row.split_ascii_whitespace();
        assert_eq!(columns.next(), Some("steps"));
        let offset = columns.next().unwrap().parse::<usize>().unwrap();
        assert_eq!(offset, recovered.len());
        recovered.extend(columns.map(|v| v.parse::<i32>().unwrap()));
        assert_eq!(recovered.len() - offset, 64.min(values.len() - offset));
    }
    assert_eq!(recovered, values);
    assert!(super::write_samples(&mut &mut [0u8; 3][..], &values).is_err());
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
