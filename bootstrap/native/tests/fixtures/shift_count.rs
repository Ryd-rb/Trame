#[test]
fn shift_count_preserves_overflow_and_partial_ticks() {
    macro_rules! check_width {
        ($name:ident, $ty:ty) => {{
            for x in [0, 1, 7, 8, <$ty>::MAX] {
                for n in [0, 212, 213, 252, 254, 255] {
                    for limit in 0..=220 {
                        let mut fast = Machine::<false>::new(&mut [], limit).unwrap();
                        let mut traced = Machine::<true>::new(&mut [], limit).unwrap();
                        assert_eq!(
                            $name::v_run(&mut fast, x, n),
                            $name::v_run(&mut traced, x, n)
                        );
                        assert_eq!(fast.ticks(), traced.ticks());
                    }
                }
            }
        }};
    }
    check_width!(byte, u8);
    check_width!(half, u16);
    check_width!(word, u32);
    check_width!(wide, u64);
    check_width!(double, u128);
}
