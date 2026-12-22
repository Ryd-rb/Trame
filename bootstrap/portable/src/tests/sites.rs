//! The symbol reference comes from the independently typed program and
//! the separately read code words, including never-taken sites.
use super::{SWAP, compile, emit};
use crate::{Buffers, Fault, Frame, Observation, Run, Slot, Stop, Workspace, mapping::*};

fn execute(input: &str, capacity: usize, fuel: u64, words: usize) -> (Result<Run, Stop>, Vec<u8>) {
    let compiler = Compiler::checked(WORDS, SITES).unwrap();
    let mut scratch = vec![0xa5; 8 * words];
    let mut out = vec![0xa5; capacity];
    let mut marks = vec![0xff; capacity.div_ceil(8)];
    let mut observed = Vec::new();
    let mut ticks = 0;
    let mut f = "";
    let mut b = "";
    let mut names = std::collections::BTreeMap::new();
    for row in std::str::from_utf8(SITES).unwrap().lines() {
        let mut fields = row.split('\t');
        match fields.next().unwrap() {
            "F" => f = fields.next().unwrap(),
            "B" => b = fields.next().unwrap(),
            "S" => {
                let pc: usize = fields.next().unwrap().parse().unwrap();
                assert!(names.insert(pc, (f, b, fields.next().unwrap())).is_none());
            }
            _ => panic!("bad observation row"),
        }
        assert_eq!(fields.next(), None);
    }
    let r = compiler.sites(
        input.as_bytes(),
        Buffers {
            scratch: &mut scratch,
            scratch_marks: &mut vec![0xff; words],
            output: &mut out,
            output_marks: &mut marks,
        },
        Workspace {
            frames: &mut [Frame::default(); 64],
            registers: &mut vec![Slot::default(); 4096],
            transfer: &mut [Slot::default(); 256],
        },
        fuel,
        |e| {
            ticks += 1;
            assert_eq!(e.tick, ticks);
            assert_eq!(names[&e.word], (e.function, e.block, e.site));
            match e.observed {
                Observation::Load(2, ..) => panic!("read output"),
                Observation::Store(2, i, width, value) => {
                    assert_eq!(
                        (e.function, i as usize, width),
                        ("site_byte", observed.len(), 1)
                    );
                    observed.push(u8::try_from(value).unwrap());
                }
                _ => {}
            }
        },
    );
    assert_eq!(ticks, r.map_or_else(|e| e.completed, |r| r.ticks));
    assert_eq!(&out[..observed.len()], observed);
    assert!(out[observed.len()..].iter().all(|&x| x == 0xa5));
    for i in 0..capacity {
        assert_eq!(marks[i / 8] & (1 << (i % 8)) != 0, i < observed.len());
    }
    (r, observed)
}

fn full(src: &str, n: usize) -> (Run, Vec<u8>) {
    let (result, labels) = execute(src, n, 2_000_000, 130 + 3 * src.len());
    (result.unwrap(), labels)
}

#[test]
fn independent_positions_including_escaped_and_unreached_names() {
    let quoted = SWAP
        .replace("fn g ", r"fn '\u{67}' ")
        .replace("[z []", r"['\u{7a}' []")
        .replace("[bad ret", r"['b\u{61}d' ret")
        .replace("[invoke ", r"['inv\u{6f}ke' ");
    let long = SWAP.replace(
        "[bad ret",
        "[aVeryLongIdentifierAfterTheFirstSixteenBytes_123 ret",
    );
    for src in [SWAP, &quoted, &long] {
        let (_, _, _, reference) = compile(src);
        let (r, actual) = full(src, reference.len() + 3);
        assert_eq!(
            (r.status, r.part, r.value),
            (0, None, reference.len() as u64)
        );
        assert_eq!(actual, reference.as_bytes());
        assert!(reference.contains("\nB\tz\nS\t"));
    }
    assert_eq!(full(SWAP, 1024).1, full(&quoted, 1024).1);
}

