//! Bounded diagnostics. CPU observations use Instant; GPU values use the device
//! timestamp period. Neither fence observation nor present return is a display
//! completion time. Pass markers are legal inside dynamic rendering and never
//! insert a pipeline barrier there: their deltas are completion-boundary costs,
//! including pipeline overlap, attachment transitions and offscreen mip work.
use super::*;
use std::time::Instant;

const LIMIT: usize = 16_384;
const HOST_LABELS: [&str; 10] = [
    "host frame ring fence wait",
    "host acquire",
    "host command recording",
    "host queue submit",
    "host queue present",
    "host submission attempt",
    "host submit return interval",
    "host present return interval",
    "host fence observation interval",
    "host submit to fence observation",
];

#[derive(Clone, Copy, Default)]
pub(super) struct GpuFrame {
    pub index: u64,
    pub available: bool,
    pub rendered: bool,
    pub execution_us: u64,
    pub graphics_us: u64,
    pub submission_us: u64,
    pub queue_us: u64,
    pub end_tick: u64,
}

#[derive(Clone, Copy, Default)]
pub(super) struct HostFrame {
    pub fence_us: u64,
    pub acquire_us: u64,
    pub record_us: u64,
    pub submit_us: u64,
    pub present_us: u64,
    attempt_us: u64,
    submit_interval_us: u64,
    present_interval_us: u64,
    observed_interval_us: u64,
    submit_interval_valid: bool,
    present_interval_valid: bool,
    observed_interval_valid: bool,
    observed_latency_us: u64,
    submitted_at: Option<Instant>,
    presented: bool,
}
#[derive(Clone, Copy)]
struct Frame {
    index: u64,
    gpu: GpuFrame,
    host: HostFrame,
    gpu_interval_us: Option<u64>,
}
#[derive(Default)]
struct PassSlot {
    passes: Vec<usize>,
}
pub(super) struct Probe {
    d: ash::Device,
    query: vk::QueryPool,
    stride: u32,
    pass_slots: [PassSlot; SLOTS],
    values: Vec<u64>,
    pass_times: Vec<Vec<u64>>,
    pass_dropped: Vec<u64>,
    host_times: [Vec<u64>; 10],
    host_dropped: [u64; 10],
    pending: [Option<(u64, HostFrame)>; SLOTS],
    retry: HostFrame,
    next: u64,
    last_submit: Option<Instant>,
    last_present: Option<Instant>,
    last_observed: Option<Instant>,
    last_gpu_tick: Option<u64>,
    gpu_intervals: Vec<u64>,
    gpu_intervals_dropped: u64,
    frames: Vec<Frame>,
    frames_dropped: u64,
    print_frames: bool,
}

