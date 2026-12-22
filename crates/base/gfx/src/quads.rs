//! The rounded-rect pipeline every quad and border draws through.

use crate::batched::{Batched, corners};
use crate::{Color, Rect, Shape, Size};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 2],
    color: [f32; 4],
    /// Where the vertex stands from the whole rect's centre, in pixels.
    local: [f32; 2],
    half: [f32; 2],
    /// The corners' radius, the width of the edge alone drawn, the fade, the stripes' gap.
    shape: [f32; 4],
    /// The hexes' corner radius when their edges are drawn.
    lattice: f32,
    /// A line's ends from the centre, drawn instead of a fill.
    segment: [f32; 4],
}

/// Every quad of the frame in one vertex buffer, drawn layer by layer.
pub(crate) struct QuadPass {
    pipeline: wgpu::RenderPipeline,
    batched: Batched<Vertex>,
}

impl QuadPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        Self {
            pipeline: pipeline(device, format),
            batched: Batched::new(device, "quads", 6 * 1024),
        }
    }

    pub fn begin(&mut self, layers: usize) {
        self.batched.begin(layers);
    }

    pub fn push(
        &mut self,
        layer: usize,
        rect: Rect,
        color: Color,
        alpha: f32,
        clip: Rect,
        size: Size,
    ) {
        let plain = Shape::default();
        self.push_shaped(layer, (rect, plain), color, alpha, clip, size);
    }

    /// A quad cut to `shape`: its corners rounded, or only its edge drawn.
    pub fn push_shaped(
        &mut self,
        layer: usize,
        (whole, shape): (Rect, Shape),
        color: Color,
        alpha: f32,
        clip: Rect,
        size: Size,
    ) {
        let rect = whole.intersect(clip);
        if rect.is_empty() || color.is_transparent() {
            return;
        }
        let start = self.batched.start();
        let mut color = color.linear();
        color[3] *= alpha;
        push_vertices(&mut self.batched.verts, (rect, whole), color, shape, size);
        self.batched.close(layer, clip, start, true);
    }

    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.batched.upload(device, queue);
    }

    pub fn draw(&self, layer: usize, pass: &mut wgpu::RenderPass<'_>, size: Size) {
        pass.set_pipeline(&self.pipeline);
        self.batched.draw(layer, pass, size);
    }
}

/// The part `r` of rectangle `whole`, in pixels, as two triangles in clip space.
fn push_vertices(
    verts: &mut Vec<Vertex>,
    (r, whole): (Rect, Rect),
    color: [f32; 4],
    shape: Shape,
    size: Size,
) {
    let ndc = |x: f32, y: f32| {
        [
            x / size.width as f32 * 2.0 - 1.0,
            1.0 - y / size.height as f32 * 2.0,
        ]
    };
    let half = [whole.w / 2.0, whole.h / 2.0];
    let centre = (whole.x + half[0], whole.y + half[1]);
    for (x, y) in corners(r) {
        verts.push(Vertex {
            pos: ndc(x, y),
            color,
            local: [x - centre.0, y - centre.1],
            half,
            shape: [shape.radius, shape.stroke, shape.blur, shape.hatch],
            lattice: shape.lattice,
            segment: shape.segment,
        });
    }
}

fn pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("quads"),
        source: wgpu::ShaderSource::Wgsl(include_str!("quads.wgsl").into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("quads"),
        bind_group_layouts: &[],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("quads"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![
                    0 => Float32x2, 1 => Float32x4, 2 => Float32x2, 3 => Float32x2, 4 => Float32x4,
                    5 => Float32, 6 => Float32x4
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
