use super::*;
impl Surface {
    pub fn bind(&mut self, g: &Gpu, compute: Option<&Compute>) -> Result<()> {
        use vk::DescriptorType as Ty;
        let d = &g.device;
        let mut layout = vec![];
        let mut words = 0u32;
        for (i, binding) in BINDINGS.iter().enumerate() {
            let ty = match binding {
                Binding::Words(_) => {
                    words += 1;
                    Ty::STORAGE_BUFFER
                }
                Binding::Image(_) => Ty::COMBINED_IMAGE_SAMPLER,
            };
            layout.push(
                vk::DescriptorSetLayoutBinding::default()
                    .binding(i as u32)
                    .descriptor_count(1)
                    .descriptor_type(ty)
                    .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT),
            );
        }
        let mut sizes = Vec::new();
        for (ty, n) in [
            (Ty::STORAGE_BUFFER, words),
            (Ty::COMBINED_IMAGE_SAMPLER, BINDINGS.len() as u32 - words),
        ] {
            if n > 0 {
                sizes.push(
                    vk::DescriptorPoolSize::default()
                        .ty(ty)
                        .descriptor_count(n * SLOTS as u32),
                );
            }
        }
        // SAFETY: this layout and every resource slot come from the same
        // compiled module. No descriptors are updated during a submission.
        unsafe {
            self.sampler = d.create_sampler(
                &vk::SamplerCreateInfo::default()
                    .mag_filter(vk::Filter::LINEAR)
                    .min_filter(vk::Filter::LINEAR)
                    .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
                    .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .max_lod(vk::LOD_CLAMP_NONE),
                None,
            )?;
            self.set_layout = d.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&layout),
                None,
            )?;
            self.layout = d.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&[self.set_layout]),
                None,
            )?;
            self.descriptors = d.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .max_sets(SLOTS as u32)
                    .pool_sizes(&sizes),
                None,
            )?;
            let sets = d.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(self.descriptors)
                    .set_layouts(&[self.set_layout; SLOTS]),
            )?;
            for (slot, set) in self.slots.iter_mut().zip(sets) {
                slot.set = set;
                for (i, &binding) in BINDINGS.iter().enumerate() {
                    let info = vk::WriteDescriptorSet::default()
                        .dst_set(set)
                        .dst_binding(i as u32);
                    match binding {
                        Binding::Words(b) => {
                            let size = LENGTHS[b] * 4;
                            let buffer = if compute.is_none() {
                                Some(Buffer::host(g, size, vk::BufferUsageFlags::STORAGE_BUFFER)?)
                            } else {
                                None
                            };
                            let handle = if let Some(c) = compute {
                                c.buffers[b].handle
                            } else {
                                buffer.as_ref().unwrap().handle
                            };
                            let desc = [vk::DescriptorBufferInfo::default()
                                .buffer(handle)
                                .range(size as u64)];
                            d.update_descriptor_sets(
                                &[info.descriptor_type(Ty::STORAGE_BUFFER).buffer_info(&desc)],
                                &[],
                            );
                            if let Some(buffer) = buffer {
                                slot.buffers.push((b, buffer));
                            }
                        }
                        Binding::Image(index) => {
                            let desc = [vk::DescriptorImageInfo::default()
                                .sampler(self.sampler)
                                .image_view(self.textures[index].sampled)
                                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
                            d.update_descriptor_sets(
                                &[info
                                    .descriptor_type(Ty::COMBINED_IMAGE_SAMPLER)
                                    .image_info(&desc)],
                                &[],
                            );
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
