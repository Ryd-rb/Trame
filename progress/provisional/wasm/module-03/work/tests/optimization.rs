#![forbid(unsafe_code)]
use trame_wasm::{Map, Op, Target, lower, verify_parts};
use trame_wire::compact;

fn inspect(source: &str) -> (Target, Map, Vec<u8>) {
    let c = lower(source.as_bytes()).unwrap();
    c.verify().unwrap();
    let target: Target = compact::from_slice(c.target()).unwrap();
    let map: Map = compact::from_slice(c.map()).unwrap();
    for (pc, cut) in map.cuts.iter().enumerate() {
        assert_eq!(usize::from(cut.pc), pc);
        assert!(cut.binary_start < cut.binary_end && cut.binary_end <= c.binary().len());
        assert_eq!(cut.tick_delta, 1);
        assert!(cut.target_start < cut.target_end && cut.target_end <= target.ops.len());
    }
    (target, map, c.binary().to_vec())
}

#[test]
fn unequal_join_keeps_dynamic_time_through_return() {
    use Op::*;
    let (t, m, _) = inspect("!u1\nbr0 0 2\nmov 1 0\nbr0 0 3\nret 0 1 0\n");
    assert_eq!(m.administrative_ops.len(), 5);
    for (pc, cut) in m.cuts.iter().enumerate() {
        let code = &t.ops[cut.target_start..cut.target_end];
        if pc < 2 {
            assert!(code.starts_with(&[Const(pc as u32 + 1), Set(16)]))
        } else {
            assert!(code.starts_with(&[Get(16), Const(1), Add, Set(16)]))
        }
    }
    assert_eq!(
        m.cuts[2].successors,
        [("zero".into(), Some(3)), ("nonzero".into(), Some(3))]
    );
    assert!(matches!(t.ops[m.cuts[2].target_end - 1], BrIf(0)));
}

#[test]
fn equal_join_and_shared_target_need_one_counter_constant() {
    use Op::*;
    let (t, m, _) = inspect("!u1\nbr0 0 2\njmp 3\nmov 1 0\nret 0 1 0\n");
    let last = m.cuts.last().unwrap();
    assert_eq!(
        t.ops[last.target_start..last.target_start + 2],
        [Const(3), Set(16)]
    );
    assert!(matches!(t.ops[m.cuts[1].target_end - 1], Br(1)));
    let (t, m, _) = inspect("!u1\nbr0 0 3\nbr0 1 3\nmov 1 0\nret 0 1 0\n");
    assert_eq!(m.administrative_ops.len(), 3);
    assert_eq!(t.ops.iter().filter(|op| **op == Block).count(), 1);
    assert_eq!(t.ops.iter().filter(|op| **op == BrIf(0)).count(), 2);
}

#[test]
fn no_arrival_proof_does_not_remove_or_substitute_dead_code() {
    use Op::*;
    let (t, m, _) = inspect("!u1\nret 0 1 2\nbr0 1 3\nmov 1 0\nret 0 1 2\n");
    assert_eq!(m.cuts.len(), 4);
    assert_eq!(m.administrative_ops.len(), 3);
    for cut in &m.cuts[1..] {
        assert_eq!(
            t.ops[cut.target_start..cut.target_start + 4],
            [Get(16), Const(1), Add, Set(16)]
        );
    }
}

#[test]
fn sixty_four_uses_signed_leb_and_altered_cuts_fail_closed() {
    let s = format!("!u1\n{}ret 15 0 15\n", "mov 15 0\n".repeat(63));
    let (t, mut m, b) = inspect(&s);
    assert_eq!(m.administrative_ops.len(), 1);
    assert_eq!(t.ops[m.cuts[63].target_start], Op::Const(64));
    let i = m.cuts[63].binary_start;
    assert_eq!(&b[i..i + 3], &[0x41, 0xc0, 0x00]);
    let c = lower(s.as_bytes()).unwrap();
    m.cuts[63].binary_start -= 1;
    assert!(verify_parts(s.as_bytes(), c.target(), &b, &compact::to_vec(&m).unwrap()).is_err());
    let mut wrong = b;
    wrong[i + 1] = 0xc1;
    assert!(verify_parts(s.as_bytes(), c.target(), &wrong, c.map()).is_err());
}