pub(super) fn clock(probe: Option<&Probe>) -> Option<Instant> {
    probe.map(|_| Instant::now())
}
pub(super) fn elapsed(start: Option<Instant>) -> u64 {
    start.map_or(0, |t| t.elapsed().as_micros() as u64)
}
fn keep(values: &mut Vec<u64>, dropped: &mut u64, value: u64) {
    if values.len() < LIMIT {
        values.push(value);
    } else {
        *dropped += 1;
    }
}
impl Probe {
    pub fn new(g: &Gpu, options: &Options) -> Result<Self> {
        debug_assert!(options.probe.is_some());
        #[cfg(trame_device)]
        let detailed = !options.frame_times;
        #[cfg(not(trame_device))]
        let detailed = true;
        #[cfg(trame_device)]
        let print_frames = options.samples && options.frame_times;
        #[cfg(not(trame_device))]
        let print_frames = false;
        let stride = u32::try_from(PASSES.len() + 1)?;
        let mut p = Self {
            d: g.device.clone(),
            query: vk::QueryPool::null(),
            stride,
            pass_slots: std::array::from_fn(|_| PassSlot {
                passes: Vec::with_capacity(PASSES.len()),
            }),
            values: if detailed {
                vec![0; stride as usize]
            } else {
                vec![]
            },
            pass_times: if detailed {
                (0..PASSES.len())
                    .map(|_| Vec::with_capacity(LIMIT))
                    .collect()
            } else {
                vec![]
            },
            pass_dropped: if detailed {
                vec![0; PASSES.len()]
            } else {
                vec![]
            },
            host_times: std::array::from_fn(|_| Vec::with_capacity(LIMIT)),
            host_dropped: [0; 10],
            pending: [None; SLOTS],
            retry: HostFrame::default(),
            next: 0,
            last_submit: None,
            last_present: None,
            last_observed: None,
            last_gpu_tick: None,
            gpu_intervals: Vec::with_capacity(LIMIT),
            gpu_intervals_dropped: 0,
            frames: Vec::with_capacity(if print_frames { LIMIT } else { 0 }),
            frames_dropped: 0,
            print_frames,
        };
        if detailed && g.timestamp_bits > 0 {
            // SAFETY: disjoint ranges are reused only after their ring fence.
            p.query = unsafe {
                p.d.create_query_pool(
                    &vk::QueryPoolCreateInfo::default()
                        .query_type(vk::QueryType::TIMESTAMP)
                        .query_count(stride * SLOTS as u32),
                    None,
                )?
            };
        }
        Ok(p)
    }
    fn marker(&self, cmd: vk::CommandBuffer, slot: usize, n: u32) {
        // SAFETY: markers may appear within dynamic rendering; no barriers or
        // query resets are issued there. This queue supports timestamps.
        unsafe {
            self.d.cmd_write_timestamp2(
                cmd,
                vk::PipelineStageFlags2::BOTTOM_OF_PIPE,
                self.query,
                self.stride * slot as u32 + n,
            );
        }
    }
    pub fn graphics_begin(&mut self, cmd: vk::CommandBuffer, slot: usize) {
        if self.query == vk::QueryPool::null() {
            return;
        }
        self.pass_slots[slot].passes.clear();
        // SAFETY: outside rendering, after retirement of this query range.
        unsafe {
            self.d
                .cmd_reset_query_pool(cmd, self.query, self.stride * slot as u32, self.stride);
        }
        self.marker(cmd, slot, 0);
    }
    pub fn pass_begin(&mut self, cmd: vk::CommandBuffer, slot: usize, pass: usize) {
        if self.query == vk::QueryPool::null() {
            return;
        }
        let n = self.pass_slots[slot].passes.len();
        if n != 0 {
            self.marker(cmd, slot, n as u32);
        }
        self.pass_slots[slot].passes.push(pass);
    }
    pub fn graphics_end(&self, cmd: vk::CommandBuffer, slot: usize) {
        if self.query != vk::QueryPool::null() {
            self.marker(cmd, slot, self.pass_slots[slot].passes.len() as u32);
        }
    }
    pub fn retry(&mut self, h: HostFrame, start: Option<Instant>) {
        self.retry.fence_us += h.fence_us;
        self.retry.acquire_us += h.acquire_us;
        self.retry.record_us += h.record_us;
        self.retry.attempt_us += elapsed(start);
    }
    pub fn submitted(
        &mut self,
        slot: usize,
        mut h: HostFrame,
        start: Option<Instant>,
        submit: Option<Instant>,
        present: Option<Instant>,
    ) {
        h.fence_us += self.retry.fence_us;
        h.acquire_us += self.retry.acquire_us;
        h.record_us += self.retry.record_us;
        h.attempt_us = elapsed(start) + self.retry.attempt_us;
        self.retry = HostFrame::default();
        h.submitted_at = submit;
        if let Some(t) = submit {
            h.submit_interval_valid = self.last_submit.is_some();
            h.submit_interval_us = self
                .last_submit
                .map_or(0, |old| t.duration_since(old).as_micros() as u64);
            self.last_submit = Some(t);
        }
        if let Some(t) = present {
            h.presented = true;
            h.present_interval_valid = self.last_present.is_some();
            h.present_interval_us = self
                .last_present
                .map_or(0, |old| t.duration_since(old).as_micros() as u64);
            self.last_present = Some(t);
        }
        self.pending[slot] = Some((self.next, h));
        self.next = self.next.wrapping_add(1);
    }
    pub fn retire(
        &mut self,
        g: &Gpu,
        slot: usize,
        gpu: Option<GpuFrame>,
        observed: Option<Instant>,
    ) -> Result<()> {
        let Some((index, mut host)) = self.pending[slot].take() else {
            return Ok(());
        };
        let gpu = if let Some(frame) = gpu {
            debug_assert_eq!(frame.index, index, "diagnostic retirement order");
            frame
        } else {
            GpuFrame::default()
        };
        host.observed_interval_valid = self.last_observed.is_some();
        if let Some(t) = observed {
            host.observed_interval_us = self
                .last_observed
                .map_or(0, |old| t.duration_since(old).as_micros() as u64);
            host.observed_latency_us = host
                .submitted_at
                .map_or(0, |old| t.duration_since(old).as_micros() as u64);
            self.last_observed = Some(t);
        }
        let data = [
            host.fence_us,
            host.acquire_us,
            host.record_us,
            host.submit_us,
            host.present_us,
            host.attempt_us,
            host.submit_interval_us,
            host.present_interval_us,
            host.observed_interval_us,
            host.observed_latency_us,
        ];
        for (i, &v) in data.iter().enumerate() {
            if matches!(i, 1 | 4 | 7) && !host.presented
                || i == 6 && !host.submit_interval_valid
                || i == 7 && !host.present_interval_valid
                || i == 8 && !host.observed_interval_valid
            {
                continue;
            }
            keep(&mut self.host_times[i], &mut self.host_dropped[i], v);
        }
        let gpu_interval_us = if gpu.available {
            let interval = self.last_gpu_tick.map(|old| {
                let delta = gpu.end_tick.wrapping_sub(old) & (u64::MAX >> (64 - g.timestamp_bits));
                (delta as f64 * f64::from(g.timestamp_ns) / 1000.) as u64
            });
            self.last_gpu_tick = Some(gpu.end_tick);
            if let Some(v) = interval {
                keep(&mut self.gpu_intervals, &mut self.gpu_intervals_dropped, v);
            }
            interval
        } else {
            None
        };
        if self.query != vk::QueryPool::null() && host.presented {
            let count = self.pass_slots[slot].passes.len() + 1;
            // SAFETY: all requested markers belong to the retired submission.
            unsafe {
                self.d.get_query_pool_results(
                    self.query,
                    self.stride * slot as u32,
                    &mut self.values[..count],
                    vk::QueryResultFlags::TYPE_64 | vk::QueryResultFlags::WAIT,
                )?;
            }
            for (i, &pass) in self.pass_slots[slot].passes.iter().enumerate() {
                let delta = self.values[i + 1].wrapping_sub(self.values[i])
                    & (u64::MAX >> (64 - g.timestamp_bits));
                let us = (delta as f64 * f64::from(g.timestamp_ns) / 1000.) as u64;
                keep(&mut self.pass_times[pass], &mut self.pass_dropped[pass], us);
            }
        }
        if self.print_frames {
            if self.frames.len() < LIMIT {
                self.frames.push(Frame {
                    index,
                    gpu,
                    host,
                    gpu_interval_us,
                });
            } else {
                self.frames_dropped += 1;
            }
        }
        Ok(())
    }
    pub fn finish(&mut self) {
        println!(
            "probe timing units=us; host clocks=monotonic; fence observations are delayed upper bounds; present returns are host API returns, actual display completion unavailable"
        );
        if self.query != vk::QueryPool::null() {
            println!(
                "GPU pass times are consecutive BOTTOM completion-marker deltas, include pipeline overlap and offscreen transitions/mips; no in-rendering barriers; detailed probes perturb scheduling"
            );
        }
        for (i, times) in self.pass_times.iter_mut().enumerate() {
            let pass = &PASSES[i];
            let target = pass
                .target
                .map_or_else(|| "display".to_owned(), |t| format!("image-{t}"));
            let label = format!("GPU pass {i:02} {} / {} target={target}", pass.vs, pass.fs);
            stats(&label, times);
            if self.pass_dropped[i] > 0 {
                println!("{label}: {} timing samples dropped", self.pass_dropped[i]);
            }
        }
        for (i, times) in self.host_times.iter_mut().enumerate() {
            stats(HOST_LABELS[i], times);
            if self.host_dropped[i] > 0 {
                println!(
                    "{}: {} timing samples dropped",
                    HOST_LABELS[i], self.host_dropped[i]
                );
            }
        }
        stats("GPU end marker interval", &mut self.gpu_intervals);
        if self.gpu_intervals_dropped > 0 {
            println!(
                "GPU end marker interval: {} timing samples dropped",
                self.gpu_intervals_dropped
            );
        }
        if self.print_frames {
            println!(
                "frame_time_format fields ending _us use integer microseconds; index is zero-based submission/retirement order; gpu_available gates GPU values and interval_valid fields gate intervals; rendered=0 omits acquire/graphics/present; host_record_us includes mapped uploads; retries accumulate into next submitted packet, surface recreation is outside host_attempt_us; observations are not exact hardware fence/display times"
            );
            for frame in &self.frames {
                let Frame {
                    index,
                    gpu: g,
                    host: h,
                    gpu_interval_us,
                } = frame;
                println!(
                    "frame_time index={index} gpu_available={} rendered={} gpu_frame_us={} gpu_graphics_us={} gpu_submission_us={} gpu_queue_us={} gpu_end_interval_valid={} gpu_end_interval_us={} host_fence_wait_us={} host_acquire_us={} host_record_us={} host_submit_us={} host_present_us={} host_attempt_us={} host_submit_interval_valid={} host_submit_interval_us={} host_present_return_interval_valid={} host_present_return_interval_us={} host_fence_observed_interval_valid={} host_fence_observed_interval_us={} host_submit_to_fence_observed_us={}",
                    u8::from(g.available),
                    u8::from(h.presented),
                    g.execution_us,
                    g.graphics_us,
                    g.submission_us,
                    g.queue_us,
                    u8::from(gpu_interval_us.is_some()),
                    gpu_interval_us.unwrap_or(0),
                    h.fence_us,
                    h.acquire_us,
                    h.record_us,
                    h.submit_us,
                    h.present_us,
                    h.attempt_us,
                    u8::from(h.submit_interval_valid),
                    h.submit_interval_us,
                    u8::from(h.present_interval_valid),
                    h.present_interval_us,
                    u8::from(h.observed_interval_valid),
                    h.observed_interval_us,
                    h.observed_latency_us
                );
            }
            println!(
                "frame_time_summary retained={} dropped={} limit={LIMIT}",
                self.frames.len(),
                self.frames_dropped
            );
        }
    }
}
impl Drop for Probe {
    fn drop(&mut self) {
        // SAFETY: renderer drains/drops its Surface before this query pool.
        unsafe {
            let _ = self.d.device_wait_idle();
            self.d.destroy_query_pool(self.query, None);
        }
    }
}
