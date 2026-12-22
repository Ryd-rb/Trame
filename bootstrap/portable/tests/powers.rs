//! Producer self-checks only. Independent replay lives in the refinement
//! checker. No test result here can authorize a candidate.
#![forbid(unsafe_code)]
use trame_portable::{
    Event, Fault, Frame, Observation, Run, Slot, Stop, Workspace,
    power::{Strength, WORDS},
};
use trame_vm::{Program, State};

struct Driver {
    stack: Vec<Frame>,
    slots: Vec<Slot>,
    transfer: Vec<Slot>,
    pass: Strength,
    bytes: [u8; 264],
    marks: [u8; 33],
}
impl Driver {
    fn new() -> Self {
        Self {
            stack: vec![Frame::default(); 64],
            slots: vec![Slot::default(); 4096],
            transfer: vec![Slot::default(); 256],
            pass: Strength::checked(WORDS).unwrap(),
            bytes: [0xa5; 264],
            marks: [0xff; 33],
        }
    }
    fn run(
        &mut self,
        src: &str,
        cap: usize,
        budget: u64,
        mut visit: impl FnMut(Event<'_>),
    ) -> Result<Run, Stop> {
        self.bytes.fill(0xa5);
        self.marks.fill(0xff);
        let mut ticks = 0;
        let result = self.pass.propose(
            src.as_bytes(),
            &mut self.bytes[..cap],
            &mut self.marks[..cap.div_ceil(8)],
            Workspace {
                frames: &mut self.stack,
                registers: &mut self.slots,
                transfer: &mut self.transfer,
            },
            budget,
            |e| {
                ticks += 1;
                assert_eq!(e.tick, ticks);
                visit(e);
            },
        );
        assert_eq!(
            ticks,
            result
                .as_ref()
                .map(|r| r.ticks)
                .unwrap_or_else(|e| e.completed)
        );
        result
    }
    fn candidate(&mut self, src: &str) -> Program {
        let r = self.run(src, 264, 250_000, |_| {}).unwrap();
        assert_eq!(r.status, 0, "{src} {r:?}");
        let n = r.value as usize;
        assert!(self.bytes[n..].iter().all(|&b| b == 0xa5));
        for j in 0..264 {
            assert_eq!(self.marks[j / 8] & (1 << (j % 8)) != 0, j < n);
        }
        Program::from_image(&self.bytes[..n]).unwrap()
    }
    fn same(&mut self, before: &str, after: &str, inputs: impl IntoIterator<Item = u16>) {
        let original = Program::from_source(before.as_bytes()).unwrap();
        let candidate = self.candidate(before);
        let expected = Program::from_source(after.as_bytes()).unwrap();
        assert_eq!(
            candidate.instructions(),
            expected.instructions(),
            "{before}"
        );
        for k in inputs {
            let mut a = State::new(k);
            let mut b = State::new(k);
            while a.result().is_none() {
                assert_eq!(
                    original.step(&mut a).unwrap(),
                    candidate.step(&mut b).unwrap()
                );
                assert_eq!(a, b, "input {k} on {before}");
            }
        }
    }
}

#[test]
fn every_power_both_orders_and_aliases() {
    let mut d = Driver::new();
    for shift in 0..16 {
        let n = 1u32 << shift;
        for (dst, left, right) in [(0, 0, 15), (15, 15, 0), (7, 0, 15), (7, 15, 0)] {
            let rewrite = if shift == 0 {
                format!("mov {dst} 0")
            } else {
                format!("shl {dst} 0 {shift}")
            };
            let source = format!("!u1\nconst 15 {n}\nmulw {dst} {left} {right}\nret {dst} 0 15");
            let expected = format!("!u1\nconst 15 {n}\n{rewrite}\nret {dst} 0 15");
            d.same(
                &source,
                &expected,
                [0, 1, 2, 7, 8191, 8192, 32767, 32768, 65534, 65535],
            );
        }
    }
}

#[test]
fn zero_product_moves_and_derived_powers() {
    let mut d = Driver::new();
    for (before, after) in [
        ("mulw 0 0 14", "const 0 0"),
        ("const 9 0\nmulw 9 9 0", "const 9 0\nconst 9 0"),
        (
            "const 1 4\nmov 5 1\nmulw 9 5 0",
            "const 1 4\nmov 5 1\nshl 9 0 2",
        ),
        (
            "const 9 8\nmulw 9 9 9\nmulw 9 0 9",
            "const 9 8\nshl 9 9 3\nshl 9 0 6",
        ),
        (
            "const 1 32768\nconst 9 2\nmulw 9 1 9\nmulw 9 9 0",
            "const 1 32768\nconst 9 2\nshl 9 1 1\nconst 9 0",
        ),
    ] {
        let full = |s: &str| format!("!u1\n{s}\nret 9 0 1\n");
        d.same(&full(before), &full(after), 0..=u16::MAX);
    }
}

#[test]
fn overwrite_unknown_inputs_and_branch_bypass_forbid_guesses() {
    let mut d = Driver::new();
    for body in [
        "const 1 0\nmov 1 0\nmulw 0 1 0",
        "const 1 8\naddw 1 0 1\nmulw 0 1 0",
        "const 1 12\nmulw 0 1 0",
        "const 1 65535\nmulw 0 0 1",
        "br0 0 2\nconst 1 8\nmulw 0 1 0",
        "const 1 2\njmp 3\nconst 1 8\nmulw 0 1 0",
        "const 1 2\nret 0 0 0\nmulw 0 1 0",
    ] {
        let src = format!("!u1\n{body}\nret 0 1 2\n");
        d.same(&src, &src, [0, 1, 2, 3, 7, 8, 15, 16, 32768, 65535]);
    }
    let join = "!u1\nconst 1 2\nmulw 2 1 0\nconst 3 8191\nule 4 0 3\nbr0 4 6\nconst 1 8\nmulw 0 0 1\nret 2 0 1\n";
    d.same(join, &join.replace("mulw 2 1 0", "shl 2 0 1"), 0..=u16::MAX);
    let far = format!("!u1\nbr0 0 63\n{}ret 0 1 2", "mov 1 1\n".repeat(62));
    d.same(&far, &far, [0, 1, 65535]);
}

#[test]
fn limits_and_rejected_inputs_do_not_publish_a_proposal() {
    let mut d = Driver::new();
    for i in [0, 1, 8, WORDS.len() / 2, WORDS.len() - 1] {
        let mut raw = WORDS.to_vec();
        raw[i] ^= 1;
        assert!(matches!(Strength::checked(&raw), Err(Fault::Image)));
    }
    assert!(matches!(Strength::checked(&WORDS[8..]), Err(Fault::Image)));
    for cap in 0..=20 {
        let tiny = d.run("!u1\nret 0 0 0", cap, 250_000, |_| {}).unwrap();
        assert_eq!(
            (tiny.status, tiny.value),
            (if cap < 12 { 8 } else { 0 }, 12)
        );
    }
    let late = d
        .run("!u1\nret 0 0 0\njmp 0", 264, 250_000, |e| {
            assert!(!e.function.starts_with("power_"))
        })
        .unwrap();
    assert_eq!((late.status, late.value), (6, 1));
    let src = "!u1\nconst 1 2\nmulw 2 0 1\nret 2 0 1";
    let mut writes = Vec::new();
    let mut first_pass = 0;
    let r = d
        .run(src, 20, 250_000, |e| {
            if first_pass == 0 && e.function == "power_targets" {
                first_pass = e.tick
            }
            if let Observation::Store(_, at, size, _) = e.observed {
                writes.push((e.tick, at, size))
            }
        })
        .unwrap();
    assert_eq!(r.status, 0);
    assert_eq!(writes.len(), 5);
    assert!(first_pass > writes[3].0 && first_pass < writes[4].0);
    let (last, offset, width) = writes[4];
    assert_eq!((offset, width), (12, 4));
    let before = 12u32 | 2 << 8 | 1 << 24;
    let after = 11u32 | 2 << 8 | 1 << 24;
    for cut in (first_pass - 1)..r.ticks {
        let stop = d.run(src, 20, cut, |_| {}).unwrap_err();
        assert_eq!((stop.fault, stop.completed), (Fault::Limit, cut));
        assert_eq!(
            d.bytes[12..16],
            if cut < last { before } else { after }.to_le_bytes()
        );
        assert_eq!(&d.marks[..3], &[255, 255, 15]);
    }
    assert_eq!(d.run(src, 20, r.ticks, |_| {}).unwrap(), r);
}
