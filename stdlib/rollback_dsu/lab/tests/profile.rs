//! A reproducible logical profile, separate from the untraced timing driver.
#![forbid(unsafe_code)]
use trame_native_bootstrap::{Machine, Observed, Region, Site, rollback_dsu as d};

fn profile(label: &str, sites: &[Site], expected: (usize, usize)) {
    let count = |op: fn(&Site) -> bool| sites.iter().filter(|s| op(s)).count();
    let loads = count(|s| matches!(s.observed, Observed::Load(..)));
    let stores = count(|s| matches!(s.observed, Observed::Store(..)));
    assert_eq!((loads, stores), expected);
    let access = count(|s| matches!(s.function, "slot" | "read" | "write"));
    let branch = count(|s| matches!(s.observed, Observed::Branch(..)));
    println!(
        "{label} ticks={} access_steps={access} branches={branch} loads={loads} stores={stores}",
        sites.len()
    );
}

#[test]
fn balanced_profile() {
    let (mut p, mut s, mut h) = ([0; 512], [0; 512], [0; 2016]);
    let mut regions = [
        Region::owned(&mut p, 8).unwrap(),
        Region::owned(&mut s, 8).unwrap(),
        Region::owned(&mut h, 8).unwrap(),
    ];
    let mut m = Machine::<true>::new(&mut regions, 50_000).unwrap();
    let (p, s, h) = (m.base(0).unwrap(), m.base(1).unwrap(), m.base(2).unwrap());
    assert_eq!(d::v_init(&mut m, p, s, 64), Ok((0,)));
    let start = m.trace().len();
    let mut t = 0;
    for width in [1, 2, 4, 8, 16, 32] {
        for i in (0..64).step_by(2 * width) {
            assert_eq!(
                d::v_union(&mut m, p, s, h, 64, 63, t, i, i + width as u64),
                Ok((0, t + 1, 1))
            );
            t += 1;
        }
    }
    profile("joins", &m.trace()[start..], (4 * 63, 6 * 63));
    let start = m.trace().len();
    assert_eq!(d::v_find(&mut m, p, s, 64, 63), Ok((0, 0)));
    profile("deepest", &m.trace()[start..], (8, 0));
    let start = m.trace().len();
    assert_eq!(d::v_rollback(&mut m, p, s, h, 64, 63, t, 0), Ok((0, 0, 63)));
    profile("undo", &m.trace()[start..], (11 * 63 + 1, 2 * 63));
    assert_eq!(m.ticks(), m.trace().len() as u64);
}
