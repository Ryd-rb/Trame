//! Independent, positional oracle. No bit-count instructions, guest helpers
//! or benchmark constructors. Padding starts at one, even for zero vectors.
pub struct Example {
    pub n: u64,
    pub words: Vec<u64>,
    pub directory: Vec<u64>,
    pub positions: [Vec<u64>; 2],
}
impl Example {
    pub fn new(bits: &[bool]) -> Self {
        let n = bits.len();
        let mut words = vec![u64::MAX; n.div_ceil(64)];
        let mut positions = [vec![], vec![]];
        let mut prefix = vec![0u64];
        for (i, &bit) in bits.iter().enumerate() {
            if !bit {
                words[i / 64] &= !(1u64 << (i % 64));
            }
            positions[bit as usize].push(i as u64);
            prefix.push(prefix[i] + u64::from(bit));
        }
        let mut directory = vec![];
        for start in (0..n).step_by(512) {
            directory.push(prefix[start]);
            let mut packed = 0;
            for j in (1..=7).rev() {
                packed = packed * 512 + (prefix[n.min(start + 64 * j)] - prefix[start]);
            }
            directory.push(packed);
        }
        directory.push(prefix[n]);
        Self {
            n: n as u64,
            words,
            directory,
            positions,
        }
    }
}
