//! The Vulkan library, surface, graphics queue and device live longer than
//! all application resources. The window thread owns the device and queue.
use super::*;
use ash::{Entry, ext};
use std::ffi::{CStr, c_void};
use std::sync::atomic::{AtomicUsize, Ordering};
static REPORTS: AtomicUsize = AtomicUsize::new(0);

unsafe extern "system" fn report(
    _severity: vk::DebugUtilsMessageSeverityFlagsEXT,
    _kinds: vk::DebugUtilsMessageTypeFlagsEXT,
    data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    _user: *mut c_void,
) -> vk::Bool32 {
    REPORTS.fetch_add(1, Ordering::Relaxed);
    // SAFETY: Vulkan owns and supplies the NUL-terminated message for
    // the duration of this callback. Do not retain it or unwind across FFI.
    unsafe {
        if !data.is_null() && !(*data).p_message.is_null() {
            use std::io::Write;
            let _ = writeln!(
                std::io::stderr(),
                "Vulkan: {}",
                CStr::from_ptr((*data).p_message).to_string_lossy()
            );
        }
    }
    vk::FALSE
}
pub(super) fn check_reports() -> Result<()> {
    let n = REPORTS.load(Ordering::Relaxed);
    if n == 0 {
        Ok(())
    } else {
        Err(format!("{n} Vulkan validation reports").into())
    }
}
fn check_features(
    v13: &vk::PhysicalDeviceVulkan13Features<'_>,
    int64: bool,
    wide: bool,
) -> Result<()> {
    if v13.dynamic_rendering == 0 || v13.synchronization2 == 0 {
        return Err("dynamic rendering and synchronization2 are required".into());
    }
    if wide && !int64 {
        return Err("compute requires shaderInt64".into());
    }
    Ok(())
}

