//! Win32/Vulkan implementation of the surface device ABI. One graphics
//! queue, two independent CPU upload slots, one present semaphore per image.
use crate::{Options, plan::*, stats};
use ash::{khr, vk};
use std::path::Path;
mod commands;
mod compute;
mod descriptors;
mod device;
mod memory;
mod pipeline;
use compute::Compute;
use device::Gpu;
use memory::{Buffer, Image};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const SLOTS: usize = 2;
const COLOR: vk::Format = vk::Format::R8G8B8A8_UNORM;
#[derive(Default)]
struct Slot {
    cmd: vk::CommandBuffer,
    set: vk::DescriptorSet,
    ready: vk::Semaphore,
    fence: vk::Fence,
    buffers: Vec<(usize, Buffer)>,
    timed: bool,
}

struct Surface {
    d: ash::Device,
    swap: khr::swapchain::Device,
    chain: vk::SwapchainKHR,
    format: vk::Format,
    displays: Vec<Image>,
    complete: Vec<vk::Semaphore>,
    textures: Vec<Image>,
    sampler: vk::Sampler,
    set_layout: vk::DescriptorSetLayout,
    descriptors: vk::DescriptorPool,
    layout: vk::PipelineLayout,
    module: vk::ShaderModule,
    pipes: Vec<vk::Pipeline>,
    pool: vk::CommandPool,
    slots: [Slot; SLOTS],
    last: [Option<i32>; PASSES.len()],
    next: usize,
    query: vk::QueryPool,
    times: Vec<u64>,
}
impl Surface {
    fn new(
        g: &Gpu,
        size: [u32; 2],
        atlas: &[u8],
        isa: Option<&Path>,
        timing: bool,
        compute: Option<&Compute>,
    ) -> Result<Self> {
        let d = &g.device;
        let (chain, format, extent) = g.chain(size)?;
        let mut s = Self {
            d: d.clone(),
            swap: g.swap.clone(),
            chain,
            format,
            displays: vec![],
            complete: vec![],
            textures: vec![],
            sampler: vk::Sampler::null(),
            set_layout: vk::DescriptorSetLayout::null(),
            descriptors: vk::DescriptorPool::null(),
            layout: vk::PipelineLayout::null(),
            module: vk::ShaderModule::null(),
            pipes: vec![],
            pool: vk::CommandPool::null(),
            slots: Default::default(),
            last: [None; PASSES.len()],
            next: 0,
            query: vk::QueryPool::null(),
            times: vec![],
        };
        // SAFETY: all resources created on the selected graphics device,
        // recorded immediately for complete teardown even on partial failure.
        unsafe {
            for img in g.swap.get_swapchain_images(chain)? {
                s.displays.push(Image::display(g, img, format, extent)?);
                s.complete
                    .push(d.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?);
            }
            s.pool = d.create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(g.family)
                    .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
                None,
            )?;
            let commands = d.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(s.pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(SLOTS as u32),
            )?;
            for (slot, cmd) in s.slots.iter_mut().zip(commands) {
                slot.cmd = cmd;
                slot.ready = d.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?;
                slot.fence = d.create_fence(
                    &vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED),
                    None,
                )?;
            }
            if timing && g.timestamp_bits > 0 && compute.is_none() {
                s.query = d.create_query_pool(
                    &vk::QueryPoolCreateInfo::default()
                        .query_type(vk::QueryType::TIMESTAMP)
                        .query_count(2 * SLOTS as u32),
                    None,
                )?;
            }
        }
        for &spec in IMAGES {
            let image = Image::texture(g, spec, extent)?;
            if spec == ImageSpec::Atlas {
                s.upload(g, &image, atlas)?;
            }
            s.textures.push(image);
        }
        s.bind(g, compute)?;
        s.pipelines(g, isa)?;
        Ok(s)
    }
    fn collect(&mut self, g: &Gpu, i: usize, compute: Option<&mut Compute>) -> Result<()> {
        if let Some(c) = compute {
            c.collect(g, i)?;
        }
        if self.slots[i].timed {
            let mut values = [0u64; 2];
            // SAFETY: prior submission completed at its fence or device idle.
            unsafe {
                self.d.get_query_pool_results(
                    self.query,
                    (2 * i) as u32,
                    &mut values,
                    vk::QueryResultFlags::TYPE_64 | vk::QueryResultFlags::WAIT,
                )?;
            }
            let delta = values[1].wrapping_sub(values[0]) & (u64::MAX >> (64 - g.timestamp_bits));
            self.times
                .push((delta as f64 * f64::from(g.timestamp_ns) / 1000.) as u64);
            self.slots[i].timed = false;
        }
        Ok(())
    }
    fn finish(&mut self, g: &Gpu, mut compute: Option<&mut Compute>) -> Result<()> {
        // SAFETY: sole owner of the only device queue.
        unsafe {
            self.d.device_wait_idle()?;
        }
        // The next reusable slot is the oldest outstanding submission. Drain
        // in that order so a stale report can never replace a newer one.
        for offset in 0..SLOTS {
            self.collect(g, (self.next + offset) % SLOTS, compute.as_deref_mut())?;
        }
        stats("GPU commands", &mut self.times);
        Ok(())
    }
    fn draw(
        &mut self,
        g: &Gpu,
        m: &Memory,
        mut compute: Option<&mut Compute>,
    ) -> Result<(bool, bool)> {
        let index = self.next;
        let fence = self.slots[index].fence;
        // SAFETY: a slot is reused only after all its uploads and commands
        // have completed. A present semaphore is reused only after reacquiring
        // its corresponding image. All submissions target this one queue.
        unsafe {
            self.d.wait_for_fences(&[fence], true, 10_000_000_000)?;
            self.collect(g, index, compute.as_deref_mut())?;
            let ready = self.slots[index].ready;
            let (image, changed) =
                match g
                    .swap
                    .acquire_next_image(self.chain, 5_000_000_000, ready, vk::Fence::null())
                {
                    Ok(a) => a,
                    Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => return Ok((false, true)),
                    Err(e) => return Err(e.into()),
                };
            if let Some(c) = compute.as_deref_mut() {
                c.upload(index, m);
            } else {
                for (b, buf) in &mut self.slots[index].buffers {
                    buf.upload(m[*b].as_flattened());
                }
            }
            let cmd = self.slots[index].cmd;
            self.d
                .reset_command_buffer(cmd, vk::CommandBufferResetFlags::empty())?;
            self.d.begin_command_buffer(
                cmd,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            let timing = self.query != vk::QueryPool::null();
            let start = (2 * index) as u32;
            if timing {
                self.d.cmd_reset_query_pool(cmd, self.query, start, 2);
                self.d.cmd_write_timestamp2(
                    cmd,
                    vk::PipelineStageFlags2::TOP_OF_PIPE,
                    self.query,
                    start,
                );
            }
            if let Some(c) = compute.as_deref_mut() {
                c.before(cmd, index);
                c.graphics_start(cmd, index);
            }
            self.record(index, image as usize, m, compute.as_deref())?;
            if let Some(c) = compute.as_deref() {
                c.graphics_end(cmd, index);
                c.after(cmd, index);
            }
            if timing {
                self.d.cmd_write_timestamp2(
                    cmd,
                    vk::PipelineStageFlags2::BOTTOM_OF_PIPE,
                    self.query,
                    start + 1,
                );
            }
            self.d.end_command_buffer(cmd)?;
            self.d.reset_fences(&[fence])?;
            let wait = [ready];
            let signals = [self.complete[image as usize]];
            let list = [cmd];
            let stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
            let submit = [vk::SubmitInfo::default()
                .wait_semaphores(&wait)
                .wait_dst_stage_mask(&stages)
                .command_buffers(&list)
                .signal_semaphores(&signals)];
            self.d.queue_submit(g.queue, &submit, fence)?;
            if let Some(c) = compute.as_deref_mut() {
                c.submitted(index);
            }
            self.slots[index].timed = timing;
            self.next = (index + 1) % SLOTS;
            let chains = [self.chain];
            let indices = [image];
            let present = vk::PresentInfoKHR::default()
                .wait_semaphores(&signals)
                .swapchains(&chains)
                .image_indices(&indices);
            match g.swap.queue_present(g.queue, &present) {
                Ok(suboptimal) => Ok((true, changed || suboptimal)),
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => Ok((compute.is_some(), true)),
                Err(e) => Err(e.into()),
            }
        }
    }
    #[cfg(trame_device)]
    fn advance(&mut self, g: &Gpu, m: &Memory, compute: &mut Compute) -> Result<()> {
        let index = self.next;
        let slot = &self.slots[index];
        let (cmd, fence) = (slot.cmd, slot.fence);
        // SAFETY: this is the same retired ring used by draw. A compute-only
        // submission touches neither acquire nor presentation semaphores.
        unsafe {
            self.d.wait_for_fences(&[fence], true, 10_000_000_000)?;
            self.collect(g, index, Some(compute))?;
            compute.upload(index, m);
            self.d
                .reset_command_buffer(cmd, vk::CommandBufferResetFlags::empty())?;
            self.d.begin_command_buffer(
                cmd,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            compute.before(cmd, index);
            compute.after(cmd, index);
            self.d.end_command_buffer(cmd)?;
            self.d.reset_fences(&[fence])?;
            self.d.queue_submit(
                g.queue,
                &[vk::SubmitInfo::default().command_buffers(&[cmd])],
                fence,
            )?;
            compute.submitted(index);
            self.slots[index].timed = false;
            self.next = (index + 1) % SLOTS;
        }
        Ok(())
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: prevent outstanding use on normal and error exits. Pool
        // destruction releases its records. Null handles allow partial setup.
        unsafe {
            let d = &self.d;
            let _ = d.device_wait_idle();
            d.destroy_command_pool(self.pool, None);
            d.destroy_query_pool(self.query, None);
            for slot in &self.slots {
                d.destroy_fence(slot.fence, None);
                d.destroy_semaphore(slot.ready, None);
            }
            for p in &self.pipes {
                d.destroy_pipeline(*p, None);
            }
            d.destroy_shader_module(self.module, None);
            d.destroy_descriptor_pool(self.descriptors, None);
            d.destroy_pipeline_layout(self.layout, None);
            d.destroy_descriptor_set_layout(self.set_layout, None);
            d.destroy_sampler(self.sampler, None);
            for &s in &self.complete {
                d.destroy_semaphore(s, None);
            }
            self.displays.clear();
            self.swap.destroy_swapchain(self.chain, None);
        }
    }
}

/// Surface data drops before its owning device. Callers must also ensure the
/// platform window and its module outlive this renderer.
pub struct Renderer {
    current: Option<Surface>,
    compute: Option<Compute>,
    gpu: Gpu,
    size: [u32; 2],
    atlas: Vec<u8>,
    timing: bool,
}
impl Renderer {
    pub unsafe fn new(
        hwnd: isize,
        module: isize,
        size: [u32; 2],
        atlas: Vec<u8>,
        options: &Options,
    ) -> std::result::Result<Self, String> {
        // SAFETY: forwarded window lifetime contract.
        let gpu = unsafe { Gpu::new(hwnd, module, options) }.map_err(|e| e.to_string())?;
        let timing = options.probe.is_some();
        let compute = COMPUTE
            .map(|spec| Compute::new(&gpu, spec, options))
            .transpose()
            .map_err(|e| e.to_string())?;
        let current = Some(
            Surface::new(
                &gpu,
                size,
                &atlas,
                options.isa.as_deref(),
                timing,
                compute.as_ref(),
            )
            .map_err(|e| e.to_string())?,
        );
        Ok(Self {
            current,
            compute,
            gpu,
            size,
            atlas,
            timing,
        })
    }
    pub fn draw(&mut self, m: &Memory, size: [u32; 2]) -> std::result::Result<bool, String> {
        if self.size != size || self.current.is_none() {
            if let Some(surface) = self.current.as_mut() {
                surface
                    .finish(&self.gpu, self.compute.as_mut())
                    .map_err(|e| e.to_string())?;
            }
            drop(self.current.take());
            self.current = Some(
                Surface::new(
                    &self.gpu,
                    size,
                    &self.atlas,
                    None,
                    self.timing,
                    self.compute.as_ref(),
                )
                .map_err(|e| e.to_string())?,
            );
            self.size = size;
        }
        let (shown, rebuild) = self
            .current
            .as_mut()
            .unwrap()
            .draw(&self.gpu, m, self.compute.as_mut())
            .map_err(|e| e.to_string())?;
        if rebuild {
            self.size = [0, 0];
        }
        Ok(shown)
    }
    #[cfg(trame_device)]
    pub fn quit_requested(&self) -> bool {
        self.compute.as_ref().is_some_and(|c| c.report[0] != 0)
    }
    /// Submit one packet through the persistent graph without acquiring an
    /// image. This shares startup, slot order and diagnostics with normal draw.
    #[cfg(trame_device)]
    pub fn advance(&mut self, m: &Memory) -> std::result::Result<(), String> {
        let compute = self
            .compute
            .as_mut()
            .ok_or("advance requires a compute application")?;
        self.current
            .as_mut()
            .ok_or("advance requires a live renderer")?
            .advance(&self.gpu, m, compute)
            .map_err(|e| e.to_string())
    }
    pub fn finish(mut self, span: Option<std::time::Instant>) -> std::result::Result<(), String> {
        if let Some(s) = &mut self.current {
            s.finish(&self.gpu, self.compute.as_mut())
                .map_err(|e| e.to_string())?;
        }
        if let Some(c) = &mut self.compute {
            // Include first initialization commands, presentation and final
            // queue drain. Exclude pipeline compilation and destruction.
            if let Some(start) = span {
                println!("host run through drain us={}", start.elapsed().as_micros());
            }
            c.finish();
            if self.timing {
                print!("device report");
                for word in &c.report {
                    print!(" {word}");
                }
                println!();
            }
        }
        drop(self);
        device::check_reports().map_err(|e| e.to_string())
    }
}
