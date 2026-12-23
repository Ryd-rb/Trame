//! Closed compute graph. All offsets are in words, not bytes.
#[derive(Clone, Copy, Debug)]
pub struct Kernel {
    pub name: &'static str,
    pub code: &'static [u8],
    pub local: [u32; 3],
    pub shared_words: u32,
    pub int64: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Dispatch {
    pub kernel: usize,
    /// Direct dimensions, or enforced maxima for an indirect launch.
    pub groups: [u32; 3],
    pub indirect: Option<u32>,
}
#[derive(Debug)]
pub struct ComputePlan {
    pub kernels: &'static [Kernel],
    pub startup: &'static [Dispatch],
    pub frame: &'static [Dispatch],
    /// Buffer slots in LENGTHS. The last word of the private indirect
    /// buffer is the compiler fault mask. The bounded report starts with quit.
    pub indirect: usize,
    pub report: usize,
    /// Dynamic draws are numbered densely in pass order, at draw_base + 4*i.
    pub draw_base: u32,
}