struct Instance {
    _entry: Entry,
    raw: ash::Instance,
    surface: khr::surface::Instance,
    window: vk::SurfaceKHR,
    debug: Option<(ext::debug_utils::Instance, vk::DebugUtilsMessengerEXT)>,
}
impl Instance {
    unsafe fn open(hwnd: isize, module: isize, validation: bool) -> Result<Self> {
        // SAFETY: caller supplies this process's live window and instance.
        // All enabled names and create-info chains live through each call.
        unsafe {
            let entry = Entry::load()?;
            let application = vk::ApplicationInfo::default()
                .application_name(c"Trame".as_ref())
                .api_version(vk::API_VERSION_1_3);
            let mut extensions = vec![
                khr::surface::NAME.as_ptr(),
                khr::win32_surface::NAME.as_ptr(),
            ];
            let mut layers = vec![];
            if validation {
                extensions.push(ext::debug_utils::NAME.as_ptr());
                extensions.push(ext::validation_features::NAME.as_ptr());
                layers.push(c"VK_LAYER_KHRONOS_validation".as_ptr());
            }
            let flags = [vk::ValidationFeatureEnableEXT::SYNCHRONIZATION_VALIDATION];
            let mut features =
                vk::ValidationFeaturesEXT::default().enabled_validation_features(&flags);
            let mut info = vk::InstanceCreateInfo::default()
                .application_info(&application)
                .enabled_extension_names(&extensions)
                .enabled_layer_names(&layers);
            if validation {
                info = info.push_next(&mut features);
            }
            let raw = entry.create_instance(&info, None)?;
            let surface = khr::surface::Instance::new(&entry, &raw);
            let mut ctx = Self {
                _entry: entry,
                raw,
                surface,
                window: vk::SurfaceKHR::null(),
                debug: None,
            };
            if validation {
                let api = ext::debug_utils::Instance::new(&ctx._entry, &ctx.raw);
                let messenger = api.create_debug_utils_messenger(
                    &vk::DebugUtilsMessengerCreateInfoEXT::default()
                        .message_severity(
                            vk::DebugUtilsMessageSeverityFlagsEXT::ERROR
                                | vk::DebugUtilsMessageSeverityFlagsEXT::WARNING,
                        )
                        .message_type(
                            vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION
                                | vk::DebugUtilsMessageTypeFlagsEXT::GENERAL
                                | vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE,
                        )
                        .pfn_user_callback(Some(report)),
                    None,
                )?;
                ctx.debug = Some((api, messenger));
            }
            let api = khr::win32_surface::Instance::new(&ctx._entry, &ctx.raw);
            ctx.window = api.create_win32_surface(
                &vk::Win32SurfaceCreateInfoKHR::default()
                    .hwnd(hwnd)
                    .hinstance(module),
                None,
            )?;
            Ok(ctx)
        }
    }
    fn select(&self, isa: bool) -> Result<(vk::PhysicalDevice, u32, bool, bool)> {
        let mut rejected = String::new();
        // SAFETY: enumerate only devices from this instance and valid
        // queue family ordinals. Surface is from the same instance.
        unsafe {
            for id in self.raw.enumerate_physical_devices()? {
                let props = self.raw.get_physical_device_properties(id);
                if props.api_version < vk::API_VERSION_1_3 {
                    continue;
                }
                let extensions = self.raw.enumerate_device_extension_properties(id)?;
                let has = |ext: &CStr| {
                    extensions
                        .iter()
                        .any(|e| e.extension_name_as_c_str() == Ok(ext))
                };
                if !has(khr::swapchain::NAME) {
                    continue;
                }
                let mut v13 = vk::PhysicalDeviceVulkan13Features::default();
                let mut isa_feature =
                    vk::PhysicalDevicePipelineExecutablePropertiesFeaturesKHR::default();
                let has_khr = isa && has(khr::pipeline_executable_properties::NAME);
                let mut features = vk::PhysicalDeviceFeatures2::default().push_next(&mut v13);
                if has_khr {
                    features = features.push_next(&mut isa_feature);
                }
                self.raw.get_physical_device_features2(id, &mut features);
                let int64 = features.features.shader_int64 != 0;
                let wide = COMPUTE.is_some_and(|p| p.kernels.iter().any(|k| k.int64));
                if let Err(e) = check_features(&v13, int64, wide) {
                    rejected = e.to_string();
                    continue;
                }
                if let Some(spec) = COMPUTE
                    && let Err(e) = compute::Compute::validate(spec, &props.limits)
                {
                    rejected = e.to_string();
                    continue;
                }
                for (i, q) in self
                    .raw
                    .get_physical_device_queue_family_properties(id)
                    .iter()
                    .enumerate()
                {
                    let required = if COMPUTE.is_some() {
                        vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE
                    } else {
                        vk::QueueFlags::GRAPHICS
                    };
                    if q.queue_flags.contains(required)
                        && self.surface.get_physical_device_surface_support(
                            id,
                            i as u32,
                            self.window,
                        )?
                    {
                        let amd = isa && has(ash::amd::shader_info::NAME);
                        let khr = has_khr && isa_feature.pipeline_executable_info != 0;
                        if isa && !amd && !khr {
                            continue;
                        }
                        println!(
                            "Vulkan device: {} API {}.{}.{} AMD_shader_info={amd} KHR_pipeline_executable_properties={khr}",
                            props.device_name_as_c_str()?.to_string_lossy(),
                            vk::api_version_major(props.api_version),
                            vk::api_version_minor(props.api_version),
                            vk::api_version_patch(props.api_version)
                        );
                        return Ok((id, i as u32, amd, khr));
                    }
                }
            }
        }
        Err(format!("No compatible Vulkan 1.3 graphics/compute and present queue for the requested features: {rejected}").into())
    }
}
impl Drop for Instance {
    fn drop(&mut self) {
        // SAFETY: all device children have been released first.
        unsafe {
            self.surface.destroy_surface(self.window, None);
            if let Some((api, m)) = &self.debug {
                api.destroy_debug_utils_messenger(*m, None);
            }
            self.raw.destroy_instance(None);
        }
    }
}
pub(super) struct Gpu {
    ctx: Instance,
    pub device: ash::Device,
    pub id: vk::PhysicalDevice,
    pub family: u32,
    pub queue: vk::Queue,
    pub swap: khr::swapchain::Device,
    pub memory: vk::PhysicalDeviceMemoryProperties,
    pub amd: Option<ash::amd::shader_info::Device>,
    pub representations: Option<khr::pipeline_executable_properties::Device>,
    pub timestamp_ns: f32,
    pub timestamp_bits: u32,
    pub limits: vk::PhysicalDeviceLimits,
}
impl Gpu {
    pub unsafe fn new(hwnd: isize, module: isize, options: &Options) -> Result<Self> {
        // SAFETY: handles are supplied by the UI thread. Query all optional
        // extensions and features before enabling them on the selected device.
        unsafe {
            let ctx = Instance::open(hwnd, module, options.validation)?;
            let (id, family, amd, khr) = ctx.select(options.isa.is_some())?;
            let priorities = [1.];
            let queues = [vk::DeviceQueueCreateInfo::default()
                .queue_family_index(family)
                .queue_priorities(&priorities)];
            let mut v13 = vk::PhysicalDeviceVulkan13Features::default()
                .dynamic_rendering(true)
                .synchronization2(true);
            let mut capture = vk::PhysicalDevicePipelineExecutablePropertiesFeaturesKHR::default()
                .pipeline_executable_info(khr);
            let mut extensions = vec![khr::swapchain::NAME.as_ptr()];
            if amd {
                extensions.push(ash::amd::shader_info::NAME.as_ptr());
            }
            if khr {
                extensions.push(khr::pipeline_executable_properties::NAME.as_ptr());
            }
            let mut info = vk::DeviceCreateInfo::default()
                .queue_create_infos(&queues)
                .enabled_extension_names(&extensions)
                .push_next(&mut v13);
            let features = vk::PhysicalDeviceFeatures::default()
                .shader_int64(COMPUTE.is_some_and(|p| p.kernels.iter().any(|k| k.int64)));
            info = info.enabled_features(&features);
            if khr {
                info = info.push_next(&mut capture);
            }
            let device = ctx.raw.create_device(id, &info, None)?;
            let queue = device.get_device_queue(family, 0);
            let swap = khr::swapchain::Device::new(&ctx.raw, &device);
            let memory = ctx.raw.get_physical_device_memory_properties(id);
            let amd = amd.then(|| ash::amd::shader_info::Device::new(&ctx.raw, &device));
            let representations =
                khr.then(|| khr::pipeline_executable_properties::Device::new(&ctx.raw, &device));
            let timestamp_bits = ctx.raw.get_physical_device_queue_family_properties(id)
                [family as usize]
                .timestamp_valid_bits;
            let limits = ctx.raw.get_physical_device_properties(id).limits;
            let timestamp_ns = limits.timestamp_period;
            if COMPUTE.is_some() {
                println!(
                    "Vulkan compute limits: groups={:?} local={:?} invocations={} shared={} storage_range={} descriptors={}/{} timestamp_bits={timestamp_bits}",
                    limits.max_compute_work_group_count,
                    limits.max_compute_work_group_size,
                    limits.max_compute_work_group_invocations,
                    limits.max_compute_shared_memory_size,
                    limits.max_storage_buffer_range,
                    limits.max_per_stage_descriptor_storage_buffers,
                    limits.max_descriptor_set_storage_buffers
                );
                for (i, heap) in memory.memory_heaps[..memory.memory_heap_count as usize]
                    .iter()
                    .enumerate()
                {
                    println!(
                        "Vulkan memory heap {i}: bytes={} flags={:?}",
                        heap.size, heap.flags
                    );
                }
            }
            let gpu = Self {
                ctx,
                device,
                id,
                family,
                queue,
                swap,
                memory,
                amd,
                representations,
                timestamp_ns,
                timestamp_bits,
                limits,
            };
            if COMPUTE.is_some() {
                gpu.report_budget("");
            }
            Ok(gpu)
        }
    }
    pub fn report_budget(&self, stage: &str) {
        let ctx = &self.ctx;
        let id = self.id;
        // SAFETY: this physical device belongs to the live instance. Only
        // query the optional property structure on devices advertising it.
        unsafe {
            let budget_available = ctx
                .raw
                .enumerate_device_extension_properties(id)
                .unwrap_or_default()
                .iter()
                .any(|e| e.extension_name_as_c_str() == Ok(ext::memory_budget::NAME));
            if budget_available {
                let mut budget = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
                let mut props =
                    vk::PhysicalDeviceMemoryProperties2::default().push_next(&mut budget);
                ctx.raw
                    .get_physical_device_memory_properties2(id, &mut props);
                for i in 0..self.memory.memory_heap_count as usize {
                    println!(
                        "Vulkan memory heap {i}: budget={} usage={}{stage}",
                        budget.heap_budget[i], budget.heap_usage[i]
                    );
                }
            }
        }
    }
    #[cfg(trame_device)]
    pub fn check_lifecycle(&self) -> Result<()> {
        let spec = COMPUTE.ok_or("lifecycle probe needs a device plan")?;
        let mut limits = self.limits;
        limits.max_memory_allocation_count = 0;
        if Compute::validate(spec, &limits).is_ok() {
            return Err("device accepted an empty allocation budget".into());
        }
        limits = self.limits;
        limits.max_storage_buffer_range = 0;
        if Compute::validate(spec, &limits).is_ok() {
            return Err("device accepted a zero storage buffer range".into());
        }
        let both = vk::PhysicalDeviceVulkan13Features::default()
            .dynamic_rendering(true)
            .synchronization2(true);
        check_features(&both, false, false)?;
        check_features(&both, true, true)?;
        if check_features(&both, false, true).is_ok()
            || check_features(&both.dynamic_rendering(false), true, false).is_ok()
            || check_features(&both.synchronization2(false), true, false).is_ok()
        {
            return Err("device accepted missing required features".into());
        }
        Buffer::check_unavailable_memory(self)?;
        check_reports()?;
        println!("lifecycle rejected missing features, insufficient limits and unavailable memory");
        self.report_budget(" allocated");
        Ok(())
    }
    pub fn format(&self, format: vk::Format, required: vk::FormatFeatureFlags) -> Result<()> {
        // SAFETY: immutable capabilities of this instance's physical device.
        let flags = unsafe {
            self.ctx
                .raw
                .get_physical_device_format_properties(self.id, format)
        }
        .optimal_tiling_features;
        if !flags.contains(required) {
            return Err(format!("missing format capabilities for {format:?}").into());
        }
        Ok(())
    }
    pub fn chain(
        &self,
        size: [u32; 2],
    ) -> Result<(vk::SwapchainKHR, vk::Format, vk::Extent2D, bool)> {
        // SAFETY: the previous swapchain (if any) has been drained and
        // destroyed. All parameters use supported modes and extents.
        unsafe {
            let surface = self.ctx.window;
            let caps = self
                .ctx
                .surface
                .get_physical_device_surface_capabilities(self.id, surface)?;
            let available = self
                .ctx
                .surface
                .get_physical_device_surface_formats(self.id, surface)?;
            let format = available
                .iter()
                .find(|f| {
                    matches!(
                        f.format,
                        vk::Format::B8G8R8A8_UNORM | vk::Format::R8G8B8A8_UNORM
                    ) && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
                })
                .ok_or("no UNORM display format")?;
            let extent = if caps.current_extent.width == u32::MAX {
                vk::Extent2D {
                    width: size[0].clamp(caps.min_image_extent.width, caps.max_image_extent.width),
                    height: size[1]
                        .clamp(caps.min_image_extent.height, caps.max_image_extent.height),
                }
            } else {
                caps.current_extent
            };
            if extent.width == 0 || extent.height == 0 {
                return Err("surface has no extent".into());
            }
            let mut count = caps.min_image_count.max(3);
            if caps.max_image_count != 0 {
                count = count.min(caps.max_image_count);
            }
            let alpha = [
                vk::CompositeAlphaFlagsKHR::OPAQUE,
                vk::CompositeAlphaFlagsKHR::INHERIT,
                vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED,
                vk::CompositeAlphaFlagsKHR::POST_MULTIPLIED,
            ]
            .into_iter()
            .find(|&mode| caps.supported_composite_alpha.contains(mode))
            .ok_or("no composite alpha")?;
            let copyable = cfg!(trame_feedback)
                && caps
                    .supported_usage_flags
                    .contains(vk::ImageUsageFlags::TRANSFER_SRC);
            let mut usage = vk::ImageUsageFlags::COLOR_ATTACHMENT;
            if copyable {
                usage |= vk::ImageUsageFlags::TRANSFER_SRC;
            }
            let info = vk::SwapchainCreateInfoKHR::default()
                .surface(surface)
                .min_image_count(count)
                .image_format(format.format)
                .image_color_space(format.color_space)
                .image_extent(extent)
                .image_array_layers(1)
                .image_usage(usage)
                .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
                .pre_transform(caps.current_transform)
                .composite_alpha(alpha)
                .present_mode(vk::PresentModeKHR::FIFO)
                .clipped(true);
            Ok((
                self.swap.create_swapchain(&info, None)?,
                format.format,
                extent,
                copyable,
            ))
        }
    }
    pub fn memory_type(&self, mask: u32, required: vk::MemoryPropertyFlags) -> Result<u32> {
        let mut fallback = None;
        for i in 0..self.memory.memory_type_count {
            let flags = self.memory.memory_types[i as usize].property_flags;
            if mask & (1 << i) != 0 && flags.contains(required) {
                if flags.contains(vk::MemoryPropertyFlags::DEVICE_LOCAL) {
                    return Ok(i);
                }
                fallback = Some(i);
            }
        }
        fallback.ok_or("no compatible memory type".into())
    }
}
impl Drop for Gpu {
    fn drop(&mut self) {
        // SAFETY: resources have completed and been destroyed. This owns
        // the only remaining device handle. The instance drops next.
        unsafe {
            self.device.destroy_device(None);
        }
    }
}
