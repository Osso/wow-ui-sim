# Glow / Blend Mode Support

## Current State

The old additive-blend blockers are no longer current. XML/Lua/shader support now carries blend
mode through to the GPU, and the old 1.5x alpha-boost workaround is gone.

### What works

- **GlowEmitter lifecycle** — `GlowEmitterMixin` + `EffectFactory` create, pool, position and animate glow frames correctly
- **Animation** — alpha pulses between 0.5–1.0 via animation groups
- **XML blend mode parsing** — texture XML now preserves `alphaMode` / `blendMode`
- **Runtime blend mode** — `SetBlendMode()` / `GetBlendMode()` now persist raw WoW mode strings on the frame
- **Shader blending** — additive quads now premultiply color and zero output alpha, which works with the existing premultiplied-alpha pipeline
- **Button highlights** — still use `BlendMode::Additive`

### Remaining gaps

1. **`SetBorderBlendMode()` doesn't exist** — `GlowEmitter.lua` calls `self.NineSlice:SetBorderBlendMode("ADD")` but no Rust handler exists

2. **Glow-specific validation is incomplete** — additive blending itself works, but this plan still needs an end-to-end proof that actual glow/nine-slice consumers render correctly

### Updated data flow

```
XML alphaMode="ADD" / blendMode="ADD" ──> TextureXml
                                               │
Lua SetBlendMode()                    ────────> Frame.alpha_mode + Frame.blend_mode
                                               │
render.rs / quad builders             ────────> QuadVertex.flags carry blend mode
                                               │
quad.wgsl additive path               ────────> premultiply rgb, zero alpha
                                               │
pipeline.rs premultiplied alpha       ────────> src + dst for additive quads
```

## Implementation Plan

### Step 1: Add `blend_mode` to `Frame` struct

**File:** `crates/sim-base/src/widget/frame.rs`

Add field after `nine_slice_layout`:
```rust
pub blend_mode: BlendMode,
```

Add default `BlendMode::Alpha` to `frame_defaults!` macro.

Import `BlendMode` from `crate::render`.

### Step 2: Parse `alphaMode` from XML

**File:** `src/xml/types.rs`

Add to `TextureXml`:
```rust
#[serde(rename = "@alphaMode")]
pub alpha_mode: Option<String>,
```

### Step 3: Propagate XML `alphaMode` to Frame during loading

**File:** `src/loader/xml_texture.rs` (or wherever textures are loaded from XML into Frame)

When creating a texture Frame from `TextureXml`, map the `alpha_mode` string to `BlendMode`:
```rust
frame.blend_mode = match tex_xml.alpha_mode.as_deref() {
    Some("ADD") => BlendMode::Additive,
    _ => BlendMode::Alpha,
};
```

### Step 4: Implement `SetBlendMode` / `GetBlendMode`

**File:** `src/lua_api/frame/methods/methods_texture.rs:96`

Replace stub with real implementation:
```rust
methods.add_method("SetBlendMode", |_, this, mode: String| {
    let blend = match mode.as_str() {
        "ADD" => BlendMode::Additive,
        _ => BlendMode::Alpha,  // "BLEND", "DISABLE", "MOD", "ALPHAKEY"
    };
    this.state.borrow_mut().widgets.get_mut(this.id).blend_mode = blend;
    Ok(())
});

methods.add_method("GetBlendMode", |_, this, ()| {
    let state = this.state.borrow();
    let frame = state.widgets.get(this.id);
    Ok(match frame.blend_mode {
        BlendMode::Additive => "ADD",
        BlendMode::Alpha => "BLEND",
    })
});
```

Also update the pool_api stub at `src/lua_api/globals/pool_api.rs:46`.

### Step 5: Use `frame.blend_mode` in rendering

**File:** `src/iced_app/render.rs`

