use trame_tasks_provisional::*;

fn grant(p: Pointer, start: u64, end: u64) -> Grant {
    Grant {
        allocation: p.allocation,
        range: Range::new(start, end).unwrap(),
        share: Share::ONE,
    }
}
fn reject<T: std::fmt::Debug>(r: Result<T>, reason: &str) {
    let e = r.unwrap_err();
    assert!(
        format!("{e:?}").contains(reason),
        "unexpected diagnostic {e:?}"
    );
}

#[test]
fn a22_early_handoff_does_not_wait_for_task_exit() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 2048, 4096, Some(0)).unwrap();
    let a = r.spawn(0, &[grant(p, 0, 1024)], &[]).unwrap();
    r.store(a, p, &[1, 2]).unwrap();
    let ch = r.channel(a, 0, &[16]).unwrap();
    r.post(a, ch, vec![7], &[grant(p, 0, 1024)]).unwrap();
    let publication = r.events().len() - 1;
    reject(r.store(a, p, &[3]), "access permission");
    assert_eq!(r.take(0, ch).unwrap(), vec![7]);
    let receipt = r.events().len() - 1;
    assert!(r.happens_before(publication, receipt));
    r.store(0, p, &[9]).unwrap();
    // A remains active and performs an unrelated atomic instruction.
    let c = r.cell(a, 8, 12).unwrap();
    assert_eq!(r.atomic_read(a, c).unwrap(), 12);
    r.complete(a, vec![], vec![]).unwrap();
    r.join(0, a).unwrap();
    r.free(0, p).unwrap();
    r.exit_group().unwrap();
}

#[test]
fn a23_pending_device_blocks_exclusive_cpu_access() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 8, 0, Some(0)).unwrap();
    let t = r.submit(0, 41, Direction::In, p, 8).unwrap();
    let b = r.spawn(0, &[], &[]).unwrap();
    let ch = r.channel(0, b, &[]).unwrap();
    assert_eq!(r.blocking_tickets(p, 8).unwrap(), vec![t]);
    reject(
        r.post(0, ch, vec![], &[grant(p, 0, 8)]),
        "outstanding device grant",
    );
    reject(r.store(0, p, &[1]), "access permission");
    reject(r.finish(0, t), "pending grant");
    reject(r.free(0, p), "whole allocation recovery");
    r.device_complete(41, t, 0, 8, &[1; 8]).unwrap();
    // Completion does not itself assert cache visibility or return permission.
    reject(r.finish(0, t), "missing visibility");
    reject(r.load(0, p, 1), "access permission");
    r.synchronize(0, t).unwrap();
    assert_eq!(r.finish(0, t).unwrap(), (0, 8));
    r.store(0, p, &[2]).unwrap();
}

#[test]
fn a24_subrange_handoff_does_not_authorize_allocation_free() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 2048, 0, Some(0)).unwrap();
    let a = r.spawn(0, &[grant(p, 0, 2048)], &[]).unwrap();
    let b = r.spawn(a, &[grant(p, 1024, 2048)], &[]).unwrap();
    let ch = r.channel(a, 0, &[]).unwrap();
    r.post(a, ch, vec![], &[grant(p, 0, 1024)]).unwrap();
    r.take(0, ch).unwrap();
    r.store(0, p, &[1]).unwrap();
    reject(r.free(0, p), "whole allocation recovery");
    let suffix = Pointer { offset: 1024, ..p };
    r.store(b, suffix, &[2]).unwrap();
    r.complete(b, vec![], vec![grant(p, 1024, 2048)]).unwrap();
    reject(r.store(a, suffix, &[3]), "access permission");
    r.join(a, b).unwrap();
    r.complete(a, vec![], vec![grant(p, 1024, 2048)]).unwrap();
    r.join(0, a).unwrap();
    r.free(0, p).unwrap();
}

#[test]
fn a34_timeout_is_not_quiescence_and_partial_completion_leaves_suffix_invalid() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 16, 0, None).unwrap();
    let t = r.submit(0, 3, Direction::In, p, 16).unwrap();
    r.timeout(0, t).unwrap();
    reject(r.synchronize(0, t), "still pending");
    reject(r.finish(0, t), "pending grant");
    r.device_complete(3, t, 17, 4, &[4, 3, 2, 1]).unwrap();
    r.synchronize(0, t).unwrap();
    assert_eq!(r.finish(0, t).unwrap(), (17, 4));
    assert_eq!(r.load(0, p, 4).unwrap(), vec![4, 3, 2, 1]);
    reject(
        r.load(0, Pointer { offset: 4, ..p }, 1),
        "uninitialized read",
    );
    reject(r.finish(0, t), "consumed ticket");
}

