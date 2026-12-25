//! Dedicated allocations are created only at surface setup or resize.
//! Each in-flight slot gets its own persistently mapped, coherent buffers.
use super::*;

pub(super) struct Buffer {
    device: ash::Device,
    pub handle: vk::Buffer,
    memory: vk::DeviceMemory,
    size: usize,
    mapped: *mut u8,
}
impl Buffer {
    pub fn host(g: &Gpu, size: usize, usage: vk::BufferUsageFlags) -> Result<Self> {
        Self::allocate(
            g,
            size,
            usage,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            true,
        )
    }
    pub fn local(g: &Gpu, size: usize, usage: vk::BufferUsageFlags) -> Result<Self> {
        Self::allocate(g, size, usage, vk::MemoryPropertyFlags::DEVICE_LOCAL, false)
    }
    #[cfg(trame_device)]
    pub fn check_unavailable_memory(g: &Gpu) -> Result<()> {
        // Use the ordinary create, requirements, selection and Drop path.
        // This impossible filter is host-only. Vulkan sees a valid small
        // buffer and never receives invalid flags or an excessive request.
        let unavailable = vk::MemoryPropertyFlags::from_raw(u32::MAX);
        match Self::allocate(
            g,
            4,
            vk::BufferUsageFlags::STORAGE_BUFFER,
            unavailable,
            false,
        ) {
            Err(e) if e.to_string() == "no compatible memory type" => Ok(()),
            Err(e) => Err(e),
            Ok(_) => Err("expected memory type selection to reject the buffer".into()),
        }
    }
    fn allocate(
        g: &Gpu,
        size: usize,
        usage: vk::BufferUsageFlags,
        properties: vk::MemoryPropertyFlags,
        mapped: bool,
    ) -> Result<Self> {
        if size == 0 {
            return Err("zero-sized Vulkan buffer".into());
        }
        // SAFETY: Vulkan returns the full memory requirement and compatible
        // mask for this buffer. The map covers exactly the buffer payload.
        unsafe {
            let d = &g.device;
            let info = vk::BufferCreateInfo::default()
                .size(size as u64)
                .usage(usage)
                .sharing_mode(vk::SharingMode::EXCLUSIVE);
            let mut b = Self {
                device: d.clone(),
                handle: d.create_buffer(&info, None)?,
                size,
                memory: vk::DeviceMemory::null(),
                mapped: std::ptr::null_mut(),
            };
            let req = d.get_buffer_memory_requirements(b.handle);
            let i = g.memory_type(req.memory_type_bits, properties)?;
            b.memory = d.allocate_memory(
                &vk::MemoryAllocateInfo::default()
                    .allocation_size(req.size)
                    .memory_type_index(i),
                None,
            )?;
            d.bind_buffer_memory(b.handle, b.memory, 0)?;
            if mapped {
                b.mapped = d
                    .map_memory(b.memory, 0, size as u64, vk::MemoryMapFlags::empty())?
                    .cast();
            }
            Ok(b)
        }
    }
    // SAFETY: the owner waits for all previous submissions referencing this
    // slot before copying and submits only after the CPU write has ended.
    pub unsafe fn upload(&mut self, bytes: &[u8]) {
        assert_eq!(self.size, bytes.len());
        assert!(!self.mapped.is_null());
        // SAFETY: exact map size, disjoint owned host arrays and GPU memory.
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.mapped, self.size);
        }
    }
    #[cfg(trame_device)]
    pub unsafe fn copy_retired(&self) -> Vec<u8> {
        assert!(!self.mapped.is_null());
        // SAFETY: the caller has waited for the fence following the complete
        // transfer and its host dependency. No further commands use this map.
        unsafe { std::slice::from_raw_parts(self.mapped, self.size).to_vec() }
    }
    /// The caller has retired the submission that copied into this coherent map.
    pub unsafe fn word(&self, index: usize) -> i32 {
        assert!(!self.mapped.is_null() && index < self.size / 4);
        // SAFETY: bounded by the map, and completion plus the transfer-to-host
        // dependency makes the bytes available to this host read.
        i32::from_le_bytes(unsafe {
            self.mapped
                .add(index * 4)
                .cast::<[u8; 4]>()
                .read_unaligned()
        })
    }
}
impl Drop for Buffer {
    fn drop(&mut self) {
        // SAFETY: dropped only after its owning submission completes.
        unsafe {
            if !self.mapped.is_null() {
                self.device.unmap_memory(self.memory);
            }
            self.device.destroy_buffer(self.handle, None);
            self.device.free_memory(self.memory, None);
        }
    }
}

