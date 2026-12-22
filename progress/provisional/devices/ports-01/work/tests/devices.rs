use std::collections::{BTreeMap, BTreeSet};
use trame_devices_provisional::{
    SOURCE, checker, contracts,
    evaluator::{self, Data},
    ir::Module,
    model::{Buffer, Event, FaultModel, Host, Port, Prediction, Row, energy},
};
fn n(t: &str, v: u128) -> Data {
    Data::integer(t, v)
}
fn r(d: &str, p: &str, w: u16, v: u128) -> Port {
    Port::new(d, p, false, w, v)
}
fn w(d: &str, p: &str, width: u16, v: u128) -> Port {
    Port::new(d, p, true, width, v)
}
fn replay(
    function: &str,
    args: Vec<Data>,
    grants: &[&str],
    ports: Vec<Port>,
    expected: Vec<Data>,
) -> evaluator::Run {
    let mut h = Host::new(grants, ports.clone());
    let result = evaluator::run(SOURCE, function, args, &mut h, 10000).unwrap();
    assert_eq!(result.output, expected);
    assert!(h.script_done());
    checker::check(&h.normal, &ports, grants, BTreeMap::new()).unwrap();
    result
}
#[test]
fn compact_source_and_every_declaration_are_typed() {
    let m = Module::decode(SOURCE).unwrap();
    m.validate(&contracts()).unwrap();
    assert!(Module::decode(br#"{\"format\":\"trame.systems/1\"}"#).is_err());
    for (from, to) in [
        ("[io_write uart tx]", "[io_read uart tx]"),
        ("[io_read gpio input]", "[io_read gpio output]"),
        ("[byte u8]", "[byte u16]"),
    ] {
        let damaged = String::from_utf8(SOURCE.to_vec())
            .unwrap()
            .replacen(from, to, 1);
        let m = Module::decode(damaged.as_bytes()).unwrap();
        assert!(m.validate(&contracts()).is_err());
    }
    let lost = String::from_utf8(SOURCE.to_vec())
        .unwrap()
        .replace("[finish dma] [ticket]", "[finish dma] []");
    assert!(
        Module::decode(lost.as_bytes())
            .unwrap()
            .validate(&contracts())
            .is_err()
    );
}
#[test]
fn altered_source_logic_and_forged_bootstrap_values_fail() {
    let damaged = String::from_utf8(SOURCE.to_vec()).unwrap().replace(
        "[mask [[value u16]] [and] [raw [u16 '4095']]]",
        "[mask [[value u16]] [and] [raw [u16 '65535']]]",
    );
    assert_ne!(damaged.as_bytes(), SOURCE);
    let mut h = Host::new(
        &["adc"],
        vec![
            w("adc", "channel", 8, 0),
            w("adc", "control", 8, 1),
            r("adc", "status", 8, 1),
            r("adc", "sample", 16, 0xfa55),
        ],
    );
    let output = evaluator::run(
        damaged.as_bytes(),
        "adc_sample",
        vec![n("u8", 0)],
        &mut h,
        100,
    )
    .unwrap()
    .output;
    assert_ne!(output, vec![n("u16", 0), n("u16", 0xa55)]);
    let invalid = Data::Integer(
        trame_devices_provisional::ir::arithmetic::Int::parse("u32").unwrap(),
        num_bigint::BigInt::from(1u64 << 40),
    );
    assert!(
        evaluator::run(
            SOURCE,
            "gpio_update",
            vec![invalid, n("u32", 0)],
            &mut Host::new(&[], vec![]),
            100
        )
        .is_err()
    );
}
#[test]
fn gpio_mask_preserves_unselected_bits_and_ticks() {
    for mask in [0u32, 1, 128, 0xffff_0000, u32::MAX] {
        for value in [0u32, 1, 0xa5a5_5a5a, u32::MAX] {
            let old = 0x5a5a_a5a5u32;
            let next = (old & !mask) | (value & mask);
            let report = replay(
                "gpio_update",
                vec![n("u32", mask.into()), n("u32", value.into())],
                &["gpio"],
                vec![
                    r("gpio", "input", 32, old.into()),
                    w("gpio", "output", 32, next.into()),
                ],
                vec![n("u32", next.into())],
            );
            assert_eq!(report.ticks, 7);
        }
    }
}
#[test]
fn uart_bounded_polling_success_and_timeout_have_distinct_effects() {
    for byte in 0..=255 {
        replay(
            "uart_send",
            vec![n("u8", byte), n("u32", 2)],
            &["uart"],
            vec![
                r("uart", "status", 8, 0),
                r("uart", "status", 8, 1),
                w("uart", "tx", 8, byte),
            ],
            vec![n("u16", 0)],
        );
    }
    replay(
        "uart_send",
        vec![n("u8", 42), n("u32", 2)],
        &["uart"],
        vec![r("uart", "status", 8, 0), r("uart", "status", 8, 0)],
        vec![n("u16", 1)],
    );
    replay(
        "uart_send",
        vec![n("u8", 42), n("u32", 0)],
        &[],
        vec![],
        vec![n("u16", 1)],
    );
}
#[test]
fn timer_wrap_and_spi_ready_busy() {
    replay(
        "timer_elapsed",
        vec![n("u64", u64::MAX.into())],
        &["timer"],
        vec![r("timer", "counter", 64, 2)],
        vec![n("u64", 3)],
    );
    replay(
        "spi_exchange",
        vec![n("u8", 0xa5)],
        &["spi"],
        vec![
            w("spi", "tx", 8, 0xa5),
            r("spi", "status", 8, 1),
            r("spi", "rx", 8, 0x5a),
        ],
        vec![n("u16", 0), n("u8", 0x5a)],
    );
    replay(
        "spi_exchange",
        vec![n("u8", 0xa5)],
        &["spi"],
        vec![w("spi", "tx", 8, 0xa5), r("spi", "status", 8, 0)],
        vec![n("u16", 1), n("u8", 0)],
    );
}
#[test]
fn i2c_address_ack_nack_and_stop_order() {
    for address in [0u128, 1, 127] {
        for ack in [0, 1] {
            replay(
                "i2c_write",
                vec![n("u8", address), n("u8", 0xaa)],
                &["i2c"],
                vec![
                    w("i2c", "control", 8, 1),
                    w("i2c", "address", 8, address * 2),
                    w("i2c", "tx", 8, 0xaa),
                    r("i2c", "status", 8, ack),
                    w("i2c", "control", 8, 2),
                ],
                vec![n("u16", if ack == 1 { 0 } else { 2 })],
            );
        }
    }
    for address in [128, 255] {
        replay(
            "i2c_write",
            vec![n("u8", address), n("u8", 0)],
            &[],
            vec![],
            vec![n("u16", 1)],
        );
    }
}
#[test]
fn adc_valid_channel_busy_and_twelve_bit_sample() {
    for channel in [0, 15] {
        replay(
            "adc_sample",
            vec![n("u8", channel)],
            &["adc"],
            vec![
                w("adc", "channel", 8, channel),
                w("adc", "control", 8, 1),
                r("adc", "status", 8, 1),
                r("adc", "sample", 16, 0xfa55),
            ],
            vec![n("u16", 0), n("u16", 0xa55)],
        );
    }
    replay(
        "adc_sample",
        vec![n("u8", 3)],
        &["adc"],
        vec![
            w("adc", "channel", 8, 3),
            w("adc", "control", 8, 1),
            r("adc", "status", 8, 0),
        ],
        vec![n("u16", 2), n("u16", 0)],
    );
    for channel in [16, 255] {
        replay(
            "adc_sample",
            vec![n("u8", channel)],
            &[],
            vec![],
            vec![n("u16", 1), n("u16", 0)],
        );
    }
}
#[test]
fn grant_width_direction_order_and_budget_are_enforced() {
    let script = vec![r("gpio", "input", 32, 1), w("gpio", "output", 32, 1)];
    assert!(
        evaluator::run(
            SOURCE,
            "gpio_update",
            vec![n("u32", 0), n("u32", 0)],
            &mut Host::new(&[], script.clone()),
            100
        )
        .is_err()
    );
    let mut h = Host::new(&["gpio"], script.clone());
    assert!(h.port("gpio", "input", false, 16, None, 1).is_err());
    assert!(h.port("gpio", "input", true, 32, Some(1), 1).is_err());
    assert!(h.port("gpio", "output", true, 32, Some(1), 1).is_err());
    assert!(h.normal.is_empty());
    assert!(
        evaluator::run(
            SOURCE,
            "gpio_update",
            vec![n("u8", 0), n("u32", 0)],
            &mut h,
            100
        )
        .is_err()
    );
    assert!(
        evaluator::run(
            SOURCE,
            "gpio_update",
            vec![n("u32", 0), n("u32", 0)],
            &mut h,
            0
        )
        .unwrap_err()
        .contains("unresolved")
    );
    let rows = vec![
        Row {
            tick: 1,
            event: Event::Port(script[1].clone()),
        },
        Row {
            tick: 2,
            event: Event::Port(script[0].clone()),
        },
    ];
    assert!(checker::check(&rows, &script, &["gpio"], BTreeMap::new()).is_err());
}
fn buffer() -> BTreeMap<u64, Buffer> {
    BTreeMap::from([(
        7,
        Buffer {
            bytes: vec![0; 4],
            initialized: vec![false; 4],
        },
    )])
}
fn host() -> Host {
    let mut h = Host::new(&["dma"], vec![]);
    h.buffer(7, vec![0; 4], vec![false; 4]).unwrap();
    h
}
#[test]
fn dma_source_partial_completion_updates_only_written_prefix() {
    let mut h = host();
    h.external.extend([
        Event::Complete {
            id: 1,
            status: 3,
            bytes: vec![10, 20],
            count: 2,
        },
        Event::Visible(1),
    ]);
    let result = evaluator::run(
        SOURCE,
        "dma_receive",
        vec![Data::Pointer(7, 0), n("u64", 4)],
        &mut h,
        100,
    )
    .unwrap();
    assert_eq!(result.output, vec![n("u16", 3), n("u64", 2)]);
    assert_eq!(result.ticks, 5);
    assert_eq!(h.cpu_read(7, 0, 2).unwrap(), [10, 20]);
    assert!(h.cpu_read(7, 2, 2).is_err());
    let checked = checker::check(&h.normal, &[], &["dma"], buffer()).unwrap();
    assert_eq!(checked.outstanding, 0);
    assert_eq!(checked.buffers[&7].initialized, [true, true, false, false]);
    assert!(h.finish(1, 6).is_err());
}
#[test]
fn a23_a34_timeout_never_recovers_device_loan() {
    let mut h = host();
    let id = h.submit(7, 0, 4, true, 1).unwrap();
    h.transition(Event::Timeout(id), 2).unwrap();
    assert!(h.handoff(7, 0, 4).is_err());
    assert!(h.finish(id, 3).is_err());
    h.transition(
        Event::Complete {
            id,
            status: 0,
            bytes: vec![1, 2, 3, 4],
            count: 4,
        },
        3,
    )
    .unwrap();
    assert!(h.cpu_read(7, 0, 4).is_err());
    assert!(h.finish(id, 4).is_err());
    h.transition(Event::Visible(id), 4).unwrap();
    assert!(h.cpu_read(7, 0, 4).is_err());
    h.finish(id, 5).unwrap();
    h.handoff(7, 0, 4).unwrap();
    checker::check(&h.normal, &[], &["dma"], buffer()).unwrap();
    let mut damaged = h.normal.clone();
    damaged.retain(|row| !matches!(row.event, Event::Visible(_)));
    assert!(checker::check(&damaged, &[], &["dma"], buffer()).is_err());
    let mut damaged = h.normal.clone();
    damaged.retain(|row| !matches!(row.event, Event::Complete { .. }));
    assert!(checker::check(&damaged, &[], &["dma"], buffer()).is_err());
}
#[test]
fn cancellation_requires_confirmation_and_visibility_and_initializes_nothing() {
    let mut h = host();
    let id = h.submit(7, 0, 4, true, 1).unwrap();
    assert!(h.transition(Event::Cancelled(id), 2).is_err());
    h.transition(Event::CancelRequest(id), 2).unwrap();
    assert!(h.finish(id, 3).is_err());
    h.transition(Event::Cancelled(id), 3).unwrap();
    assert!(h.finish(id, 4).is_err());
    h.transition(Event::Visible(id), 4).unwrap();
    assert_eq!(h.finish(id, 5).unwrap(), (2, 0));
    assert!(h.cpu_read(7, 0, 1).is_err());
    let checked = checker::check(&h.normal, &[], &["dma"], buffer()).unwrap();
    assert_eq!(checked.buffers[&7].initialized, [false; 4]);
    assert!(
        h.transition(
            Event::Complete {
                id,
                status: 0,
                bytes: vec![1],
                count: 1
            },
            6
        )
        .is_err()
    );
}
#[test]
fn dma_aliases_disjoint_ranges_bounds_stale_tickets_and_outbound_initialization() {
    let mut h = host();
    assert!(h.submit(7, 0, 4, false, 1).is_err());
    assert!(h.submit(7, usize::MAX, 1, true, 1).is_err());
    let a = h.submit(7, 0, 2, true, 1).unwrap();
    let b = h.submit(7, 2, 2, true, 2).unwrap();
    assert_ne!(a, b);
    assert!(h.submit(7, 1, 1, true, 3).is_err());
    assert!(h.transition(Event::Visible(a), 3).is_err());
    assert!(
        h.transition(
            Event::Complete {
                id: a,
                status: 0,
                bytes: vec![1; 3],
                count: 3
            },
            3
        )
        .is_err()
    );
    assert!(
        h.transition(
            Event::Complete {
                id: 77,
                status: 0,
                bytes: vec![],
                count: 0
            },
            3
        )
        .is_err()
    );
    h.transition(
        Event::Complete {
            id: a,
            status: 0,
            bytes: vec![1; 2],
            count: 2,
        },
        3,
    )
    .unwrap();
    h.transition(Event::Visible(a), 4).unwrap();
    h.finish(a, 5).unwrap();
    assert_eq!(h.cpu_read(7, 0, 2).unwrap(), [1, 1]);
    assert!(h.cpu_read(7, 2, 2).is_err());
    let checked = checker::check(&h.normal, &[], &["dma"], buffer()).unwrap();
    assert_eq!(checked.outstanding, 1);
    let mut out = Host::new(&["dma"], vec![]);
    out.buffer(7, vec![1; 4], vec![true; 4]).unwrap();
    out.external.extend([
        Event::Complete {
            id: 1,
            status: 0,
            bytes: vec![],
            count: 4,
        },
        Event::Visible(1),
    ]);
    assert_eq!(
        evaluator::run(
            SOURCE,
            "dma_send",
            vec![Data::Pointer(7, 0), n("u64", 4)],
            &mut out,
            100
        )
        .unwrap()
        .output,
        vec![n("u16", 0), n("u64", 4)]
    );
    checker::check(
        &out.normal,
        &[],
        &["dma"],
        BTreeMap::from([(
            7,
            Buffer {
                bytes: vec![1; 4],
                initialized: vec![true; 4],
            },
        )]),
    )
    .unwrap();
}
#[test]
fn a12_real_bit_flip_changes_ordinary_control_flow_a13_model_reuse_rejected() {
    checker::alarm_coverage(&[("gpio.input".into(), 7)]).unwrap();
    assert_eq!(
        checker::alarm_coverage(&[]).unwrap_err(),
        "coverage.unreachable-alarm-remove-branch"
    );
    replay(
        "alarm",
        vec![],
        &["gpio"],
        vec![r("gpio", "input", 32, 0)],
        vec![Data::Bool(false)],
    );
    let old = FaultModel {
        revision: "faults/1".into(),
        allowed: BTreeSet::from([("gpio.input".into(), 7)]),
    };
    let mut h = Host::new(&["gpio"], vec![r("gpio", "input", 32, 0)]);
    old.inject(&mut h, "gpio.input", 7, 1).unwrap();
    let report = evaluator::run(SOURCE, "alarm", vec![], &mut h, 100).unwrap();
    assert_eq!(report.output, vec![Data::Bool(true)]);
    assert!(report.sites.contains(&"alarm_exit".into()));
    assert!(!report.sites.contains(&"normal_exit".into()));
    assert_eq!(h.faults.len(), 1);
    assert_eq!(report.ticks, 6);
    checker::check_fault(
        &h.faults[0],
        "faults/1",
        &[("gpio.input".into(), 7)],
        &h.normal[0],
    )
    .unwrap();
    assert!(checker::check_fault(&h.faults[0], "faults/2", &[], &h.normal[0]).is_err());
    let mut altered = h.normal[0].clone();
    if let Event::Port(p) = &mut altered.event {
        p.value = 0;
    }
    assert!(
        checker::check_fault(
            &h.faults[0],
            "faults/1",
            &[("gpio.input".into(), 7)],
            &altered
        )
        .is_err()
    );
    assert!(
        !h.normal
            .iter()
            .any(|r| matches!(r.event, Event::Fault { .. }))
    );
    checker::check(
        &h.normal,
        &[r("gpio", "input", 32, 128)],
        &["gpio"],
        BTreeMap::new(),
    )
    .unwrap();
    let new = FaultModel {
        revision: "faults/2".into(),
        allowed: BTreeSet::new(),
    };
    assert!(
        new.inject(
            &mut Host::new(&["gpio"], vec![r("gpio", "input", 32, 0)]),
            "gpio.input",
            7,
            1
        )
        .is_err()
    );
    // Exhaustive permitted one-bit read-state domain: only bit 7 can enable alarm.
    for bit in 0..32 {
        let value = 1u128 << bit;
        let report = replay(
            "alarm",
            vec![],
            &["gpio"],
            vec![r("gpio", "input", 32, value)],
            vec![Data::Bool(bit == 7)],
        );
        assert_eq!(report.ticks, 5);
    }
}
#[test]
fn a39_missing_calibration_withholds_physical_prediction() {
    assert_eq!(energy(85, Some((0, 60, 10, 2))), Prediction::OutOfRange);
    assert_eq!(energy(20, None), Prediction::Unavailable);
    assert_eq!(
        energy(20, Some((0, 60, 10, 2))),
        Prediction::Bounded {
            microjoules: 10,
            uncertainty: 2
        }
    );
    // Logical operations remain independently replayable.
    replay(
        "timer_elapsed",
        vec![n("u64", 0)],
        &["timer"],
        vec![r("timer", "counter", 64, 2)],
        vec![n("u64", 2)],
    );
}
