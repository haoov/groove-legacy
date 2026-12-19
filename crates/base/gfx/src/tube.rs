//! A colour tube over the frame: a faint glow, scanlines and a vignette.

use crate::Size;
use crate::backdrop::{Backdrop, fill, fullscreen};

pub(crate) struct Tube {
    frame: Backdrop,
    show: wgpu::RenderPipeline,
}

impl Tube {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let frame = Backdrop::new(device, format);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("tube"),
            source: wgpu::ShaderSource::Wgsl(include_str!("tube.wgsl").into()),
        });
        let layout = Some(frame.layout());
        let show = fullscreen(device, &[layout, layout], (&shader, "show"), format);
        Self { frame, show }
    }

    /// Makes the textures for a frame of `size`, or keeps the ones already that size.
    pub fn fit(&mut self, device: &wgpu::Device, size: Size) {
        self.frame.fit(device, size);
    }

    /// The texture the frame draws into, once fitted.
    pub fn scene(&self) -> Option<&wgpu::TextureView> {
        self.frame.targets().map(|t| t.scene())
    }

    /// Blurs the frame drawn, then shows it on `view` through the tube.
    pub fn show(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        let Some(frame) = self.frame.targets() else {
            return;
        };
        self.frame.blur(encoder, frame);
        fill(encoder, &self.show, &[frame.read(), frame.blurred()], view);
    }
}