pub(super) fn range(base: u32, count: u32) -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .base_mip_level(base)
        .level_count(count)
        .layer_count(1)
}
pub(super) fn layers(level: u32) -> vk::ImageSubresourceLayers {
    vk::ImageSubresourceLayers::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .mip_level(level)
        .layer_count(1)
}
pub(super) struct Image {
    device: ash::Device,
    pub handle: vk::Image,
    pub attachment: vk::ImageView,
    pub sampled: vk::ImageView,
    pub size: vk::Extent2D,
    pub levels: u32,
    memory: vk::DeviceMemory,
    owned: bool,
}
impl Image {
    fn new(device: &ash::Device, size: vk::Extent2D, levels: u32, owned: bool) -> Self {
        Self {
            device: device.clone(),
            handle: vk::Image::null(),
            attachment: vk::ImageView::null(),
            sampled: vk::ImageView::null(),
            size,
            levels,
            memory: vk::DeviceMemory::null(),
            owned,
        }
    }
    pub fn view(&self, format: vk::Format, levels: u32) -> Result<vk::ImageView> {
        let info = vk::ImageViewCreateInfo::default()
            .image(self.handle)
            .format(format)
            .view_type(vk::ImageViewType::TYPE_2D)
            .subresource_range(range(0, levels));
        // SAFETY: the attachment view covers level zero or the full sampled
        // chain, and the format matches the allocation or swapchain.
        Ok(unsafe { self.device.create_image_view(&info, None)? })
    }
    pub fn display(
        g: &Gpu,
        handle: vk::Image,
        format: vk::Format,
        size: vk::Extent2D,
    ) -> Result<Self> {
        let mut target = Self::new(&g.device, size, 1, false);
        target.handle = handle;
        target.attachment = target.view(format, 1)?;
        Ok(target)
    }
    pub fn texture(g: &Gpu, spec: ImageSpec, display: vk::Extent2D) -> Result<Self> {
        use vk::{FormatFeatureFlags as F, ImageUsageFlags as U};
        let (size, levels) = match spec {
            ImageSpec::Screen => (display, 1),
            ImageSpec::Texture(width, height, l) => (vk::Extent2D { width, height }, l),
            ImageSpec::Atlas => (
                vk::Extent2D {
                    width: 2048,
                    height: 2048,
                },
                1,
            ),
        };
        let mut flags = F::SAMPLED_IMAGE | F::SAMPLED_IMAGE_FILTER_LINEAR;
        let mut usage = U::SAMPLED;
        let format = if spec == ImageSpec::Atlas {
            flags |= F::TRANSFER_DST;
            usage |= U::TRANSFER_DST;
            vk::Format::R8_UNORM
        } else {
            flags |= F::COLOR_ATTACHMENT;
            usage |= U::COLOR_ATTACHMENT;
            if levels > 1 {
                flags |= F::BLIT_SRC | F::BLIT_DST;
                usage |= U::TRANSFER_SRC | U::TRANSFER_DST;
            }
            COLOR
        };
        g.format(format, flags)?;
        let d = &g.device;
        let mut img = Self::new(d, size, levels, true);
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(img.extent())
            .mip_levels(levels)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        // SAFETY: one allocation satisfying the selected device's alignment
        // and size, bound at zero before any access or view creation.
        unsafe {
            img.handle = d.create_image(&info, None)?;
            let req = d.get_image_memory_requirements(img.handle);
            let ty = g.memory_type(req.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
            img.memory = d.allocate_memory(
                &vk::MemoryAllocateInfo::default()
                    .allocation_size(req.size)
                    .memory_type_index(ty),
                None,
            )?;
            d.bind_image_memory(img.handle, img.memory, 0)?;
        }
        if spec != ImageSpec::Atlas {
            img.attachment = img.view(format, 1)?;
        }
        img.sampled = img.view(format, levels)?;
        Ok(img)
    }
    pub fn extent(&self) -> vk::Extent3D {
        vk::Extent3D {
            width: self.size.width,
            height: self.size.height,
            depth: 1,
        }
    }
}
impl Drop for Image {
    fn drop(&mut self) {
        // SAFETY: the surface owner drained the queue. Views precede their
        // parent image. The swapchain owns its own underlying images.
        unsafe {
            self.device.destroy_image_view(self.attachment, None);
            self.device.destroy_image_view(self.sampled, None);
            if self.owned {
                self.device.destroy_image(self.handle, None);
                self.device.free_memory(self.memory, None);
            }
        }
    }
}
