//! Vertices of one pipeline in one buffer, cut into scissored batches layer by layer.

use std::ops::Range;

use crate::{Rect, Size};

/// Consecutive vertices under one scissor.
struct Batch {
    clip: Rect,
    range: Range<u32>,
}

pub(crate) struct Batched<V> {
    label: &'static str,
    buffer: wgpu::Buffer,
    pub(crate) verts: Vec<V>,
    layers: Vec<Vec<Batch>>,
}

impl<V: bytemuck::Pod> Batched<V> {
    pub fn new(device: &wgpu::Device, label: &'static str, vertices: usize) -> Self {
        Self {
            label,
            buffer: buffer::<V>(device, label, vertices),
            verts: Vec::new(),
            layers: Vec::new(),
        }
    }

    pub fn begin(&mut self, layers: usize) {
        self.verts.clear();
        self.layers.clear();
        self.layers.resize_with(layers, Vec::new);
    }

    /// The vertices pushed since `start` drawn under `clip`; `merge` joins them to a last batch of the same clip.
    pub fn close(&mut self, layer: usize, clip: Rect, start: u32, merge: bool) {
        let end = self.verts.len() as u32;
        let batches = &mut self.layers[layer];
        match batches.last_mut() {
            Some(last) if merge && last.clip == clip => last.range.end = end,
            _ => batches.push(Batch {
                clip,
                range: start..end,
            }),
        }
    }

    pub fn start(&self) -> u32 {
        self.verts.len() as u32
    }

    pub fn is_empty(&self, layer: usize) -> bool {
        self.layers[layer].is_empty()
    }

    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let bytes: &[u8] = bytemuck::cast_slice(&self.verts);
        if bytes.is_empty() {
            return;
        }
        if (bytes.len() as u64) > self.buffer.size() {
            self.buffer = buffer::<V>(device, self.label, self.verts.len() * 2);
        }
        queue.write_buffer(&self.buffer, 0, bytes);
    }

    /// The layer's batches drawn, each under its scissor; the pipeline is already set.
    pub fn draw(&self, layer: usize, pass: &mut wgpu::RenderPass<'_>, size: Size) {
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        for batch in &self.layers[layer] {
            let Some((x, y, w, h)) = batch.clip.scissor(size) else {
                continue;
            };
            pass.set_scissor_rect(x, y, w, h);
            pass.draw(batch.range.clone(), 0..1);
        }
        pass.set_scissor_rect(0, 0, size.width, size.height);
    }
}

/// The six corners of `r`'s two triangles.
pub(crate) fn corners(r: Rect) -> [(f32, f32); 6] {
    let (x0, y0, x1, y1) = (r.x, r.y, r.right(), r.bottom());
    [(x0, y0), (x1, y0), (x0, y1), (x1, y0), (x1, y1), (x0, y1)]
}

fn buffer<V>(device: &wgpu::Device, label: &str, vertices: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: (vertices * std::mem::size_of::<V>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