In `build_texture_quads`, replace hardcoded `BlendMode::Alpha` with `f.blend_mode`:
```rust
// Before
batch.push_textured_path(bounds, tex_path, [1.0, 1.0, 1.0, f.alpha], BlendMode::Alpha);

// After
batch.push_textured_path(bounds, tex_path, [1.0, 1.0, 1.0, f.alpha], f.blend_mode);
```

Apply to all `push_textured_path*` calls in `build_texture_quads` and `emit_tiled_texture`.

### Step 6: Two-pipeline rendering for additive blend

**File:** `crates/sim-gui/src/render/shader/pipeline.rs`

The core problem: wgpu blend state is per-pipeline, not per-draw-call. Quads with different blend modes can't use the same pipeline.

**Option A: Two pipelines, two passes (recommended)**

Add a second pipeline with additive blend state:
```rust
wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::SrcAlpha,
        dst_factor: wgpu::BlendFactor::One,  // key difference: One instead of OneMinusSrcAlpha
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
}
```

Split `QuadBatch` into two sub-batches (alpha and additive) during prepare, or maintain two `QuadBatch` instances. Render alpha batch first, then additive batch with the second pipeline.

Store both pipelines in `WowUiPipeline`:
```rust
pub struct WowUiPipeline {
    pipeline_alpha: wgpu::RenderPipeline,
    pipeline_additive: wgpu::RenderPipeline,
    // ...
}
```

In `render()`, do two draw calls in the same render pass:
```rust
// Draw alpha-blended quads
render_pass.set_pipeline(&self.pipeline_alpha);
render_pass.draw_indexed(0..self.alpha_index_count, 0, 0..1);

// Draw additive quads
render_pass.set_pipeline(&self.pipeline_additive);
render_pass.draw_indexed(0..self.additive_index_count, 0, 0..1);
```

**Option B: Shader-only approximation (simpler, less correct)**

Keep single pipeline. In the shader, for additive quads, pre-multiply color by alpha and set alpha to 0 — this makes standard alpha blending approximate additive:
```wgsl
if blend_mode == BLEND_ADDITIVE {
    color = vec4(color.rgb * color.a, 0.0);
}
```

With `ALPHA_BLENDING`: `output = src * src.a + dst * (1 - src.a)` becomes `output = (rgb * a) * 0 + dst * (1 - 0) = dst` — that's wrong. This doesn't work. **Option A is required.**

### Step 7: Removed

The old shader workaround is already gone. `quad.wgsl` now uses the correct additive path:
premultiply color, then set `alpha = 0.0` for additive quads so the premultiplied-alpha pipeline
preserves destination color while adding source light.

### Step 8: Stub `SetBorderBlendMode`

**File:** `src/lua_api/frame/methods/` (wherever NineSlice/frame methods live)

Add a no-op for now — the NineSlice system would need per-piece blend modes for full support, which is a larger change:
```rust
methods.add_method("SetBorderBlendMode", |_, _this, _mode: String| Ok(()));
```

## Build sequence

1. `Frame.blend_mode` field + default (step 1)
2. XML parsing (steps 2-3) — glow textures get `Additive` from XML
3. Lua API (step 4) — `SetBlendMode` sets `Additive` at runtime
4. Render propagation (step 5) — `build_texture_quads` reads `frame.blend_mode`
5. Two-pipeline split (step 6) — GPU actually does additive blending
6. Clean up shader hack (step 7) + stub `SetBorderBlendMode` (step 8)

Steps 1-4 can be done without visual change (additive flag flows through but hits same pipeline). Step 5-6 is where the visual fix happens.

## WoW blend modes for reference

| Mode | Description | GPU blend |
|------|-------------|-----------|
| `BLEND` | Standard alpha | `src * src.a + dst * (1 - src.a)` |
| `ADD` | Additive (glow) | `src * src.a + dst` |
| `MOD` | Modulative | `src * dst` |
| `DISABLE` | No blending | `src` (opaque) |
| `ALPHAKEY` | Alpha test | Discard if alpha < threshold |

Only `ADD` is needed now. `MOD`/`DISABLE`/`ALPHAKEY` can be added later with additional pipeline variants if needed.
