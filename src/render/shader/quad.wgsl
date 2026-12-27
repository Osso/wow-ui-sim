// WoW UI Quad Shader
//
// Renders textured/colored quads for UI elements.
// Supports solid colors and tiered 2D texture sampling.
// Textures are stored in 5 tier atlases: 64x64, 128x128, 256x256, 512x512, 2048x2048 cells.
// Each tier is a large 2D texture with textures packed in a grid.
// tex_index encodes tier: 0-4 for the 5 tiers.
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
var tier_2048: texture_2d<f32>;   // Atlas for 2048x2048 textures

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
    // Second and third mask of the region: indices, and UVs in xy and zw.
    @location(8) extra_mask_tex_index: vec2<i32>,
    @location(9) extra_mask_tex_coords: vec4<f32>,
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
    @location(7) @interpolate(flat) extra_mask_tex_index: vec2<i32>,
    @location(8) @interpolate(linear) extra_mask_tex_coords: vec4<f32>,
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

    return out;
}

// Blend mode constants
const BLEND_ALPHA: u32 = 0u;
const BLEND_ADDITIVE: u32 = 1u;
const BLEND_MODULATE: u32 = 2u;
const BLEND_OPAQUE: u32 = 3u;
const FLAG_NEAREST: u32 = 0x1000u;
const FLAG_BORDER_SHIFT: u32 = 13u;
const FLAG_TRILINEAR: u32 = 0x8000u;
const TEX_INDEX_GLYPH: i32 = 5;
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

