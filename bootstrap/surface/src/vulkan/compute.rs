//! Persistent, application-independent compute graph. One queue owns all state;
//! only packets, font metrics and the bounded diagnostic record cross the host.
use super::*;
use std::ffi::CString;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use vk::{AccessFlags2 as Access, PipelineStageFlags2 as Stage};

const SAMPLES: usize = 16_384;

struct PacketSlot {
    uploads: Vec<(usize, Buffer)>,
    readback: Buffer,
    pending: bool,
    kernels: Vec<usize>,
    rendered: bool,
}

pub(super) struct Compute {
    d: ash::Device,
    spec: &'static ComputePlan,
    pub buffers: Vec<Buffer>,
    slots: Vec<PacketSlot>,
    set_layout: vk::DescriptorSetLayout,
    descriptor_pool: vk::DescriptorPool,
    layout: vk::PipelineLayout,
    sets: [vk::DescriptorSet; SLOTS],
    pipelines: Vec<vk::Pipeline>,
    initialized: bool,
    pub report: Vec<i32>,
    query: vk::QueryPool,
    stride: u32,
    values: Vec<u64>,
    samples: Vec<Vec<u64>>,
    dropped: Vec<usize>,
    stage_timestamps: bool,
    per_kernel: bool,
    kernel_ticks: Vec<Option<u128>>,
    print_samples: bool,
    retired: u64,
}

// Aggregate only dispatches issued in this submission. Some(0) distinguishes
// a zero-duration command from an absent kernel, such as a startup entry.
fn collect_kernel_ticks(
    totals: &mut [Option<u128>],
    kernels: &[usize],
    timestamps: &[u64],
    mask: u64,
) {
    totals.fill(None);
    for (i, &scope) in kernels.iter().enumerate() {
        let start = timestamps[i * 2];
        let ticks = timestamps[i * 2 + 1].wrapping_sub(start) & mask;
        *totals[scope].get_or_insert(0) += u128::from(ticks);
    }
}

fn bytes(slot: usize) -> Result<usize> {
    LENGTHS
        .get(slot)
        .and_then(|n| n.checked_mul(4))
        .filter(|&n| n > 0)
        .ok_or_else(|| format!("invalid compute buffer slot {slot}").into())
}

/// A broad dependency intentionally includes readers, including prior graphics
/// and indirect reads. All authoritative storage has one queue owner.
fn barrier(
    d: &ash::Device,
    cmd: vk::CommandBuffer,
    src: Stage,
    reads: Access,
    dst: Stage,
    writes: Access,
) {
    let memory = [vk::MemoryBarrier2::default()
        .src_stage_mask(src)
        .src_access_mask(reads)
        .dst_stage_mask(dst)
        .dst_access_mask(writes)];
    // SAFETY: this command buffer is recording outside a rendering instance.
    unsafe {
        d.cmd_pipeline_barrier2(cmd, &vk::DependencyInfo::default().memory_barriers(&memory));
    }
}

fn make_pipeline(
    d: &ash::Device,
    layout: vk::PipelineLayout,
    k: Kernel,
    quick: bool,
) -> Result<vk::Pipeline> {
    let name = CString::new(k.name)?;
    let words = ash::util::read_spv(&mut std::io::Cursor::new(k.code))?;
    let flags = if quick {
        vk::PipelineCreateFlags::DISABLE_OPTIMIZATION
    } else {
        vk::PipelineCreateFlags::empty()
    };
    // SAFETY: compiler-validated code, an immutable layout shared through
    // scoped joins, a private module and no shared external pipeline cache.
    unsafe {
        let module =
            d.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&words), None)?;
        let info = [vk::ComputePipelineCreateInfo::default()
            .flags(flags)
            .layout(layout)
            .stage(
                vk::PipelineShaderStageCreateInfo::default()
                    .stage(vk::ShaderStageFlags::COMPUTE)
                    .module(module)
                    .name(&name),
            )];
        let result = d.create_compute_pipelines(vk::PipelineCache::null(), &info, None);
        d.destroy_shader_module(module, None);
        match result {
            Ok(pipelines) => Ok(pipelines[0]),
            Err((partial, e)) => {
                for p in partial {
                    d.destroy_pipeline(p, None);
                }
                Err(format!("compute kernel {}: {e}", k.name).into())
            }
        }
    }
}