#[test]
fn stale_ticket_and_wrong_device_do_not_complete_new_instance() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 4, 0, Some(0)).unwrap();
    let t = r.submit(0, 5, Direction::In, p, 4).unwrap();
    reject(r.device_complete(6, t, 0, 4, &[0; 4]), "mismatched");
    reject(r.device_complete(5, t, 0, 5, &[0; 5]), "mismatched");
    reject(r.device_complete(5, t, 0, 3, &[0; 2]), "match count");
    r.device_complete(5, t, 0, 4, &[1; 4]).unwrap();
    r.synchronize(0, t).unwrap();
    r.finish(0, t).unwrap();
    let fresh = r.submit(0, 5, Direction::In, p, 4).unwrap();
    assert_ne!(fresh, t);
    reject(
        r.device_complete(5, t, 0, 4, &[2; 4]),
        "repeated completion",
    );
    reject(r.finish(0, fresh), "pending grant");
    reject(r.device_complete(5, 999, 0, 0, &[]), "stale completion");
}

#[test]
fn outbound_requires_initialization_and_completion_never_writes() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 4, 0, None).unwrap();
    reject(r.submit(0, 1, Direction::Out, p, 4), "uninitialized read");
    r.store(0, p, &[8; 4]).unwrap();
    let t = r.submit(0, 1, Direction::Out, p, 4).unwrap();
    reject(r.device_complete(1, t, 0, 4, &[1; 4]), "direction");
    r.device_complete(1, t, 0, 2, &[]).unwrap();
    r.synchronize(0, t).unwrap();
    r.finish(0, t).unwrap();
    assert_eq!(r.load(0, p, 4).unwrap(), vec![8; 4]);
}

#[test]
fn cancellation_request_and_confirmation_are_separate_and_require_visibility() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 8, 0, None).unwrap();
    let t = r.submit(0, 12, Direction::In, p, 8).unwrap();
    reject(r.device_cancel(12, t, 19, 0, &[]), "not requested");
    r.request_cancel(0, t).unwrap();
    reject(r.finish(0, t), "pending grant");
    reject(r.store(0, p, &[1]), "access permission");
    reject(r.device_cancel(13, t, 19, 0, &[]), "mismatched");
    r.device_cancel(12, t, 19, 2, &[5, 6]).unwrap();
    reject(r.finish(0, t), "missing visibility");
    r.synchronize(0, t).unwrap();
    assert_eq!(r.finish(0, t).unwrap(), (19, 2));
    assert_eq!(r.load(0, p, 2).unwrap(), vec![5, 6]);
    reject(
        r.load(0, Pointer { offset: 2, ..p }, 1),
        "uninitialized read",
    );
    reject(r.device_cancel(12, t, 19, 0, &[]), "repeated completion");
}

#[test]
fn linear_channels_bind_instance_types_owner_and_rollback_partial_grant_moves() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 4, 0, Some(0)).unwrap();
    let a = r.spawn(0, &[], &[]).unwrap();
    let x = r.channel(0, a, &[8]).unwrap();
    let y = r.channel(0, a, &[8]).unwrap();
    reject(r.take(a, x), "disabled");
    reject(r.post(0, x, vec![256], &[]), "tuple type");
    let events = r.events().len();
    reject(
        r.post(0, x, vec![1], &[grant(p, 0, 4), grant(p, 0, 4)]),
        "insufficient share",
    );
    assert_eq!(r.events().len(), events);
    r.store(0, p, &[1]).unwrap();
    r.post(0, x, vec![2], &[grant(p, 0, 4)]).unwrap();
    reject(r.take(a, y), "disabled");
    reject(r.take(0, x), "wrong owner");
    reject(r.post(0, x, vec![3], &[]), "consumed");
    assert_eq!(r.take(a, x).unwrap(), vec![2]);
    reject(r.take(a, x), "consumed");
    r.store(a, p, &[5]).unwrap();
}

#[test]
fn task_group_requires_join_and_no_lost_resources_or_handles() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 8, 0, Some(0)).unwrap();
    let a = r.spawn(0, &[grant(p, 0, 8)], &[16]).unwrap();
    reject(r.join(0, a), "disabled");
    reject(r.exit_group(), "outstanding");
    reject(r.complete(a, vec![1], vec![]), "ordinary resource lost");
    reject(
        r.complete(a, vec![65536], vec![grant(p, 0, 8)]),
        "result tuple type",
    );
    let c = r.cell(0, 128, u128::MAX).unwrap();
    r.complete(a, vec![7], vec![grant(p, 0, 8)]).unwrap();
    reject(r.store(0, p, &[1]), "access permission");
    reject(r.atomic_read(a, c), "not active");
    assert_eq!(r.join(0, a).unwrap(), vec![7]);
    reject(r.join(0, a), "consumed");
    r.exit_group().unwrap();
    reject(r.atomic_read(0, c), "not active");
}

