//! Match completed observations and the entire disposable storage against
//! the native seed, including both near-complete and early interruptions.
#![forbid(unsafe_code)]
use trame_bootstrap::{Bootstrap, IMAGE_CAPACITY};
use trame_code_seed as seed;
use trame_native_bootstrap as native;
use trame_portable::{
    Buffers, Event, Fault, Frame, Observation, Program, Slot, WORDS, Workspace, difference,
};
use trame_systems_ir_provisional::machine::Effect;

const TINY: &[u8] = b"!s1 (name M entry f decls [[fn f [] [] c [[b [] [] [r ret []]]]]])";
const LIMIT: u64 = 500_000;
#[derive(Clone)]
struct Data {
    w: Vec<u8>,
    wm: Vec<u8>,
    output: Vec<u8>,
    marks: Vec<u8>,
}
impl Data {
    fn new(scratch: usize, len: usize) -> Self {
        Self {
            w: vec![0xa5; scratch],
            wm: vec![0xff; scratch.div_ceil(8)],
            output: vec![0xa5; len],
            marks: vec![0xff; len.div_ceil(8)],
        }
    }
    fn lend(&mut self) -> Buffers<'_> {
        Buffers {
            scratch: &mut self.w,
            scratch_marks: &mut self.wm,
            output: &mut self.output,
            output_marks: &mut self.marks,
        }
    }
    fn same(&self, next: &Self) {
        for (a, b) in [
            (&self.w, &next.w),
            (&self.wm, &next.wm),
            (&self.output, &next.output),
            (&self.marks, &next.marks),
        ] {
            assert_eq!(difference(a, b), None)
        }
    }
}
struct Work {
    f: [Frame; 32],
    local: Vec<Slot>,
    tmp: [Slot; 64],
}
impl Work {
    fn new() -> Self {
        Self {
            f: [Frame::default(); 32],
            local: vec![Slot::default(); 2048],
            tmp: [Slot::default(); 64],
        }
    }
    fn lend(&mut self) -> Workspace<'_> {
        Workspace {
            frames: &mut self.f,
            registers: &mut self.local,
            transfer: &mut self.tmp,
        }
    }
}

fn same_event(e: Event<'_>, site: &seed::Site) {
    use seed::Observed as O;
    assert_eq!(
        (e.function, e.site),
        (site.function, site.site),
        "tick {}",
        e.tick
    );
    let obs = match site.observed {
        O::Step => Observation::Step,
        O::Branch(v) => Observation::Branch(v),
        O::Load(a, b, c, d) => Observation::Load(a, b, c, d),
        O::Store(a, b, c, d) => Observation::Store(a, b, c, d),
    };
    assert_eq!(e.observed, obs, "tick {}", e.tick)
}

#[test]
fn seed_and_portable_emission_match_prefixes_and_boundaries() {
    let guest = Program::installed().unwrap();
    let mut work = Work::new();
    for (words, cap, code) in [
        (0, 80, 15),
        (512, 0, 63),
        (512, 79, 63),
        (512, 80, 0),
        (512, 83, 0),
    ] {
        let mut original = Data::new(8 * words + 3, cap);
        let b = original.lend();
        let (s, n, t, events) = seed::emit::<true>(
            TINY,
            seed::StorageLoan {
                scratch: b.scratch,
                scratch_marks: b.scratch_marks,
                output: b.output,
                output_marks: b.output_marks,
            },
            LIMIT,
        )
        .unwrap();
        assert_eq!(s, code);
        assert_eq!(events.len() as u64, t);
        if code != 15 {
            assert_eq!(n, 10)
        }
        if code == 0 {
            let expected = [u64::from_le_bytes(*b"TCODE01\0"), 0, 1, 0, 0, 2, 0, 3, 0, 0];
            assert_eq!(
                original.output[..80],
                expected
                    .into_iter()
                    .flat_map(u64::to_le_bytes)
                    .collect::<Vec<_>>()
            );
        }
        for budget in [0, 1, t / 3, t / 2, t - 1, t] {
            let mut reference = Data::new(8 * words + 3, cap);
            let mut actual = reference.clone();
            let b = reference.lend();
            let seed_result = seed::emit::<false>(
                TINY,
                seed::StorageLoan {
                    scratch: b.scratch,
                    scratch_marks: b.scratch_marks,
                    output: b.output,
                    output_marks: b.output_marks,
                },
                budget,
            );
            let mut delivered = 0;
            let result = guest.emit(TINY, actual.lend(), work.lend(), budget, |e| {
                same_event(e, &events[delivered]);
                delivered += 1;
                assert_eq!(e.tick, delivered as u64);
            });
            assert_eq!(delivered as u64, budget);
            if budget < t {
                assert_eq!(seed_result.unwrap_err(), seed::Fault::Limit);
                let error = result.unwrap_err();
                assert_eq!((error.fault, error.completed), (Fault::Limit, budget));
                assert!(error.word.is_some());
            } else {
                let stored = seed_result.unwrap();
                assert_eq!((stored.0, stored.1, stored.2), (s, n, t));
                let r = result.unwrap();
                assert_eq!((r.status, r.value, r.ticks), (s, n, t));
                actual.same(&original);
            }
            actual.same(&reference)
        }
    }
}

