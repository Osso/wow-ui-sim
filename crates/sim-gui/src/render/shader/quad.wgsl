// WoW UI Quad Shader
//
// Renders textured/colored quads for UI elements.
// Supports solid colors and tiered 2D texture sampling.
// Textures are stored in 4 tier atlases: 64x64, 128x128, 256x256, 512x512 cells.
// Larger textures are in an array whose layers have 1024x1024 or 2048x2048 cells.
// Each tier is a large 2D texture with textures packed in a grid.
// tex_index encodes the tier (0-3) or the layer and the cell size of the array (8 and above).
// UV coordinates are pre-transformed to select the correct sub-region.

// Uniforms (group 0)
struct Uniforms {
    projection: mat4x4<f32>,
    color_space: vec4<u32>,
}

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

// Tiered 2D texture atlases (group 1)
// Each tier is a large texture with multiple sub-textures packed in a grid
@group(1) @binding(0)
var tier_64: texture_2d<f32>;     // Atlas for 64x64 textures

@group(1) @binding(1)
var tier_128: texture_2d<f32>;    // Atlas for 128x128 textures

@group(1) @binding(2)
var tier_256: texture_2d<f32>;    // Atlas for 256x256 textures

@group(1) @binding(3)
var tier_512: texture_2d<f32>;    // Atlas for 512x512 textures

@group(1) @binding(4)
var large_atlas: texture_2d_array<f32>; // Textures above 512x512

@group(1) @binding(5)
var texture_sampler: sampler;

@group(1) @binding(6)
var glyph_atlas: texture_2d<f32>; // Glyph atlas for text rendering

@group(1) @binding(7)
var bc1_atlas: texture_2d<f32>;   // BC1 (DXT1) compressed textures

@group(1) @binding(8)
var bc3_atlas: texture_2d<f32>;   // BC3 (DXT3/DXT5) compressed textures

@group(1) @binding(9)
var glyph_sampler: sampler;

// Vertex input
struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) tex_coords: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) tex_index: i32,
    @location(4) flags: u32,
    @location(5) local_uv: vec2<f32>,
    @location(6) mask_tex_index: i32,
    @location(7) mask_tex_coords: vec2<f32>,
    // The masks after the first one: indices, and UVs in xy, zw and the last vector.
    @location(8) extra_mask_tex_index: vec3<i32>,
    @location(9) extra_mask_tex_coords: vec4<f32>,
    @location(10) last_mask_tex_coords: vec2<f32>,
}

// Vertex output / Fragment input
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    // Use linear interpolation for 2D UI (no perspective correction needed)
    @location(0) @interpolate(linear) tex_coords: vec2<f32>,
    @location(1) @interpolate(linear) color: vec4<f32>,
    @location(2) @interpolate(flat) tex_index: i32,
    @location(3) @interpolate(flat) flags: u32,
    @location(4) @interpolate(linear) local_uv: vec2<f32>,
    @location(5) @interpolate(flat) mask_tex_index: i32,
    @location(6) @interpolate(linear) mask_tex_coords: vec2<f32>,
    @location(7) @interpolate(flat) extra_mask_tex_index: vec3<i32>,
    @location(8) @interpolate(linear) extra_mask_tex_coords: vec4<f32>,
    @location(9) @interpolate(linear) last_mask_tex_coords: vec2<f32>,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    // Transform position from screen coords to clip space
    out.clip_position = uniforms.projection * vec4<f32>(in.position, 0.0, 1.0);

    // Pass through to fragment shader
    out.tex_coords = in.tex_coords;
    out.color = in.color;
    out.tex_index = in.tex_index;
    out.flags = in.flags;
    out.local_uv = in.local_uv;
    out.mask_tex_index = in.mask_tex_index;
    out.mask_tex_coords = in.mask_tex_coords;
    out.extra_mask_tex_index = in.extra_mask_tex_index;
    out.extra_mask_tex_coords = in.extra_mask_tex_coords;
    out.last_mask_tex_coords = in.last_mask_tex_coords;

    return out;
}