impl Compute {
    pub fn new(g: &Gpu, spec: &'static ComputePlan, options: &Options) -> Result<Self> {
        let timing = options.probe.is_some();
        #[cfg(trame_device)]
        let per_kernel = timing && !options.frame_times;
        #[cfg(not(trame_device))]
        let per_kernel = false;
        Self::validate(spec, &g.limits)?;
        let dispatches = spec
            .startup
            .len()
            .checked_add(spec.frame.len())
            .ok_or("compute graph is too large")?;
        let detailed_dispatches = if per_kernel { dispatches } else { 0 };
        let stride = u32::try_from(
            detailed_dispatches
                .checked_mul(2)
                .and_then(|n| n.checked_add(6))
                .ok_or("compute query count overflow")?,
        )?;
        stride
            .checked_mul(SLOTS as u32)
            .ok_or("compute query count overflow")?;
        let profiled = timing && g.timestamp_bits > 0;
        #[cfg(trame_device)]
        let aggregate = options.kernel_totals;
        #[cfg(not(trame_device))]
        let aggregate = false;
        let mut c = Self {
            d: g.device.clone(),
            spec,
            buffers: Vec::with_capacity(LENGTHS.len()),
            slots: Vec::with_capacity(SLOTS),
            set_layout: vk::DescriptorSetLayout::null(),
            descriptor_pool: vk::DescriptorPool::null(),
            layout: vk::PipelineLayout::null(),
            sets: [vk::DescriptorSet::null(); SLOTS],
            pipelines: Vec::with_capacity(spec.kernels.len()),
            initialized: false,
            per_kernel,
            kernel_ticks: if aggregate && profiled && per_kernel {
                vec![None; spec.kernels.len()]
            } else {
                vec![]
            },
            print_samples: options.samples,
            retired: 0,
            report: vec![0; LENGTHS[spec.report]],
            query: vk::QueryPool::null(),
            stride,
            values: if profiled {
                vec![0; stride as usize]
            } else {
                vec![]
            },
            samples: if profiled {
                (0..spec.kernels.len() + 4)
                    .map(|i| {
                        Vec::with_capacity(if i < spec.kernels.len() && !per_kernel {
                            0
                        } else {
                            SAMPLES
                        })
                    })
                    .collect()
            } else {
                vec![]
            },
            dropped: if profiled {
                vec![0; spec.kernels.len() + 4]
            } else {
                vec![]
            },
            stage_timestamps: g.limits.timestamp_compute_and_graphics != 0,
        };
        let usage = vk::BufferUsageFlags::STORAGE_BUFFER
            | vk::BufferUsageFlags::INDIRECT_BUFFER
            | vk::BufferUsageFlags::TRANSFER_SRC
            | vk::BufferUsageFlags::TRANSFER_DST;
        for i in 0..LENGTHS.len() {
            let size = bytes(i)?;
            c.buffers.push(
                Buffer::local(g, size, usage)
                    .map_err(|e| format!("compute buffer {i} ({size} bytes): {e}"))?,
            );
        }
        for _ in 0..SLOTS {
            let mut uploads = Vec::with_capacity(2);
            uploads.push((
                EVENTS,
                Buffer::host(g, bytes(EVENTS)?, vk::BufferUsageFlags::TRANSFER_SRC)?,
            ));
            if let Some(b) = METRICS {
                uploads.push((
                    b,
                    Buffer::host(g, bytes(b)?, vk::BufferUsageFlags::TRANSFER_SRC)?,
                ));
            }
            c.slots.push(PacketSlot {
                uploads,
                readback: Buffer::host(
                    g,
                    bytes(spec.report)?
                        .checked_add(4)
                        .ok_or("report size overflow")?,
                    vk::BufferUsageFlags::TRANSFER_DST,
                )?,
                pending: false,
                kernels: Vec::with_capacity(if profiled { detailed_dispatches } else { 0 }),
                rendered: false,
            });
        }
        let bindings: Vec<_> = (0..LENGTHS.len())
            .map(|i| {
                vk::DescriptorSetLayoutBinding::default()
                    .binding(i as u32)
                    .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::COMPUTE)
            })
            .collect();
        // SAFETY: handles are retained immediately for partial-creation teardown.
        unsafe {
            c.set_layout = c.d.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                None,
            )?;
            c.layout = c.d.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&[c.set_layout]),
                None,
            )?;
            let sizes = [vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::STORAGE_BUFFER)
                .descriptor_count((LENGTHS.len() * SLOTS) as u32)];
            c.descriptor_pool = c.d.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .max_sets(SLOTS as u32)
                    .pool_sizes(&sizes),
                None,
            )?;
            let sets = c.d.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(c.descriptor_pool)
                    .set_layouts(&[c.set_layout; SLOTS]),
            )?;
            c.sets.copy_from_slice(&sets);
            for set in c.sets {
                for (i, b) in c.buffers.iter().enumerate() {
                    let info = [vk::DescriptorBufferInfo::default()
                        .buffer(b.handle)
                        .range(bytes(i)? as u64)];
                    c.d.update_descriptor_sets(
                        &[vk::WriteDescriptorSet::default()
                            .dst_set(set)
                            .dst_binding(i as u32)
                            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                            .buffer_info(&info)],
                        &[],
                    );
                }
            }
            if profiled {
                c.query = c.d.create_query_pool(
                    &vk::QueryPoolCreateInfo::default()
                        .query_type(vk::QueryType::TIMESTAMP)
                        .query_count(stride * SLOTS as u32),
                    None,
                )?;
            }
        }
        #[cfg(trame_device)]
        let quick = options.fast_compile;
        #[cfg(not(trame_device))]
        let quick = false;
        c.compile(timing, quick)?;
        Ok(c)
    }

    fn compile(&mut self, timing: bool, quick: bool) -> Result<()> {
        use std::{sync::mpsc, thread, time::Duration};
        let kernels = self.spec.kernels;
        let mut order: Vec<_> = (0..kernels.len()).collect();
        // Start larger modules early. Store each pipeline by its plan index,
        // never by completion order. Workers have no queue or command access.
        order.sort_by_key(|&i| std::cmp::Reverse(kernels[i].code.len()));
        let workers = thread::available_parallelism()
            .map_or(1, usize::from)
            .min(3)
            .min(kernels.len());
        let next = AtomicUsize::new(0);
        let stop = AtomicBool::new(false);
        let layout = self.layout;
        let d = &self.d;
        let (send, received) = mpsc::channel();
        self.pipelines.resize(kernels.len(), vk::Pipeline::null());
        if timing {
            eprintln!("Vulkan pipeline workers={workers} disable_optimization={quick}");
        }
        let mut completed = 0;
        let mut error = None;
        thread::scope(|scope| {
            let (order, next, stop) = (&order, &next, &stop);
            for _ in 0..workers {
                let out = send.clone();
                let worker = thread::Builder::new().spawn_scoped(scope, move || {
                    while !stop.load(Ordering::Acquire) {
                        let Some(&i) = order.get(next.fetch_add(1, Ordering::Relaxed)) else {
                            break;
                        };
                        let k = kernels[i];
                        if timing {
                            eprintln!("Vulkan pipeline {} bytes={}", k.name, k.code.len());
                        }
                        let start = std::time::Instant::now();
                        let result = make_pipeline(d, layout, k, quick).map_err(|e| e.to_string());
                        if result.is_err() {
                            stop.store(true, Ordering::Release);
                        } else if timing {
                            eprintln!(
                                "Vulkan created {} us={}",
                                k.name,
                                start.elapsed().as_micros()
                            );
                        }
                        if let Err(mpsc::SendError((_, Ok(p)))) = out.send((i, result)) {
                            // SAFETY: the receiver never acquired this pipeline.
                            unsafe {
                                d.destroy_pipeline(p, None);
                            }
                            break;
                        }
                    }
                });
                if let Err(e) = worker {
                    stop.store(true, Ordering::Release);
                    error = Some(e.to_string());
                    break;
                }
            }
            drop(send);
            // Keep draining on cancellation or failure. Every success belongs
            // to Compute::drop before the shared pipeline layout is destroyed.
            loop {
                match received.recv_timeout(Duration::from_millis(32)) {
                    Ok((i, Ok(p))) => {
                        self.pipelines[i] = p;
                        completed += 1;
                    }
                    Ok((_, Err(e))) => {
                        error.get_or_insert(e);
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => (),
                }
                #[cfg(trame_device)]
                if !crate::platform::loading::update(completed) {
                    stop.store(true, Ordering::Release);
                    error.get_or_insert_with(|| "launch cancelled".to_owned());
                }
            }
        });
        if let Some(reason) = error {
            return Err(reason.into());
        }
        if completed != kernels.len() {
            return Err("incomplete pipeline construction".into());
        }
        Ok(())
    }

    pub fn validate(spec: &ComputePlan, l: &vk::PhysicalDeviceLimits) -> Result<()> {
        let allocation_count = LENGTHS
            .len()
            .checked_add(SLOTS * (2 + usize::from(METRICS.is_some())))
            .and_then(|n| n.checked_add(IMAGES.len()))
            .ok_or("compute allocation count overflow")?;
        if allocation_count > l.max_memory_allocation_count as usize {
            return Err(format!("compute requires at least {allocation_count} allocations; maxMemoryAllocationCount is {}",
                l.max_memory_allocation_count).into());
        }
        let descriptor_count = LENGTHS
            .len()
            .checked_mul(SLOTS)
            .and_then(|n| u32::try_from(n).ok())
            .ok_or("compute descriptor count overflow")?;
        if descriptor_count == 0 {
            return Err("compute requires storage buffers".into());
        }
        if LENGTHS.len() > l.max_per_stage_descriptor_storage_buffers as usize
            || LENGTHS.len() > l.max_descriptor_set_storage_buffers as usize
            || LENGTHS.len() > l.max_per_stage_resources as usize
        {
            return Err(format!("compute requires {} storage descriptors; device stage/set/resource limits are {}/{}/{}",
                LENGTHS.len(), l.max_per_stage_descriptor_storage_buffers, l.max_descriptor_set_storage_buffers,
                l.max_per_stage_resources).into());
        }
        for i in 0..LENGTHS.len() {
            if bytes(i)? as u64 > u64::from(l.max_storage_buffer_range) {
                return Err(format!(
                    "compute buffer {i}: {} bytes exceeds maxStorageBufferRange {}",
                    bytes(i)?,
                    l.max_storage_buffer_range
                )
                .into());
            }
        }
        let graphics_words = BINDINGS
            .iter()
            .filter(|b| matches!(b, Binding::Words(_)))
            .count();
        let graphics_images = BINDINGS.len() - graphics_words;
        if graphics_words > l.max_per_stage_descriptor_storage_buffers as usize
            || graphics_words > l.max_descriptor_set_storage_buffers as usize
            || graphics_images > l.max_per_stage_descriptor_sampled_images as usize
            || graphics_images > l.max_per_stage_descriptor_samplers as usize
            || graphics_images > l.max_descriptor_set_sampled_images as usize
            || graphics_images > l.max_descriptor_set_samplers as usize
            || BINDINGS.len() > l.max_per_stage_resources as usize
        {
            return Err(
                "compute graphics bindings exceed device storage/image/sampler descriptor limits"
                    .into(),
            );
        }
        for binding in BINDINGS {
            match *binding {
                Binding::Words(b) => {
                    bytes(b)?;
                }
                Binding::Image(i) if i >= IMAGES.len() => {
                    return Err("invalid graphics image binding".into());
                }
                Binding::Image(_) => {}
            }
        }
        bytes(EVENTS)?;
        if let Some(b) = METRICS {
            bytes(b)?;
            if b == EVENTS {
                return Err("compute event and metrics buffers must be distinct".into());
            }
        }
        bytes(spec.report)?;
        bytes(spec.indirect)?;
        if spec.report == spec.indirect
            || spec.report == EVENTS
            || Some(spec.report) == METRICS
            || spec.indirect == EVENTS
            || Some(spec.indirect) == METRICS
        {
            return Err(
                "compute report, private indirect and upload buffers must be distinct".into(),
            );
        }
        let indirect_words = LENGTHS[spec.indirect] - 1;
        let mut dynamic = 0u32;
        for p in PASSES {
            if p.instances.is_some() {
                dynamic = dynamic.checked_add(1).ok_or("draw count overflow")?;
            }
        }
        let draw_end = spec
            .draw_base
            .checked_add(dynamic.checked_mul(4).ok_or("draw offset overflow")?)
            .ok_or("draw offset overflow")?;
        if draw_end as usize > indirect_words {
            return Err("draw arguments exceed private indirect buffer".into());
        }
        for k in spec.kernels {
            let invocations = k
                .local
                .into_iter()
                .try_fold(1u64, |a, b| a.checked_mul(u64::from(b)))
                .ok_or("workgroup invocation overflow")?;
            if k.local.contains(&0)
                || k.local
                    .iter()
                    .zip(l.max_compute_work_group_size)
                    .any(|(&n, max)| n > max)
                || invocations > u64::from(l.max_compute_work_group_invocations)
                || u64::from(k.shared_words) * 4 > u64::from(l.max_compute_shared_memory_size)
            {
                return Err(format!(
                    "compute kernel {} exceeds device workgroup/shared-memory limits",
                    k.name
                )
                .into());
            }
        }
        for dispatch in spec.startup.iter().chain(spec.frame) {
            if dispatch.kernel >= spec.kernels.len() {
                return Err("invalid compute kernel index".into());
            }
            if dispatch
                .groups
                .iter()
                .zip(l.max_compute_work_group_count)
                .any(|(&n, max)| n > max)
            {
                return Err(format!(
                    "compute dispatch {} exceeds maxComputeWorkGroupCount {:?}",
                    spec.kernels[dispatch.kernel].name, l.max_compute_work_group_count
                )
                .into());
            }
            if let Some(offset) = dispatch.indirect
                && offset as usize + 3 > indirect_words
            {
                return Err("dispatch arguments exceed private indirect buffer".into());
            }
        }
        Ok(())
    }

    pub fn upload(&mut self, slot: usize, m: &Memory) {
        debug_assert!(!self.slots[slot].pending);
        for (b, buffer) in &mut self.slots[slot].uploads {
            // SAFETY: caller retired this slot before touching its coherent maps.
            unsafe {
                buffer.upload(m[*b].as_flattened());
            }
        }
    }

    fn stamp(&self, cmd: vk::CommandBuffer, slot: usize, offset: u32, stage: Stage) {
        if self.query != vk::QueryPool::null() {
            // SAFETY: the slot's query range is retired before resetting/reuse.
            unsafe {
                self.d.cmd_write_timestamp2(
                    cmd,
                    stage,
                    self.query,
                    self.stride * slot as u32 + offset,
                );
            }
        }
    }

    // Timestamp writes alone order only their preceding scope. Keep the
    // following measured work behind the start query as well, only in probes.
    fn start_scope(&self, cmd: vk::CommandBuffer, slot: usize, offset: u32, stage: Stage) {
        if self.query != vk::QueryPool::null() {
            self.stamp(cmd, slot, offset, stage);
            barrier(
                &self.d,
                cmd,
                Stage::ALL_COMMANDS,
                Access::empty(),
                Stage::ALL_COMMANDS,
                Access::empty(),
            );
        }
    }

    pub fn before(&mut self, cmd: vk::CommandBuffer, slot: usize) {
        let d = &self.d;
        if self.query != vk::QueryPool::null() {
            // SAFETY: this slot has no outstanding query consumers.
            unsafe {
                d.cmd_reset_query_pool(cmd, self.query, self.stride * slot as u32, self.stride);
            }
            self.slots[slot].kernels.clear();
            self.slots[slot].rendered = false;
        }
        self.stamp(cmd, slot, 0, Stage::TOP_OF_PIPE);
        barrier(
            d,
            cmd,
            Stage::ALL_COMMANDS,
            Access::MEMORY_READ | Access::MEMORY_WRITE,
            Stage::ALL_COMMANDS,
            Access::MEMORY_READ | Access::MEMORY_WRITE,
        );
        // Unlike the submission-span timestamp above, this starts after the
        // cross-frame dependency has drained every prior shared-state reader.
        // BOTTOM also works on devices lacking full-stage timestamp support.
        self.start_scope(cmd, slot, 2, Stage::BOTTOM_OF_PIPE);
        // SAFETY: storage sizes are nonzero word multiples. First initialization
        // is recorded only until the first successful submission.
        unsafe {
            if !self.initialized {
                for (i, b) in self.buffers.iter().enumerate() {
                    d.cmd_fill_buffer(cmd, b.handle, 0, (LENGTHS[i] * 4) as u64, 0);
                }
                barrier(
                    d,
                    cmd,
                    Stage::ALL_TRANSFER,
                    Access::TRANSFER_WRITE,
                    Stage::ALL_TRANSFER,
                    Access::TRANSFER_WRITE,
                );
            }
            for (b, upload) in &self.slots[slot].uploads {
                let copy = [vk::BufferCopy::default().size((LENGTHS[*b] * 4) as u64)];
                d.cmd_copy_buffer(cmd, upload.handle, self.buffers[*b].handle, &copy);
            }
        }
        barrier(
            d,
            cmd,
            Stage::ALL_TRANSFER,
            Access::TRANSFER_WRITE,
            Stage::COMPUTE_SHADER
                | Stage::VERTEX_SHADER
                | Stage::FRAGMENT_SHADER
                | Stage::DRAW_INDIRECT,
            Access::SHADER_STORAGE_READ
                | Access::SHADER_STORAGE_WRITE
                | Access::INDIRECT_COMMAND_READ,
        );
        // SAFETY: every kernel uses the immutable set-0 storage layout.
        unsafe {
            d.cmd_bind_descriptor_sets(
                cmd,
                vk::PipelineBindPoint::COMPUTE,
                self.layout,
                0,
                &[self.sets[slot]],
                &[],
            );
        }
        let mut position = 0u32;
        if !self.initialized {
            for dispatch in self.spec.startup {
                self.dispatch(cmd, slot, *dispatch, &mut position);
            }
        }
        for dispatch in self.spec.frame {
            self.dispatch(cmd, slot, *dispatch, &mut position);
        }
        barrier(
            &self.d,
            cmd,
            Stage::COMPUTE_SHADER,
            Access::SHADER_STORAGE_READ | Access::SHADER_STORAGE_WRITE,
            Stage::VERTEX_SHADER
                | Stage::FRAGMENT_SHADER
                | Stage::DRAW_INDIRECT
                | Stage::ALL_TRANSFER,
            Access::SHADER_STORAGE_READ | Access::INDIRECT_COMMAND_READ | Access::TRANSFER_READ,
        );
    }

    fn dispatch(
        &mut self,
        cmd: vk::CommandBuffer,
        slot: usize,
        dispatch: Dispatch,
        position: &mut u32,
    ) {
        let stage = if self.stage_timestamps {
            Stage::COMPUTE_SHADER
        } else {
            Stage::BOTTOM_OF_PIPE
        };
        if self.per_kernel {
            self.start_scope(cmd, slot, 6 + 2 * *position, stage);
        }
        // SAFETY: static direct sizes and private indirect offsets are checked at
        // construction. Compiler instrumentation bounds all GPU-written counts.
        unsafe {
            self.d.cmd_bind_pipeline(
                cmd,
                vk::PipelineBindPoint::COMPUTE,
                self.pipelines[dispatch.kernel],
            );
            if let Some(word) = dispatch.indirect {
                self.d.cmd_dispatch_indirect(
                    cmd,
                    self.buffers[self.spec.indirect].handle,
                    u64::from(word) * 4,
                );
            } else {
                self.d.cmd_dispatch(
                    cmd,
                    dispatch.groups[0],
                    dispatch.groups[1],
                    dispatch.groups[2],
                );
            }
        }
        if self.per_kernel && self.query != vk::QueryPool::null() {
            self.stamp(cmd, slot, 7 + 2 * *position, stage);
            self.slots[slot].kernels.push(dispatch.kernel);
        }
        *position += 1;
        barrier(
            &self.d,
            cmd,
            Stage::COMPUTE_SHADER | Stage::DRAW_INDIRECT,
            Access::SHADER_STORAGE_READ
                | Access::SHADER_STORAGE_WRITE
                | Access::INDIRECT_COMMAND_READ,
            Stage::COMPUTE_SHADER | Stage::DRAW_INDIRECT,
            Access::SHADER_STORAGE_READ
                | Access::SHADER_STORAGE_WRITE
                | Access::INDIRECT_COMMAND_READ,
        );
    }

    pub fn graphics_start(&mut self, cmd: vk::CommandBuffer, slot: usize) {
        if self.query != vk::QueryPool::null() {
            self.slots[slot].rendered = true;
        }
        let stage = if self.stage_timestamps {
            Stage::VERTEX_SHADER
        } else {
            Stage::BOTTOM_OF_PIPE
        };
        self.start_scope(cmd, slot, 4, stage);
    }
    pub fn graphics_end(&self, cmd: vk::CommandBuffer, slot: usize) {
        // Rendering can include intervening mip transfers, so include all of
        // the graphics graph rather than only color-attachment execution.
        self.stamp(cmd, slot, 5, Stage::BOTTOM_OF_PIPE);
    }
    pub fn after(&self, cmd: vk::CommandBuffer, slot: usize) {
        barrier(
            &self.d,
            cmd,
            Stage::ALL_COMMANDS,
            Access::MEMORY_WRITE | Access::MEMORY_READ,
            Stage::ALL_TRANSFER,
            Access::TRANSFER_READ | Access::TRANSFER_WRITE,
        );
        let report_bytes = (LENGTHS[self.spec.report] * 4) as u64;
        // SAFETY: bounded readback contains exactly the report and one private
        // fault word, never the authoritative simulation or draw buffers.
        unsafe {
            self.d.cmd_copy_buffer(
                cmd,
                self.buffers[self.spec.report].handle,
                self.slots[slot].readback.handle,
                &[vk::BufferCopy::default().size(report_bytes)],
            );
            self.d.cmd_copy_buffer(
                cmd,
                self.buffers[self.spec.indirect].handle,
                self.slots[slot].readback.handle,
                &[vk::BufferCopy::default()
                    .src_offset(((LENGTHS[self.spec.indirect] - 1) * 4) as u64)
                    .dst_offset(report_bytes)
                    .size(4)],
            );
        }
        barrier(
            &self.d,
            cmd,
            Stage::ALL_TRANSFER,
            Access::TRANSFER_WRITE,
            Stage::HOST,
            Access::HOST_READ,
        );
        self.stamp(cmd, slot, 3, Stage::BOTTOM_OF_PIPE);
        self.stamp(cmd, slot, 1, Stage::BOTTOM_OF_PIPE);
    }
    pub fn submitted(&mut self, slot: usize) {
        self.initialized = true;
        self.slots[slot].pending = true;
    }
    pub fn collect(&mut self, g: &Gpu, slot: usize) -> Result<Option<GpuFrame>> {
        if !self.slots[slot].pending {
            return Ok(None);
        }
        self.slots[slot].pending = false;
        let readback = &self.slots[slot].readback;
        // SAFETY: caller waited for this slot's fence or drained the queue.
        unsafe {
            let fault = readback.word(self.report.len());
            if fault != 0 {
                return Err(format!("device compute fault mask {:#010x}", fault as u32).into());
            }
            for (i, word) in self.report.iter_mut().enumerate() {
                *word = readback.word(i);
            }
        }
        if self.print_samples {
            use std::io::Write;
            let mut out = std::io::stdout().lock();
            write!(out, "retired {}", self.retired)?;
            for word in &self.report {
                write!(out, " {word}")?;
            }
            writeln!(out)?;
        }
        let mut frame = GpuFrame {
            index: self.retired,
            rendered: self.slots[slot].rendered,
            ..Default::default()
        };
        self.retired = self.retired.wrapping_add(1);
        if self.query != vk::QueryPool::null() {
            let count = 6 + self.slots[slot].kernels.len() * 2;
            // SAFETY: every requested query was written by the retired submission.
            unsafe {
                let base = self.stride * slot as u32;
                let flags = vk::QueryResultFlags::TYPE_64 | vk::QueryResultFlags::WAIT;
                if self.slots[slot].rendered {
                    self.d.get_query_pool_results(
                        self.query,
                        base,
                        &mut self.values[..count],
                        flags,
                    )?;
                } else {
                    // A compute-only submission never writes graphics queries.
                    self.d.get_query_pool_results(
                        self.query,
                        base,
                        &mut self.values[..4],
                        flags,
                    )?;
                    if count > 6 {
                        self.d.get_query_pool_results(
                            self.query,
                            base + 6,
                            &mut self.values[6..count],
                            flags,
                        )?;
                    }
                }
            }
            let scopes = self.spec.kernels.len();
            self.sample(g, scopes, 2, 3);
            if self.slots[slot].rendered {
                self.sample(g, scopes + 1, 4, 5);
            }
            self.sample(g, scopes + 2, 0, 1);
            self.sample(g, scopes + 3, 0, 2);
            if self.kernel_ticks.is_empty() {
                for i in 0..self.slots[slot].kernels.len() {
                    self.sample(g, self.slots[slot].kernels[i], 6 + i * 2, 7 + i * 2);
                }
            } else {
                collect_kernel_ticks(
                    &mut self.kernel_ticks,
                    &self.slots[slot].kernels,
                    &self.values[6..count],
                    u64::MAX >> (64 - g.timestamp_bits),
                );
                for i in 0..self.kernel_ticks.len() {
                    if let Some(ticks) = self.kernel_ticks[i] {
                        let us = (ticks as f64 * f64::from(g.timestamp_ns) / 1000.) as u64;
                        self.retain_sample(i, us);
                    }
                }
            }
            frame.available = true;
            frame.execution_us = self.duration(g, 2, 3);
            frame.graphics_us = if frame.rendered {
                self.duration(g, 4, 5)
            } else {
                0
            };
            frame.submission_us = self.duration(g, 0, 1);
            frame.queue_us = self.duration(g, 0, 2);
            frame.end_tick = self.values[3];
        }
        Ok(Some(frame))
    }
    fn duration(&self, g: &Gpu, first: usize, last: usize) -> u64 {
        let mask = u64::MAX >> (64 - g.timestamp_bits);
        let delta = self.values[last].wrapping_sub(self.values[first]) & mask;
        (delta as f64 * f64::from(g.timestamp_ns) / 1000.) as u64
    }
    fn sample(&mut self, g: &Gpu, scope: usize, first: usize, last: usize) {
        self.retain_sample(scope, self.duration(g, first, last));
    }
    fn retain_sample(&mut self, scope: usize, us: u64) {
        if self.samples[scope].len() < SAMPLES {
            self.samples[scope].push(us);
        } else {
            self.dropped[scope] += 1;
        }
    }
    pub fn finish(&mut self) {
        for (i, times) in self.samples.iter_mut().enumerate() {
            let name = if i < self.spec.kernels.len() {
                self.spec.kernels[i].name
            } else if i == self.spec.kernels.len() {
                "frame execution"
            } else if i == self.spec.kernels.len() + 1 {
                "graphics"
            } else if i == self.spec.kernels.len() + 2 {
                "submission span"
            } else {
                "prior queue work"
            };
            if i == self.spec.kernels.len() {
                let total: u128 = times.iter().map(|&v| u128::from(v)).sum();
                println!("GPU frame total n={} us={total}", times.len());
            }
            let scope = if !self.kernel_ticks.is_empty() && i < self.spec.kernels.len() {
                // Emit only complete series and do it after the queue drains,
                // before percentile sorting destroys submission order.
                if self.print_samples && self.dropped[i] == 0 && times.len() as u64 == self.retired
                {
                    for (chunk, values) in times.chunks(128).enumerate() {
                        let mut line = format!("kernel_us {name} {}", chunk * 128);
                        for v in values {
                            use std::fmt::Write;
                            write!(line, " {v}").unwrap();
                        }
                        println!("{line}");
                    }
                }
                format!("GPU kernel total {name}")
            } else {
                format!("GPU {name}")
            };
            stats(&scope, times);
            if self.dropped[i] > 0 {
                println!("{scope}: {} timing samples dropped", self.dropped[i]);
            }
        }
    }
    pub fn indirect(&self) -> vk::Buffer {
        self.buffers[self.spec.indirect].handle
    }
    pub fn draw_base(&self) -> u64 {
        u64::from(self.spec.draw_base) * 4
    }
}

