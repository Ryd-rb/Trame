//! Attack the exact source check independently of the compiler's copy code.
#![forbid(unsafe_code)]
#[path = "../audit.rs"]
mod audit;
use trame_rebuild::{Fault, LINK_TICKS, LINKED_SOURCE, LinkStorage, encode, link_modules};

#[test]
fn the_rebuilt_linker_repeats_the_entire_batch() {
    let files = audit::frozen();
    let mut scratch = vec![0xa5; 8 * (129 + 2 * files.source.len())];
    let mut marks = vec![0xff; scratch.len() / 8];
    let mut out = vec![0xa5; files.source.len()];
    let mut ready = vec![0xff; out.len().div_ceil(8)];
    let result = link_modules::<false>(
        &files.source,
        &files.lengths,
        LinkStorage {
            scratch: &mut scratch,
            scratch_marks: &mut marks,
            output: &mut out,
            output_marks: &mut ready,
        },
        LINK_TICKS,
    )
    .unwrap();
    assert_eq!(result.status, 0);
    assert_eq!(result.part as usize, files.lengths.len() / 8);
    assert_eq!(result.ticks, LINK_TICKS);
    assert_eq!(result.value as usize, LINKED_SOURCE.len());
    assert!(&out[..result.value as usize] == LINKED_SOURCE);
    assert!(out[LINKED_SOURCE.len()..].iter().all(|b| *b == 0xa5));
    assert!(files.check(&out[..result.value as usize]).is_ok());
    for i in 0..ready.len() * 8 {
        assert_eq!(
            (ready[i / 8] >> (i % 8)) & 1,
            u8::from(i < LINKED_SOURCE.len())
        )
    }
}

#[test]
fn exact_first_difference_even_for_valid_or_unreachable_edits() {
    let files = audit::frozen();
    let n = LINKED_SOURCE.len();
    assert_eq!(files.lengths.len(), 8 * trame_bootstrap::CORE_MODULES.len());
    assert!(files.source.len() > n);
    let mut candidate = LINKED_SOURCE.to_vec();
    for i in [0, 4, n / 3, n / 2, n - 1] {
        candidate[i] ^= 1;
        assert!(
            matches!(files.check(&candidate),Err(e) if e.starts_with(&format!("link byte {i},")))
        );
        candidate[i] ^= 1;
    }
    candidate.push(b' ');
    assert!(matches!(files.check(&candidate),Err(e) if e.starts_with(&format!("link byte {n},"))));
    for i in [0, 1, n - 1] {
        assert!(
            matches!(files.check(&candidate[..i]),Err(e) if e.starts_with(&format!("link byte {i},")))
        );
    }
}

#[test]
fn a_fault_or_insufficient_grant_does_not_yield_an_image() {
    let src = b"!u1\nret 0 0 0";
    let mut b = [0xa5; 12];
    let mut mask = [0xff; 2];
    assert_eq!(
        encode(src, &mut b, &mut mask[..1], 250000),
        Err(Fault::Storage)
    );
    let (status, _, ticks) = encode(src, &mut b[..7], &mut mask[..1], 250000).unwrap();
    assert_eq!(status, 8);
    assert!(ticks > 0);
    assert_eq!(encode(src, &mut b, &mut mask, 0), Err(Fault::Limit));
    let (s, k, t) = encode(src, &mut b, &mut mask, 250000).unwrap();
    assert_eq!((s, k), (0, 12));
    assert_eq!(encode(src, &mut b, &mut mask, t - 1), Err(Fault::Limit));
    assert_eq!(encode(src, &mut b, &mut mask, t).unwrap(), (s, k, t));
}
