//! Every pipeline uses a checked pair of Trame entry points. No built-in
//! shader library. Optional driver reports are confined to an explicit probe.
use super::*;
use std::{ffi::CString, fs, path::Path};
impl Surface {
    pub fn pipelines(&mut self, g: &Gpu, isa: Option<&Path>) -> Result<()> {
        if let Some(path) = isa {
            fs::create_dir(path)?;
        }
        let words = ash::util::read_spv(&mut std::io::Cursor::new(CODE))?;
        let info = vk::ShaderModuleCreateInfo::default().code(&words);
        // SAFETY: the build validated these exact bytes with spirv-val.
        self.module = unsafe { g.device.create_shader_module(&info, None)? };
        for (i, p) in PASSES.iter().enumerate() {
            let vs = CString::new(p.vs)?;
            let fs = CString::new(p.fs)?;
            let stages = [
                vk::PipelineShaderStageCreateInfo::default()
                    .module(self.module)
                    .name(&vs)
                    .stage(vk::ShaderStageFlags::VERTEX),
                vk::PipelineShaderStageCreateInfo::default()
                    .module(self.module)
                    .name(&fs)
                    .stage(vk::ShaderStageFlags::FRAGMENT),
            ];
            let input = vk::PipelineVertexInputStateCreateInfo::default();
            let topology = vk::PipelineInputAssemblyStateCreateInfo::default()
                .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
            let viewport = vk::PipelineViewportStateCreateInfo::default()
                .viewport_count(1)
                .scissor_count(1);
            let raster = vk::PipelineRasterizationStateCreateInfo::default()
                .polygon_mode(vk::PolygonMode::FILL)
                .cull_mode(vk::CullModeFlags::NONE)
                .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
                .line_width(1.);
            let ms = vk::PipelineMultisampleStateCreateInfo::default()
                .rasterization_samples(vk::SampleCountFlags::TYPE_1);
            let blend = [vk::PipelineColorBlendAttachmentState::default()
                .color_write_mask(vk::ColorComponentFlags::RGBA)
                .blend_enable(p.blend)
                .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
                .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
                .color_blend_op(vk::BlendOp::ADD)
                .src_alpha_blend_factor(vk::BlendFactor::ONE)
                .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
                .alpha_blend_op(vk::BlendOp::ADD)];
            let output = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend);
            let states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
            let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&states);
            let formats = [if p.target.is_some() {
                COLOR
            } else {
                self.format
            }];
            let mut rendering =
                vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&formats);
            let mut flags = vk::PipelineCreateFlags::empty();
            if g.representations.is_some() {
                flags |= vk::PipelineCreateFlags::CAPTURE_INTERNAL_REPRESENTATIONS_KHR;
            }
            let create = vk::GraphicsPipelineCreateInfo::default()
                .stages(&stages)
                .vertex_input_state(&input)
                .input_assembly_state(&topology)
                .viewport_state(&viewport)
                .rasterization_state(&raster)
                .multisample_state(&ms)
                .color_blend_state(&output)
                .dynamic_state(&dynamic)
                .layout(self.layout)
                .flags(flags)
                .push_next(&mut rendering);
            // SAFETY: all entry names, state and attachment formats outlive
            // this call. One matching pipeline per immutable draw command.
            let pipeline = unsafe {
                match g
                    .device
                    .create_graphics_pipelines(vk::PipelineCache::null(), &[create], None)
                {
                    Ok(v) => v[0],
                    Err((partial, e)) => {
                        for pipeline in partial {
                            g.device.destroy_pipeline(pipeline, None);
                        }
                        return Err(format!("{} / {}: {e}", p.vs, p.fs).into());
                    }
                }
            };
            self.pipes.push(pipeline);
            if let Some(path) = isa {
                reports(g, pipeline, path, i, *p)?;
            }
        }
        Ok(())
    }
}
fn reports(g: &Gpu, pipeline: vk::Pipeline, path: &Path, pass: usize, p: Pass) -> Result<()> {
    use vk::ShaderStageFlags as Stage;
    let mut exported = 0;
    if let Some(api) = &g.amd {
        for (stage, n) in [(Stage::VERTEX, p.vs), (Stage::FRAGMENT, p.fs)] {
            // SAFETY: both requested stages exist in this live pipeline,
            // compiled on the device whose extension function we loaded.
            match unsafe { api.get_shader_info_disassembly(pipeline, stage) } {
                Ok(assembly) if !assembly.is_empty() => {
                    let file = format!("{pass:02}-{n}.isa");
                    fs::write(
                        path.join(&file),
                        assembly.strip_suffix(&[0]).unwrap_or(&assembly),
                    )?;
                    println!("AMD disassembly {file}: {} bytes", assembly.len());
                    exported += 1;
                }
                other => println!("AMD disassembly for {n} unavailable: {:?}", other.err()),
            }
        }
    }
    if exported < 2
        && let Some(api) = &g.representations
    {
        let info = vk::PipelineInfoKHR::default().pipeline(pipeline);
        // SAFETY: pipeline was created with internal representation capture.
        let executables = unsafe { api.get_pipeline_executable_properties(&info)? };
        for (i, exe) in executables.iter().enumerate() {
            let at = vk::PipelineExecutableInfoKHR::default()
                .pipeline(pipeline)
                .executable_index(i as u32);
            // SAFETY: the first query initializes all requested representation
            // sizes. Keep their buffers stable for the second query.
            let mut ir = unsafe { api.get_pipeline_executable_internal_representations(&at)? };
            if ir.is_empty() {
                continue;
            }
            let mut data = Vec::new();
            for repr in &mut ir {
                if repr.data_size > 64 << 20 {
                    return Err("driver representation is too large".into());
                }
                let mut bytes = vec![0u8; repr.data_size];
                repr.p_data = bytes.as_mut_ptr().cast();
                data.push(bytes);
            }
            let mut count = ir.len() as u32;
            // SAFETY: each p_data has the corresponding data_size capacity.
            unsafe {
                (api.fp()
                    .get_pipeline_executable_internal_representations_khr)(
                    g.device.handle(),
                    &at,
                    &mut count,
                    ir.as_mut_ptr(),
                )
                .result()?;
            }
            for (j, (desc, bytes)) in ir.iter().zip(data).take(count as usize).enumerate() {
                if desc.is_text == 0 || desc.data_size == 0 {
                    continue;
                }
                let text = bytes
                    .get(..desc.data_size)
                    .ok_or("driver report size changed")?;
                let file = format!("{pass:02}-{}-{i}-{j}.txt", p.fs);
                fs::write(path.join(&file), text.strip_suffix(&[0]).unwrap_or(text))?;
                println!(
                    "{file}: {} / {}",
                    exe.name_as_c_str()?.to_string_lossy(),
                    desc.name_as_c_str()?.to_string_lossy()
                );
                exported += 1;
            }
        }
    }
    if exported == 0 {
        return Err(format!("no driver text for {} / {}", p.vs, p.fs).into());
    }
    Ok(())
}
