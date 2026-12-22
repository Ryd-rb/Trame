// Evaluate the unchanged pure body on all eight representatives. Packing
// is exact only when every difference from the minimum fits in four bits.
const fn encode() -> Option<(u32, i32)> {
    let mut i = 0;
    let mut base = i32::MAX;
    while i < 8 {
        let x = eval(i).0;
        if x < base {
            base = x;
        }
        i += 1;
    }
    let mut bits = 0u32;
    i = 0;
    while i < 8 {
        let delta = eval(i).0 as i64 - base as i64;
        if delta > 15 {
            return None;
        }
        bits |= (delta as u32) << (4 * i);
        i += 1;
    }
    Some((bits, base))
}
#[inline(always)]
fn lookup(x: i32) -> (i32,) {
    const PACKED: Option<(u32, i32)> = encode();
    match PACKED {
        Some((bits, base)) => {
            let shift = (x as u32 & 7) * 4;
            (base.wrapping_add(((bits >> shift) & 15) as i32),)
        }
        None => eval(x),
    }
}
