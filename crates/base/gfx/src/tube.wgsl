@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var frame_smp: sampler;
@group(1) @binding(0) var glow: texture_2d<f32>;
@group(1) @binding(1) var glow_smp: sampler;

const GLOW: f32 = 0.05;
const SCAN: f32 = 0.75;
const VIGNETTE: f32 = 0.25;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
};

@vertex
fn vs(@builtin(vertex_index) i: u32) -> VsOut {
  let xy = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
  var out: VsOut;
  out.pos = vec4<f32>(xy * 2.0 - 1.0, 0.0, 1.0);
  out.uv = vec2<f32>(xy.x, 1.0 - xy.y);
  return out;
}

// The frame, its blur added as a faint glow, every third pixel row dimmed, the corners shaded.
@fragment
fn show(in: VsOut) -> @location(0) vec4<f32> {
  let sharp = textureLoad(frame, vec2<i32>(in.pos.xy), 0).rgb;
  let soft = textureSampleLevel(glow, glow_smp, in.uv, 0.0).rgb;
  var lit = sharp + soft * GLOW;
  if (u32(in.pos.y) % 3u == 2u) {
    lit *= SCAN;
  }
  let off = length(in.uv - vec2<f32>(0.5, 0.5));
  lit *= 1.0 - VIGNETTE * smoothstep(0.3, 0.75, off);
  return vec4<f32>(min(lit, vec3<f32>(1.0)), 1.0);
}
