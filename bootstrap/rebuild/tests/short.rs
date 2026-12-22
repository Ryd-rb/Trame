//! Even an empty destination must allow guest syntax and capacity decisions.
use trame_bootstrap::Bootstrap;
use trame_rebuild::encode;

#[test]
fn short_grants_preserve_the_interpreted_diagnostic_and_clock() {
    let model = Bootstrap::installed().unwrap();
    for src in [&b"bad"[..], b"!u1\nret 0 0 0", b"!u1\nunknown", b""] {
        for n in 0..=12 {
            let expected = model.interpret(src, n).unwrap();
            let mut out = vec![0xa5; n];
            let mut marks = vec![0xff; n.div_ceil(8)];
            let result = encode(src, &mut out, &mut marks, 250000);
            assert_eq!(
                result,
                Ok((expected.status, expected.position, expected.ticks)),
                "size {n}, source {src:?}"
            );
            if n < 8 {
                assert!(out.iter().all(|b| *b == 0xa5));
                assert!(marks.iter().all(|b| *b == 0));
            }
        }
    }
}