impl Drop for Compute {
    fn drop(&mut self) {
        // SAFETY: renderer releases surfaces before compute and the device last.
        // This wait also covers error exits after a successful queue submission.
        unsafe {
            let _ = self.d.device_wait_idle();
            self.d.destroy_query_pool(self.query, None);
            for &p in &self.pipelines {
                self.d.destroy_pipeline(p, None);
            }
            self.d.destroy_descriptor_pool(self.descriptor_pool, None);
            self.d.destroy_pipeline_layout(self.layout, None);
            self.d.destroy_descriptor_set_layout(self.set_layout, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::collect_kernel_ticks;

    #[test]
    fn totals_distinguish_zero_and_absent_and_wrap_before_summing() {
        let mut totals = [None; 3];
        collect_kernel_ticks(&mut totals, &[2, 0, 2], &[255, 2, 4, 4, 19, 28], 255);
        assert_eq!(totals, [Some(0), None, Some(12)]);
        collect_kernel_ticks(&mut totals, &[1, 1], &[0, u64::MAX, 0, 2], u64::MAX);
        assert_eq!(totals, [None, Some((1u128 << 64) + 1), None]);
        collect_kernel_ticks(&mut totals, &[], &[], u64::MAX);
        assert_eq!(totals, [None; 3]);
    }
}