#[test]
fn linker_observations_and_capacity_diagnostics() {
    let guest = Program::installed().unwrap();
    let mut work = Work::new();
    let length = (TINY.len() as u64).to_le_bytes();
    for cap in [TINY.len() - 1, TINY.len()] {
        let mut original = Data::new(4096, cap);
        let mut other = original.clone();
        let b = original.lend();
        let r = native::link_modules::<true>(
            TINY,
            &length,
            native::LinkStorage {
                scratch: b.scratch,
                scratch_marks: b.scratch_marks,
                output: b.output,
                output_marks: b.output_marks,
            },
            LIMIT,
        )
        .unwrap();
        let mut count = 0;
        let new = guest
            .link(TINY, &length, other.lend(), work.lend(), r.ticks, |e| {
                use native::Observed as O;
                let previous = &r.trace[count];
                assert_eq!((e.function, e.site), (previous.function, previous.site));
                assert_eq!(
                    e.observed,
                    match previous.observed {
                        O::Step => Observation::Step,
                        O::Branch(v) => Observation::Branch(v),
                        O::Load(a, b, c, d) => Observation::Load(a, b, c, d),
                        O::Store(a, b, c, d) => Observation::Store(a, b, c, d),
                    }
                );
                count += 1;
            })
            .unwrap();
        assert_eq!(count as u64, r.ticks);
        assert_eq!(
            (new.status, new.value, new.part, new.ticks),
            (r.status, r.value, Some(r.part), r.ticks)
        );
        other.same(&original)
    }
}
#[test]
fn um16_matches_the_typed_source_model_at_each_completed_site() {
    let guest = Program::installed().unwrap();
    let mut work = Work::new();
    let bootstrap = Bootstrap::installed().unwrap();
    for src in [
        &include_bytes!("../../../examples/split.trame")[..],
        b"!u1\nret 0 0 0\njmp 0",
        b"!u1\r\nconst 0 65535\r\nret 0 1 2\r\n",
        b"!u1\nmov 0",
        b"!u1\nRET 0 0 0",
        b"bad",
    ] {
        for len in (0..=12).chain([IMAGE_CAPACITY]) {
            let model = bootstrap.execute(src, len, 250_000).unwrap();
            let mut out = vec![0xa5; len];
            let mut marks = vec![0xff; len.div_ceil(8)];
            let mut count = 0;
            let bits = |raw: &[u8]| {
                let mut b = [0; 16];
                b[..raw.len()].copy_from_slice(raw);
                u128::from_le_bytes(b)
            };
            let actual = guest
                .encode(src, &mut out, &mut marks, work.lend(), 250_000, |event| {
                    let step = &model.trace()[count];
                    assert_eq!(
                        (event.function, event.site),
                        (step.function.as_str(), step.site.as_str())
                    );
                    let observation = match &step.effect {
                        Effect::Branch(t) => Observation::Branch(*t),
                        Effect::Store(p, v) => Observation::Store(
                            p.allocation as usize - 1,
                            p.offset,
                            v.len(),
                            bits(v),
                        ),
                        Effect::Load(p, v) => {
                            Observation::Load(p.allocation as usize - 1, p.offset, v.len(), bits(v))
                        }
                        Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => {
                            Observation::Step
                        }
                        _ => panic!("uninstalled service"),
                    };
                    assert_eq!(event.observed, observation);
                    count += 1;
                })
                .unwrap();
            assert_eq!(count, model.trace().len());
            assert_eq!(actual.ticks, count as u64);
            let pair = model.result(0).expect("encoder");
            let scalar = |d: &trame_systems_ir_provisional::machine::Data| match d {
                trame_systems_ir_provisional::machine::Data::Int(_, v) => u64::try_from(v).unwrap(),
                _ => panic!("scalar"),
            };
            assert_eq!(
                (actual.status as u64, actual.value),
                (scalar(&pair[0]), scalar(&pair[1]))
            );
            assert_eq!(out, &model.allocation(2).unwrap().bytes()[..len]);
            if len < 8 {
                assert!(marks.iter().all(|b| *b == 0));
            }
        }
    }
}

#[test]
fn storage_limit_and_code_changes_are_never_success() {
    let guest = Program::installed().unwrap();
    let mut raw = WORDS.to_vec();
    for i in [0, 8, raw.len() / 2, raw.len() - 1] {
        raw[i] ^= 1;
        assert!(matches!(Program::checked(&raw), Err(Fault::Image)));
        assert_eq!(difference(WORDS, &raw).unwrap().byte, i);
        raw[i] ^= 1;
    }
    assert!(matches!(
        Program::checked(&raw[..raw.len() - 1]),
        Err(Fault::Image)
    ));
    raw.extend_from_slice(&0u64.to_le_bytes());
    assert!(matches!(Program::checked(&raw), Err(Fault::Image)));
    let mut work = Work::new();
    for field in 0..3 {
        let mut loan = work.lend();
        match field {
            0 => loan.frames = &mut [],
            1 => loan.transfer = &mut [],
            _ => loan.registers = &mut [],
        }
        let err = guest
            .encode(
                b"!u1\nret 0 0 0",
                &mut [0; 16],
                &mut [0; 2],
                loan,
                LIMIT,
                |_| panic!(),
            )
            .unwrap_err();
        assert_eq!((err.fault, err.completed), (Fault::Storage, 0))
    }
    let mut data = Data::new(4096, 80);
    data.wm.pop();
    assert_eq!(
        guest
            .emit(TINY, data.lend(), work.lend(), LIMIT, |_| panic!())
            .unwrap_err()
            .fault,
        Fault::Storage
    );
}
