// The recognizer proved that step is affine over wrapping i32 pairs.
// Evaluate the origin and the two basis vectors to recover its coefficients.
fn affine_power(mut n: u64, input: [i32; 2], step: impl Fn([i32; 2]) -> [i32; 2]) -> [i32; 2] {
    use core::num::Wrapping;
    let [mut x, mut y] = input.map(Wrapping);
    let [mut c, mut f] = step([0, 0]).map(Wrapping);
    let [m, p] = step([1, 0]).map(Wrapping);
    let [q, r] = step([0, 1]).map(Wrapping);
    let (mut a, mut b, mut d, mut e) = (m - c, q - c, p - f, r - f);
    loop {
        if n & 1 != 0 {
            (x, y) = (a * x + b * y + c, d * x + e * y + f);
        }
        n >>= 1;
        if n == 0 {
            return [x.0, y.0];
        }
        // Square [A | t] as [A*A | A*t+t] using only the old coefficients.
        let sum = a + e;
        let cross = b * d;
        (a, b, c, d, e, f) = (
            a * a + cross,
            b * sum,
            a * c + b * f + c,
            d * sum,
            e * e + cross,
            d * c + e * f + f,
        );
    }
}