#[test]
fn capacity_marks_and_logical_prefix() {
    let expected = compile(SWAP).3;
    let n = expected.len();
    let (ok, labels) = full(SWAP, n);
    assert_eq!(ok.status, 0);
    assert_eq!(labels, expected.as_bytes());
    for k in [0, 1, 7, 8, n - 1] {
        let (short, observed) = full(SWAP, k);
        assert_eq!((short.status, short.value), (64, n as u64));
        assert_eq!(observed, &labels[..k]);
    }
    let need = 130 + 3 * SWAP.len();
    for at in [0, 1, ok.ticks / 2, ok.ticks - 1] {
        let (blocked, prefix) = execute(SWAP, n, at, need);
        let e = blocked.unwrap_err();
        assert_eq!((e.fault, e.completed), (Fault::Limit, at));
        assert!(e.word.is_some());
        assert!(labels.starts_with(&prefix));
    }
    // The grammar returns a value count. The later index also needs byte offsets.
    let layout = execute(SWAP, n, ok.ticks, 0).0.unwrap();
    assert_eq!(layout.status, 15);
    let at = execute(SWAP, n, ok.ticks, layout.value as usize).0.unwrap();
    assert_eq!(at.status, 62);
    let words = at.value as usize;
    assert!(words > layout.value as usize && words <= need);
    assert_eq!(execute(SWAP, n, ok.ticks, words - 1).0.unwrap(), at);
    for size in [words, need] {
        let (actual, bytes) = execute(SWAP, n, ok.ticks, size);
        assert_eq!(actual, Ok(ok));
        assert_eq!(bytes, labels);
    }
}

#[test]
fn same_diagnostics_as_executable_emission() {
    let root = "!s1 (name M entry f decls [[fn f [] [] c [[a [] [] [s ret []]]]]])";
    for src in [
        "bad".to_string(),
        root.replace("[fn f", "[static x bool '00'] [fn f"),
        root.replace("[fn f", "[import x procedure ext] [fn f"),
        root.replace("[a [] []", "[a [] [[k [[x u8]] [add] [[u8 '1'] [bool +]]]]"),
        root.replace("[a [] []", "[a [] [[k [[x ptr]] [stack '8'] [[u64 '8']]]]"),
        SWAP.replace("'255'", "'256'"),
        SWAP.replace("[bad ret", "[a1 ret"),
    ] {
        let (s, i, _) = emit(&src, src.len());
        assert_ne!(s, 0);
        let r = full(&src, 0).0;
        assert_eq!((r.status, r.value), (s, i));
    }
}

#[test]
fn table_and_words_are_one_admission_subject() {
    let rejects = |words: &[u8], labels: &[u8]| {
        assert!(matches!(
            Compiler::checked(words, labels),
            Err(Fault::Image)
        ))
    };
    let labels = SITES.to_vec();
    let c = Compiler::checked(WORDS, &labels).unwrap();
    let entry = c.program().entry();
    let start = labels.as_ptr() as usize;
    assert!((start..start + labels.len()).contains(&(entry.as_ptr() as usize)));
    assert_eq!(entry, "emit_sites");
    rejects(crate::WORDS, SITES);
    rejects(WORDS, crate::SITES.as_bytes());
    rejects(WORDS, &labels[..labels.len() - 1]);
    rejects(WORDS, &[SITES, b"\n"].concat());
    for row in [b"F\t".as_slice(), b"B\t", b"S\t"] {
        let i = labels.windows(row.len()).position(|v| v == row).unwrap() + row.len();
        let mut changed = labels.clone();
        changed[i] ^= 1;
        rejects(WORDS, &changed);
    }
    let mut changed = labels;
    let i = changed.len() - 2;
    changed[i] ^= 1;
    rejects(WORDS, &changed);
    let mut code = WORDS.to_vec();
    for i in [0, 8, code.len() / 2, code.len() - 1] {
        code[i] ^= 1;
        rejects(&code, SITES);
        code[i] ^= 1;
    }
}