// Blend mode constants
const BLEND_ALPHA: u32 = 0u;
const BLEND_ADDITIVE: u32 = 1u;
const BLEND_MODULATE: u32 = 2u;
const BLEND_OPAQUE: u32 = 3u;
const FLAG_NEAREST: u32 = 0x1000u;
const FLAG_BORDER_SHIFT: u32 = 13u;
const MAX_LEVEL_SHIFT: u32 = 15u;
const TEX_INDEX_GLYPH: i32 = 5;
const FIRST_LARGE_TEX_INDEX: i32 = 8;
const ATLAS_SIZE: f32 = 4096.0;
const MAX_ATLAS_UV: f32 = 4095.5 / 4096.0;
const DISPLAY_RGB_MAX_BYTE: f32 = 255.0;
const DISPLAY_RGB_ROUNDING_HALF: f32 = 0.5;

fn srgb_to_linear(color: vec3<f32>) -> vec3<f32> {
    let low = color / 12.92;
    let high = pow(max((color + 0.055) / 1.055, vec3<f32>(0.0)), vec3<f32>(2.4));
    return select(high, low, color <= vec3<f32>(0.04045));
}

fn quantize_display_rgb(color: vec3<f32>) -> vec3<f32> {
    // Keep UI float values aligned with the 8-bit display-byte screenshot.
    return floor(color * DISPLAY_RGB_MAX_BYTE + DISPLAY_RGB_ROUNDING_HALF)
        / DISPLAY_RGB_MAX_BYTE;
}