// The common tint/desaturation path works on straight RGB.
fn unpremultiply_sample(sample: vec4<f32>) -> vec4<f32> {
    if sample.a <= 0.0 {
        return vec4<f32>(0.0);
    }
    return vec4<f32>(min(sample.rgb / sample.a, vec3<f32>(1.0)), sample.a);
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

// One level with premultiplied RGB. The levels before `first_premultiplied` hold
// straight RGB.
fn premultiplied_tier_mip(
    tex: texture_2d<f32>,
    uv: vec2<f32>,
    cell_origin: vec2<f32>,
    cell_uv: f32,
    lod: f32,
    first_premultiplied: f32,
) -> vec4<f32> {
    let texel = sample_tier_mip(tex, uv, cell_origin, cell_uv, lod);
    if lod < first_premultiplied {
        return vec4<f32>(texel.rgb * texel.a, texel.a);
    }
    return texel;
}

// filterMode LINEAR draws the nearest level, TRILINEAR a mix of two levels.
fn sample_tier(
    tex: texture_2d<f32>,
    uv: vec2<f32>,
    ddx: vec2<f32>,
    ddy: vec2<f32>,
    grid_size: f32,
    max_lod: f32,
    first_premultiplied: f32,
    trilinear: bool,
) -> vec4<f32> {
    let rho = max(length(ddx * ATLAS_SIZE), length(ddy * ATLAS_SIZE));
    var lod = clamp(log2(max(rho, 1.0)), 0.0, max_lod);
    if !trilinear {
        lod = floor(lod + 0.5);
    }
    let cell_origin = floor(uv * grid_size) / grid_size;
    let cell_uv = 1.0 / grid_size;
    let mip_floor = floor(lod);
    let frac_lod = fract(lod);
    if frac_lod <= 0.001 {
        let texel = sample_tier_mip(tex, uv, cell_origin, cell_uv, mip_floor);
        return select(unpremultiply_sample(texel), texel, mip_floor < first_premultiplied);
    }
    let mip_ceil = min(mip_floor + 1.0, max_lod);
    let sample_floor =
        premultiplied_tier_mip(tex, uv, cell_origin, cell_uv, mip_floor, first_premultiplied);
    let sample_ceil =
        premultiplied_tier_mip(tex, uv, cell_origin, cell_uv, mip_ceil, first_premultiplied);
    return unpremultiply_sample(mix(sample_floor, sample_ceil, frac_lod));
}

// A BC atlas has cells of 256 texels and 7 levels. All of them come from the file
// and hold straight RGB.
fn sample_bc_atlas(
    tex: texture_2d<f32>,
    uv: vec2<f32>,
    ddx: vec2<f32>,
    ddy: vec2<f32>,
    trilinear: bool,
) -> vec4<f32> {
    return sample_tier(tex, uv, ddx, ddy, 16.0, 6.0, 7.0, trilinear);
}

fn sample_rgba_tier(
    tex_index: i32,
    uv: vec2<f32>,
    ddx: vec2<f32>,
    ddy: vec2<f32>,
    trilinear: bool,
) -> vec4<f32> {
    switch tex_index {
        case 0: { return sample_tier(tier_64, uv, ddx, ddy, 64.0, 6.0, 1.0, trilinear); }
        case 1: { return sample_tier(tier_128, uv, ddx, ddy, 32.0, 7.0, 1.0, trilinear); }
        case 2: { return sample_tier(tier_256, uv, ddx, ddy, 16.0, 8.0, 1.0, trilinear); }
        case 3: { return sample_tier(tier_512, uv, ddx, ddy, 8.0, 9.0, 1.0, trilinear); }
        default: { return sample_tier(tier_2048, uv, ddx, ddy, 2.0, 11.0, 1.0, trilinear); }
    }
}

// Sample from the appropriate tier based on tex_index
// tex_index 0-4: tiered RGBA atlases, 5: glyph atlas, 6: BC1 atlas, 7: BC3 atlas
// UV coordinates are already transformed to the correct sub-region
fn sample_tiered_texture(
    tex_index: i32,
    tex_coords: vec2<f32>,
    ddx: vec2<f32>,
    ddy: vec2<f32>,
    trilinear: bool,
) -> vec4<f32> {
    let uv = clamp(tex_coords, vec2<f32>(0.0), vec2<f32>(MAX_ATLAS_UV));

    if tex_index >= 0 && tex_index < 5 {
        return sample_rgba_tier(tex_index, uv, ddx, ddy, trilinear);
    }
    if tex_index == 6 {
        return sample_bc_atlas(bc1_atlas, uv, ddx, ddy, trilinear);
    }
    if tex_index == 7 {
        return sample_bc_atlas(bc3_atlas, uv, ddx, ddy, trilinear);
    }
    return textureSampleLevel(glyph_atlas, glyph_sampler, uv, 0.0);
}

// Alpha of one more mask; a free slot covers nothing away.
fn extra_mask_coverage(tex_index: i32, uv: vec2<f32>, ddx: vec2<f32>, ddy: vec2<f32>) -> f32 {
    if tex_index < 0 {
        return 1.0;
    }
    return sample_tiered_texture(tex_index, uv, ddx, ddy, false).a;
}

// filterMode NEAREST: sample level 0 at the centre of the texel that holds `uv`.
fn sample_nearest_texture(tex_index: i32, uv: vec2<f32>) -> vec4<f32> {
    var size = vec2<f32>(ATLAS_SIZE);
    if tex_index == 6 {
        size = vec2<f32>(textureDimensions(bc1_atlas));
    } else if tex_index == 7 {
        size = vec2<f32>(textureDimensions(bc3_atlas));
    }
    let texel = (floor(uv * size) + 0.5) / size;
    return sample_tiered_texture(tex_index, texel, vec2<f32>(0.0), vec2<f32>(0.0), false);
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
    let mask_ddx = dpdx(in.mask_tex_coords);
    let mask_ddy = dpdy(in.mask_tex_coords);
    let extra_ddx = dpdx(in.extra_mask_tex_coords);
    let extra_ddy = dpdy(in.extra_mask_tex_coords);

    var color: vec4<f32>;
    const FLAG_COOLDOWN_SWIPE: u32 = 0x200u;

    if (in.flags & FLAG_COOLDOWN_SWIPE) != 0u {
        if in.tex_index < 0 {
            color = prepare_solid_color(in.color);
        } else {
            // Cooldown swipes use mask_tex_coords as sample UVs because tex_coords.x
            // is reserved for the radial progress value.
            let tex_color =
                sample_tiered_texture(in.tex_index, in.mask_tex_coords, mask_ddx, mask_ddy, false);
            color = modulate_texture(
                tex_color,
                in.color,
                in.tex_index != TEX_INDEX_GLYPH,
            );
        }
    } else if in.tex_index < 0 {
        // Solid color or pending texture (-1 = solid, -2 = pending)
        color = prepare_solid_color(in.color);
    } else {
        // Textured quad - sample from the appropriate tier atlas
        var tex_color: vec4<f32>;
        if (in.flags & FLAG_NEAREST) != 0u && in.tex_index != TEX_INDEX_GLYPH {
            tex_color = sample_nearest_texture(in.tex_index, in.tex_coords);
        } else {
            let trilinear = (in.flags & FLAG_TRILINEAR) != 0u;
            tex_color =
                sample_tiered_texture(in.tex_index, in.tex_coords, tex_ddx, tex_ddy, trilinear);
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

    // Cooldown swipe — radial clock wipe from 12 o'clock clockwise.
    // tex_coords.x holds progress (0.0 = fully covered, 1.0 = fully revealed).
    // Pixels where the clock sweep has NOT yet passed are kept; passed pixels discarded.
    if (in.flags & FLAG_COOLDOWN_SWIPE) != 0u {
        let progress = in.tex_coords.x;
        // Convert progress to angle threshold (0 → 0, 1 → 2π)
        let threshold = progress * 6.2831853;
        // Compute pixel angle from center, 0 = top, clockwise
        let centered = in.local_uv * 2.0 - 1.0;
        let angle = atan2(centered.x, -centered.y);
        // Remap from [-π, π] to [0, 2π]
        var pixel_angle = angle;
        if pixel_angle < 0.0 {
            pixel_angle += 6.2831853;
        }
        // Keep pixels where pixel_angle >= threshold (not yet swept away)
        if pixel_angle < threshold {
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
        let mask_color =
            sample_tiered_texture(in.mask_tex_index, in.mask_tex_coords, mask_ddx, mask_ddy, false);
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
    mask_coverage *= extra_mask_coverage(extra_index.x, extra_uv.xy, extra_ddx.xy, extra_ddy.xy);
    mask_coverage *= extra_mask_coverage(extra_index.y, extra_uv.zw, extra_ddx.zw, extra_ddy.zw);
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
