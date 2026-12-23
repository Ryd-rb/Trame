//! Closed, build-time device plan. Every application command and reference
//! comes from the source passed to the linker.
#[cfg(not(trame_device))]
use trame_native::{Fault, flat};
#[path = "compute_plan.rs"]
mod compute_plan;
pub use compute_plan::*;
#[cfg(not(trame_device))]
pub static COMPUTE: Option<&ComputePlan> = None;
pub type Word = [u8; 4];
pub type Memory = Vec<Vec<Word>>;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Present,
    Idle,
    Quit,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageSpec {
    Screen,
    Texture(u32, u32, u32),
    Atlas,
}
#[derive(Debug, Clone, Copy)]
pub enum Binding {
    Words(usize),
    Image(usize),
}
#[derive(Debug, Clone, Copy)]
pub struct Pass {
    pub vs: &'static str,
    pub fs: &'static str,
    pub target: Option<usize>,
    pub vertices: u32,
    pub instances: Option<(usize, usize)>,
    pub limit: u32,
    pub blend: bool,
    pub retain: bool,
    pub cache: Option<(usize, usize)>,
}
impl Pass {
    pub fn count(self, memory: &Memory) -> Result<u32, String> {
        let Some((b, i)) = self.instances else {
            return Ok(self.limit);
        };
        let count = u32::from_le_bytes(memory[b][i]);
        if count > self.limit {
            return Err(format!(
                "{}: instance count outside declared limit",
                self.vs
            ));
        }
        Ok(count)
    }
    pub fn key(self, memory: &Memory) -> Option<i32> {
        self.cache.map(|(b, i)| i32::from_le_bytes(memory[b][i]))
    }
}
include!(concat!(env!("OUT_DIR"), "/plan.rs"));
pub const CODE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/program.spv"));

pub fn allocate(seed: i32, case: i32) -> Memory {
    let mut m: Memory = LENGTHS
        .iter()
        .enumerate()
        .map(|(slot, &len)| {
            if COMPUTE.is_none() || slot == EVENTS || Some(slot) == METRICS {
                vec![[0; 4]; len]
            } else {
                Vec::new()
            }
        })
        .collect();
    put(&mut m[EVENTS], 0, &[1920, 1080, 8333, seed]);
    put(&mut m[EVENTS], 11, &[1, 0, 0, 0, case]);
    m
}
pub fn put(words: &mut [Word], offset: usize, values: &[i32]) {
    for (dst, v) in words[offset..offset + values.len()].iter_mut().zip(values) {
        *dst = v.to_le_bytes();
    }
}

pub const START_FUEL: u64 = 8_000_000_000;
pub const FRAME_FUEL: u64 = 4_000_000_000;
pub const TEST_FUEL: u64 = 64_000_000_000;

#[cfg(not(trame_device))]
pub fn checked<T>(
    call: impl FnOnce(&mut u64) -> Result<T, Fault>,
    budget: u64,
) -> Result<T, String> {
    let mut left = budget;
    call(&mut left).map_err(|fault| {
        format!(
            "Trame stopped after {} instructions: {fault:?}",
            budget - left
        )
    })
}
