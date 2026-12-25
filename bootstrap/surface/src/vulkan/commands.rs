//! Record only the checked draw graph. All commands are on one queue.
//! Offscreen passes wait for earlier samples before discarding or reusing data.
use super::*;
use memory::{layers, range};
use vk::{AccessFlags2 as Access, ImageLayout as Layout, PipelineStageFlags2 as Stage};
const EMPTY: Layout = Layout::UNDEFINED;
const COLOR_OUT: Layout = Layout::COLOR_ATTACHMENT_OPTIMAL;
const SAMPLE: Layout = Layout::SHADER_READ_ONLY_OPTIMAL;
const SOURCE: Layout = Layout::TRANSFER_SRC_OPTIMAL;
const DEST: Layout = Layout::TRANSFER_DST_OPTIMAL;
const PRESENT: Layout = Layout::PRESENT_SRC_KHR;

fn scope(layout: Layout) -> (Stage, Access) {
    match layout {
        EMPTY => (
            Stage::ALL_COMMANDS,
            Access::MEMORY_READ | Access::MEMORY_WRITE,
        ),
        COLOR_OUT => (
            Stage::COLOR_ATTACHMENT_OUTPUT,
            Access::COLOR_ATTACHMENT_WRITE | Access::COLOR_ATTACHMENT_READ,
        ),
        SOURCE => (Stage::ALL_TRANSFER, Access::TRANSFER_READ),
        DEST => (Stage::ALL_TRANSFER, Access::TRANSFER_WRITE),
        SAMPLE => (
            Stage::VERTEX_SHADER | Stage::FRAGMENT_SHADER,
            Access::SHADER_SAMPLED_READ,
        ),
        PRESENT => (Stage::NONE, Access::NONE),
        _ => unreachable!(),
    }
}
struct Recorder<'a> {
    d: &'a ash::Device,
    cmd: vk::CommandBuffer,
}
impl Recorder<'_> {
    fn barrier(&self, img: &Image, base: u32, n: u32, old: Layout, new: Layout) {
        // Attachment LOAD must also see the last write when no intermediate
        // shader actually sampled the retained attachment.
        let (src, reads) = if old == SAMPLE && new == COLOR_OUT {
            (
                Stage::ALL_COMMANDS,
                Access::MEMORY_READ | Access::MEMORY_WRITE,
            )
        } else {
            scope(old)
        };
        let (dst, writes) = scope(new);
        let barriers = [vk::ImageMemoryBarrier2::default()
            .src_stage_mask(src)
            .src_access_mask(reads)
            .dst_stage_mask(dst)
            .dst_access_mask(writes)
            .old_layout(old)
            .new_layout(new)
            .image(img.handle)
            .subresource_range(range(base, n))
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)];
        // SAFETY: host follows the sequential graph and owns this recording
        // buffer. All subresources are from live, single-layer images.
        unsafe {
            self.d.cmd_pipeline_barrier2(
                self.cmd,
                &vk::DependencyInfo::default().image_memory_barriers(&barriers),
            );
        }
    }
    fn begin(&self, img: &Image, reuse: bool) {
        self.barrier(img, 0, 1, if reuse { SAMPLE } else { EMPTY }, COLOR_OUT);
        let area = vk::Rect2D::default().extent(img.size);
        let viewport = vk::Viewport::default()
            .width(img.size.width as f32)
            .height(img.size.height as f32)
            .max_depth(1.);
        let color = [vk::RenderingAttachmentInfo::default()
            .image_view(img.attachment)
            .image_layout(COLOR_OUT)
            .load_op(if reuse {
                vk::AttachmentLoadOp::LOAD
            } else {
                vk::AttachmentLoadOp::CLEAR
            })
            .store_op(vk::AttachmentStoreOp::STORE)
            .clear_value(vk::ClearValue {
                color: vk::ClearColorValue {
                    float32: [0., 0., 0., 1.],
                },
            })];
        let info = vk::RenderingInfo::default()
            .render_area(area)
            .layer_count(1)
            .color_attachments(&color);
        // SAFETY: sample count one, matching extent, layout and format.
        unsafe {
            self.d.cmd_begin_rendering(self.cmd, &info);
            self.d.cmd_set_viewport(self.cmd, 0, &[viewport]);
            self.d.cmd_set_scissor(self.cmd, 0, &[area]);
        }
    }
    fn end(&self, img: &Image, display: bool, feedback: Option<&Buffer>) {
        // SAFETY: exactly one matching begin for this attachment.
        unsafe {
            self.d.cmd_end_rendering(self.cmd);
        }
        if let Some(target) = feedback {
            debug_assert!(display && img.levels == 1);
            self.barrier(img, 0, 1, COLOR_OUT, SOURCE);
            let copy = vk::BufferImageCopy::default()
                .image_subresource(layers(0))
                .image_extent(img.extent());
            let host = vk::MemoryBarrier2::default()
                .src_stage_mask(Stage::ALL_TRANSFER)
                .src_access_mask(Access::TRANSFER_WRITE)
                .dst_stage_mask(Stage::HOST)
                .dst_access_mask(Access::HOST_READ);
            // SAFETY: the acquired display has transfer-source usage; the
            // single-use coherent buffer holds the whole tightly packed extent.
            unsafe {
                self.d.cmd_copy_image_to_buffer(
                    self.cmd,
                    img.handle,
                    SOURCE,
                    target.handle,
                    &[copy],
                );
                self.d.cmd_pipeline_barrier2(
                    self.cmd,
                    &vk::DependencyInfo::default().memory_barriers(&[host]),
                );
            }
            self.barrier(img, 0, 1, SOURCE, PRESENT);
            return;
        }
        if img.levels == 1 {
            self.barrier(img, 0, 1, COLOR_OUT, if display { PRESENT } else { SAMPLE });
            return;
        }
        let offset = |level: u32| vk::Offset3D {
            x: (img.size.width >> level).max(1) as i32,
            y: (img.size.height >> level).max(1) as i32,
            z: 1,
        };
        self.barrier(img, 0, 1, COLOR_OUT, SOURCE);
        self.barrier(img, 1, img.levels - 1, EMPTY, DEST);
        for dst in 1..img.levels {
            let region = vk::ImageBlit::default()
                .src_subresource(layers(dst - 1))
                .src_offsets([vk::Offset3D::default(), offset(dst - 1)])
                .dst_subresource(layers(dst))
                .dst_offsets([vk::Offset3D::default(), offset(dst)]);
            // SAFETY: format supports linear blits. Consecutive mip levels
            // are disjoint, and the previous level is in the source layout.
            unsafe {
                self.d.cmd_blit_image(
                    self.cmd,
                    img.handle,
                    SOURCE,
                    img.handle,
                    DEST,
                    &[region],
                    vk::Filter::LINEAR,
                );
            }
            self.barrier(img, dst, 1, DEST, SOURCE);
        }
        self.barrier(img, 0, img.levels, SOURCE, SAMPLE);
    }
}
impl Surface {
    pub fn record(
        &mut self,
        slot: usize,
        image: usize,
        m: &Memory,
        compute: Option<&Compute>,
        mut probe: Option<&mut Probe>,
    ) -> Result<()> {
        let d = &self.d;
        let cmd = self.slots[slot].cmd;
        let rec = Recorder { d, cmd };
        let display = &self.displays[image];
        let point = vk::PipelineBindPoint::GRAPHICS;
        // SAFETY: every draw uses this descriptor layout and slot.
        unsafe {
            d.cmd_bind_descriptor_sets(cmd, point, self.layout, 0, &[self.slots[slot].set], &[]);
        }
        if let Some(p) = probe.as_deref_mut() {
            p.graphics_begin(cmd, slot);
        }
        let mut displaying = false;
        let mut dynamic = 0u64;
        for (i, p) in PASSES.iter().enumerate() {
            let key = if compute.is_some() { None } else { p.key(m) };
            if key.is_some() && self.last[i] == key {
                continue;
            }
            let has_command = compute.is_some() && p.instances.is_some();
            let draw_index = dynamic;
            if has_command {
                dynamic += 1;
            }
            // The first draw after creation or a skipped graphics frame
            // initializes the entire target. Always consume its command
            // position so later instance counts stay aligned.
            let reuse = p.retain && self.last[i].is_some();
            let indirect = has_command && (!p.retain || reuse);
            let n = if compute.is_some() {
                p.limit
            } else {
                p.count(m)?
            };
            if n == 0 {
                continue;
            }
            // Consecutive completion boundaries are valid inside dynamic
            // rendering. The probe inserts timestamps only, never barriers.
            if let Some(timing) = probe.as_deref_mut() {
                timing.pass_begin(cmd, slot, i);
            }
            if let Some(target) = p.target {
                rec.begin(&self.textures[target], reuse);
            } else if !displaying {
                rec.begin(display, false);
                displaying = true;
            }
            // SAFETY: checked pipeline and vertex count, bounded instance
            // count, procedure-only vertex stage with no vertex inputs.
            unsafe {
                d.cmd_bind_pipeline(cmd, point, self.pipes[i]);
                if indirect {
                    let c = compute.unwrap();
                    d.cmd_draw_indirect(cmd, c.indirect(), c.draw_base() + draw_index * 16, 1, 16);
                } else {
                    d.cmd_draw(cmd, p.vertices, n, 0, 0);
                }
            }
            if let Some(target) = p.target {
                rec.end(&self.textures[target], false, None);
            }
            self.last[i] = if p.retain { Some(0) } else { key };
        }
        if !displaying {
            return Err("no base display pass".into());
        }
        rec.end(display, true, self.feedback.as_ref());
        if let Some(timing) = probe {
            timing.graphics_end(cmd, slot);
        }
        Ok(())
    }
    pub fn upload(&self, g: &Gpu, img: &Image, bytes: &[u8]) -> Result<()> {
        if bytes.len() != img.size.width as usize * img.size.height as usize {
            return Err("atlas extent".into());
        }
        let mut staging = Buffer::host(g, bytes.len(), vk::BufferUsageFlags::TRANSFER_SRC)?;
        let d = &g.device;
        let cmd = self.slots[0].cmd;
        let rec = Recorder { d, cmd };
        // SAFETY: startup upload before any other commands. The queue is
        // drained before releasing the staging buffer or reusing this slot.
        unsafe {
            staging.upload(bytes);
            d.begin_command_buffer(
                cmd,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            rec.barrier(img, 0, 1, EMPTY, DEST);
            let area = vk::BufferImageCopy::default()
                .image_subresource(layers(0))
                .image_extent(img.extent());
            d.cmd_copy_buffer_to_image(cmd, staging.handle, img.handle, DEST, &[area]);
            rec.barrier(img, 0, 1, DEST, SAMPLE);
            d.end_command_buffer(cmd)?;
            d.queue_submit(
                g.queue,
                &[vk::SubmitInfo::default().command_buffers(&[cmd])],
                vk::Fence::null(),
            )?;
            d.queue_wait_idle(g.queue)?;
        }
        Ok(())
    }
}