fn linear_to_srgb(color: vec3<f32>) -> vec3<f32> {
    let low = color * 12.92;
    let high = 1.055 * pow(max(color, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(high, low, color <= vec3<f32>(0.0031308));
}

fn modulate_texture(
    tex_color: vec4<f32>,
    tint: vec4<f32>,
    sample_rgb_is_linear: bool,
) -> vec4<f32> {
    if uniforms.color_space.x != 0u {
        var display_color = tex_color.rgb;
        if sample_rgb_is_linear {
            display_color = linear_to_srgb(display_color);
        }
        display_color = quantize_display_rgb(display_color * tint.rgb);
        return vec4<f32>(srgb_to_linear(display_color), tex_color.a * tint.a);
    }
    return tex_color * tint;
}

fn prepare_solid_color(color: vec4<f32>) -> vec4<f32> {
    if uniforms.color_space.x != 0u {
        return vec4<f32>(srgb_to_linear(quantize_display_rgb(color.rgb)), color.a);
    }
    return color;
}

fn clamp_cell_uv_for_mip(
    uv: vec2<f32>,
    cell_origin: vec2<f32>,
    cell_uv: f32,
    mip_level: f32,
) -> vec2<f32> {
    let half_texel = 0.5 * exp2(mip_level) / ATLAS_SIZE;
    let min_uv = cell_origin + half_texel;
    let max_uv = max(min_uv, cell_origin + cell_uv - half_texel);
    return clamp(uv, min_uv, max_uv);
}

fn sample_tier_mip(
    tex: texture_2d<f32>,
    uv: vec2<f32>,
    cell_origin: vec2<f32>,
    cell_uv: f32,
    lod: f32,
) -> vec4<f32> {
    let mip_uv = clamp_cell_uv_for_mip(uv, cell_origin, cell_uv, lod);
    return textureSampleLevel(tex, texture_sampler, mip_uv, lod);
}

// Level 0, or with `lod` above 0 (filterMode TRILINEAR) a mix of two levels.
fn sample_tier(tex: texture_2d<f32>, uv: vec2<f32>, grid_size: f32, lod: f32) -> vec4<f32> {
    let cell_origin = floor(uv * grid_size) / grid_size;
    let cell_uv = 1.0 / grid_size;
    let level = floor(lod);
    let weight = fract(lod);
    let larger = sample_tier_mip(tex, uv, cell_origin, cell_uv, level);
    if weight == 0.0 {
        return larger;
    }
    return mix(larger, sample_tier_mip(tex, uv, cell_origin, cell_uv, level + 1.0), weight);
}

// The lowest bit of `place` selects cells of 1024 or 2048 texels, the other bits the layer.
fn sample_large_texture(place: i32, uv: vec2<f32>, lod: f32) -> vec4<f32> {
    let grid_size = select(4.0, 2.0, (place & 1) == 1);
    let cell_uv = 1.0 / grid_size;
    let cell_origin = floor(uv * grid_size) / grid_size;
    let level = floor(lod);
    let level_uv = clamp_cell_uv_for_mip(uv, cell_origin, cell_uv, level);
    let larger = textureSampleLevel(large_atlas, texture_sampler, level_uv, place >> 1, level);
    let weight = fract(lod);
    if weight == 0.0 {
        return larger;
    }
    let smaller_uv = clamp_cell_uv_for_mip(uv, cell_origin, cell_uv, level + 1.0);
    let smaller = textureSampleLevel(large_atlas, texture_sampler, smaller_uv, place >> 1, level + 1.0);
    return mix(larger, smaller, weight);
}

// Sample from the appropriate tier based on tex_index
// tex_index 0-3: tiered RGBA atlases, 5: glyph atlas, 6: BC1 atlas, 7: BC3 atlas, 8 and above: large atlas
// UV coordinates are already transformed to the correct sub-region
fn sample_tiered_texture(tex_index: i32, tex_coords: vec2<f32>, lod: f32) -> vec4<f32> {
    let uv = clamp(tex_coords, vec2<f32>(0.0), vec2<f32>(MAX_ATLAS_UV));
    if tex_index >= FIRST_LARGE_TEX_INDEX {
        return sample_large_texture(tex_index - FIRST_LARGE_TEX_INDEX, uv, lod);
    }
    switch tex_index {
        case 0: { return sample_tier(tier_64, uv, 64.0, lod); }
        case 1: { return sample_tier(tier_128, uv, 32.0, lod); }
        case 2: { return sample_tier(tier_256, uv, 16.0, lod); }
        case 3: { return sample_tier(tier_512, uv, 8.0, lod); }
        case 6: { return sample_tier(bc1_atlas, uv, 16.0, lod); }
        case 7: { return sample_tier(bc3_atlas, uv, 16.0, lod); }
        default: { return textureSampleLevel(glyph_atlas, glyph_sampler, uv, 0.0); }
    }
}

// The mip level of a pixel. A quad without levels has `max_level` 0.
fn quad_lod(ddx: vec2<f32>, ddy: vec2<f32>, max_level: u32) -> f32 {
    let texels = max(length(ddx * ATLAS_SIZE), length(ddy * ATLAS_SIZE));
    return clamp(log2(max(texels, 1.0)), 0.0, f32(max_level));
}

// Alpha of one more mask; a free slot covers nothing away.
fn extra_mask_coverage(tex_index: i32, uv: vec2<f32>) -> f32 {
    if tex_index < 0 {
        return 1.0;
    }
    return sample_tiered_texture(tex_index, uv, 0.0).a;
}

// filterMode NEAREST: sample level 0 at the centre of the texel that holds `uv`.
fn sample_nearest_texture(tex_index: i32, uv: vec2<f32>) -> vec4<f32> {
    let texel = (floor(uv * ATLAS_SIZE) + 0.5) / ATLAS_SIZE;
    return sample_tiered_texture(tex_index, texel, 0.0);
}

// Border colour of CLAMPTOBLACK, CLAMPTOBLACKADDITIVE and CLAMPTOWHITE.
// `edge_distance` is the distance to the file edge in texels, negative outside.
fn apply_wrap_border(
    tex_color: vec4<f32>,
    flags: u32,
    edge_distance: vec2<f32>,
) -> vec4<f32> {
    let kind = (flags >> FLAG_BORDER_SHIFT) & 3u;
    if kind == 0u {
        return tex_color;
    }
    var weight = clamp(edge_distance + 0.5, vec2<f32>(0.0), vec2<f32>(1.0));
    if (flags & FLAG_NEAREST) != 0u {
        weight = step(vec2<f32>(0.0), edge_distance);
    }
    var border = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if kind == 2u {
        border = vec4<f32>(0.0);
    } else if kind == 3u {
        border = vec4<f32>(1.0);
    }
    return mix(border, tex_color, weight.x * weight.y);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Compute derivatives before any control-flow branch (WGSL uniformity requirement).
    let tex_ddx = dpdx(in.tex_coords);
    let tex_ddy = dpdy(in.tex_coords);

    var color: vec4<f32>;
    const FLAG_COOLDOWN_SWIPE: u32 = 0x200u;

    if in.tex_index < 0 {
        // Solid color or pending texture (-1 = solid, -2 = pending)
        color = prepare_solid_color(in.color);
    } else {
        // Textured quad - sample from the appropriate tier atlas
        var tex_color: vec4<f32>;
        if (in.flags & FLAG_NEAREST) != 0u && in.tex_index != TEX_INDEX_GLYPH {
            tex_color = sample_nearest_texture(in.tex_index, in.tex_coords);
        } else {
            let lod = quad_lod(tex_ddx, tex_ddy, (in.flags >> MAX_LEVEL_SHIFT) & 15u);
            tex_color = sample_tiered_texture(in.tex_index, in.tex_coords, lod);
        }
        color = modulate_texture(
            apply_wrap_border(tex_color, in.flags, in.local_uv),
            in.color,
            in.tex_index != TEX_INDEX_GLYPH,
        );
    }

    let blend_mode = in.flags & 0xFFu;

    // Circle clip (for minimap) — uses local_uv which is preserved across atlas remapping
    const FLAG_CIRCLE_CLIP: u32 = 0x100u;
    if (in.flags & FLAG_CIRCLE_CLIP) != 0u {
        let centered = in.local_uv * 2.0 - 1.0;
        let dist = length(centered);
        color.a *= 1.0 - smoothstep(0.96, 1.0, dist);
    }

    // Cooldown swipe — radial clock wipe, clockwise.
    // mask_tex_coords holds progress (0.0 = fully covered, 1.0 = fully revealed) and the start
    // of the sweep, both in turns from 12 o'clock. Passed pixels are discarded.
    if (in.flags & FLAG_COOLDOWN_SWIPE) != 0u {
        let progress = in.mask_tex_coords.x;
        let start = in.mask_tex_coords.y;
        let centered = in.local_uv * 2.0 - 1.0;
        let turn = atan2(centered.x, -centered.y) / 6.2831853;
        if fract(turn - start) < progress {
            color.a = 0.0;
        }
    }

    // Desaturation — convert to greyscale using luminance weights.
    // Applied before masking so the mask alpha still works correctly.
    const FLAG_DESATURATE: u32 = 0x400u;
    if (in.flags & FLAG_DESATURATE) != 0u {
        let lum = dot(color.rgb, vec3f(0.2126, 0.7152, 0.0722));
        color = vec4f(vec3f(lum), color.a);
    }

    // Mask coverage comes from alpha; opaque mask pixels may have black RGB.
    var mask_coverage = 1.0;
    if in.mask_tex_index >= 0 {
        let mask_color = sample_tiered_texture(in.mask_tex_index, in.mask_tex_coords, 0.0);
        mask_coverage = mask_color.a;
        // Minimap accepts the native opaque grayscale circle and alpha masks.
        const FLAG_MASK_LUMINANCE: u32 = 0x800u;
        if (in.flags & FLAG_MASK_LUMINANCE) != 0u {
            mask_coverage = min(mask_coverage, dot(mask_color.rgb, vec3f(0.2126, 0.7152, 0.0722)));
        }
    }
    // INFERRED: the coverages of several masks multiply.
    let extra_index = in.extra_mask_tex_index;
    let extra_uv = in.extra_mask_tex_coords;
    mask_coverage *= extra_mask_coverage(extra_index.x, extra_uv.xy);
    mask_coverage *= extra_mask_coverage(extra_index.y, extra_uv.zw);
    mask_coverage *= extra_mask_coverage(extra_index.z, in.last_mask_tex_coords);
    if blend_mode == BLEND_MODULATE {
        // A fully masked fragment has a neutral multiplicative color.
        return vec4f(mix(vec3f(1.0), color.rgb, mask_coverage), 1.0);
    }
    if blend_mode == BLEND_OPAQUE {
        color.a = 1.0;
    }
    color.a *= mask_coverage;

    // Premultiplied alpha output: pipeline uses src + dst * (1 - src.a).
    // Standard alpha: premultiply color by alpha for correct blending.
    // Additive: premultiply then zero alpha so dst is fully preserved (src + dst).
    color = vec4f(color.rgb * color.a, color.a);
    if blend_mode == BLEND_ADDITIVE {
        color.a = 0.0;
    }

    return color;
}