#[test]
fn endpoint_loss_at_task_exit_is_rejected() {
    let mut r = Runtime::default();
    let a = r.spawn(0, &[], &[]).unwrap();
    let c = r.channel(a, 0, &[]).unwrap();
    reject(r.complete(a, vec![], vec![]), "unconsumed group handle");
    r.post(a, c, vec![], &[]).unwrap();
    r.complete(a, vec![], vec![]).unwrap();
    r.join(0, a).unwrap();
    reject(r.exit_group(), "outstanding");
    r.take(0, c).unwrap();
    r.exit_group().unwrap();
}

#[test]
fn sc_atomics_read_latest_cas_acquires_even_on_failure_but_mints_no_grant() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 4, 0, Some(0)).unwrap();
    let a = r.spawn(0, &[], &[]).unwrap();
    let c = r.cell(0, 8, 0).unwrap();
    r.atomic_write(0, c, 10).unwrap();
    let write = r.events().len() - 1;
    assert_eq!(r.cas(a, c, 0, 2).unwrap(), (10, false));
    assert!(r.happens_before(write, r.events().len() - 1));
    reject(r.store(a, p, &[1]), "access permission");
    assert_eq!(r.cas(a, c, 10, 3).unwrap(), (10, true));
    let release = r.events().len() - 1;
    assert_eq!(r.atomic_read(0, c).unwrap(), 3);
    assert!(r.happens_before(release, r.events().len() - 1));
    let before = r.events().len();
    reject(r.atomic_write(0, c, 256), "out of range");
    assert_eq!(r.events().len(), before);
    assert!(
        r.events()
            .iter()
            .enumerate()
            .all(|(i, e)| e.tick == i as u64 + 1 && e.parents.iter().all(|p| *p < i))
    );
}

#[test]
fn subranges_fractional_rights_and_empty_boundary_grants() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 4, 0, Some(0)).unwrap();
    let half = Grant {
        share: Share::new(1, 1).unwrap(),
        ..grant(p, 0, 4)
    };
    let a = r.spawn(0, std::slice::from_ref(&half), &[]).unwrap();
    assert_eq!(r.load(a, p, 4).unwrap(), vec![0; 4]);
    reject(r.store(0, p, &[1]), "access permission");
    r.complete(a, vec![], vec![half]).unwrap();
    r.join(0, a).unwrap();
    r.store(0, p, &[2]).unwrap();
    let b = r.spawn(0, &[grant(p, 4, 4)], &[]).unwrap();
    r.complete(b, vec![], vec![]).unwrap();
    r.join(0, b).unwrap();
    r.free(0, p).unwrap();
    let q = r.allocate(0, 4, 0, Some(0)).unwrap();
    assert_ne!(p.allocation, q.allocation);
    reject(r.load(0, p, 1), "retired allocation");
}

#[test]
fn logical_effects_preserve_bytes_offsets_and_visibility_edges() {
    let mut r = Runtime::default();
    let p = r.allocate(0, 8, 0, None).unwrap();
    let q = Pointer { offset: 3, ..p };
    let t = r.submit(0, 10, Direction::In, q, 4).unwrap();
    let submit = r.events().len() - 1;
    r.device_complete(10, t, 2, 2, &[0x12, 0x34]).unwrap();
    let completion = r.events().len() - 1;
    let effect = r.events()[completion].memory.as_ref().unwrap();
    assert_eq!(
        (
            effect.allocation,
            effect.offset,
            effect.width,
            effect.bytes.as_slice()
        ),
        (p.allocation, 3, 2, &[0x12, 0x34][..])
    );
    r.synchronize(0, t).unwrap();
    let visibility = r.events().len() - 1;
    r.finish(0, t).unwrap();
    let finish = r.events().len() - 1;
    assert!(r.happens_before(submit, completion));
    assert!(r.happens_before(completion, visibility));
    assert!(r.happens_before(visibility, finish));
    assert_eq!(r.events()[finish].values, vec![2, 2]);
    assert_eq!(r.load(0, q, 2).unwrap(), vec![0x12, 0x34]);
}
