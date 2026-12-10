//! The glass pipeline: each pane shows the blurred backdrop under it through its tint.

use crate::batched::{Batched, corners};
use crate::{Glass, Rect, Size};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 2],
    tint: [f32; 4],
    local: [f32; 2],
    half: [f32; 2],
    /// The corners' radius.
    radius: f32,
    screen: [f32; 2],
    /// How much of the pane shows, its layer fading.
    opacity: f32,
}

/// Every pane of the frame in one vertex buffer, drawn layer by layer.
pub(crate) struct GlassPass {
    pipeline: wgpu::RenderPipeline,
    batched: Batched<Vertex>,
}

impl GlassPass {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        blurred: &wgpu::BindGroupLayout,
    ) -> Self {
        Self {
            pipeline: pipeline(device, format, blurred),
            batched: Batched::new(device, "glass", 6 * 16),
        }
    }

    pub fn begin(&mut self, layers: usize) {
        self.batched.begin(layers);
    }

    pub fn push(&mut self, layer: usize, (glass, opacity): (&Glass, f32), size: Size) {
        let rect = glass.rect.intersect(glass.clip);
        if rect.is_empty() {
            return;
        }
        let start = self.batched.start();
        push_vertices(&mut self.batched.verts, (rect, glass, opacity), size);
        self.batched.close(layer, glass.clip, start, false);
    }

    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.batched.upload(device, queue);
    }

    pub fn draw(
        &self,
        layer: usize,
        pass: &mut wgpu::RenderPass<'_>,
        blurred: &wgpu::BindGroup,
        size: Size,
    ) {
        if self.batched.is_empty(layer) {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, blurred, &[]);
        self.batched.draw(layer, pass, size);
    }
}

/// The part `r` of the pane, in pixels, as two triangles in clip space.
fn push_vertices(verts: &mut Vec<Vertex>, (r, glass, opacity): (Rect, &Glass, f32), size: Size) {
    let screen = [size.width as f32, size.height as f32];
    let ndc = |x: f32, y: f32| [x / screen[0] * 2.0 - 1.0, 1.0 - y / screen[1] * 2.0];
    let whole = glass.rect;
    let half = [whole.w / 2.0, whole.h / 2.0];
    let centre = (whole.x + half[0], whole.y + half[1]);
    let tint = glass.tint.linear();
    for (x, y) in corners(r) {
        verts.push(Vertex {
            pos: ndc(x, y),
            tint,
            local: [x - centre.0, y - centre.1],
            half,
            radius: glass.radius,
            screen,
            opacity,
        });
    }
}

fn pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    blurred: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("glass"),
        source: wgpu::ShaderSource::Wgsl(include_str!("glass.wgsl").into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("glass"),
        bind_group_layouts: &[Some(blurred)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("glass"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![
                    0 => Float32x2, 1 => Float32x4, 2 => Float32x2,
                    3 => Float32x2, 4 => Float32, 5 => Float32x2, 6 => Float32
                ],
            })],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs"),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}
