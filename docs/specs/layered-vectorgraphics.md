# Layered XML VectorGraphics

Retail and Forever load `<VectorGraphics>` from `<Layers><Layer>` in addon XML and in instantiated frame templates. See [Layered VectorGraphics](../wiki/systems/xml-template-system.md#layered-vectorgraphics) for the address-level evidence from clean-room item 46.

## What it must do

- [x] Ignore `alpha` and `hidden` attributes on the region.
- [x] Apply `<Color>` RGBA as vertex color on Forever. Retail does not apply child colors.
- [x] On a missing layered template, report `Couldn't find inherited node: NAME`, using the cursor from before the region load when source locations are enabled. Load the local region, following regions, child frames, and animations. Layered Texture reports the same miss without changing its existing template application. A direct Lua `CreateVectorGraphics` call still rejects a missing template.
- [x] Use the enclosing layer's draw sub-level, clamped to `[-8, 7]`.
- [x] Give a region two corner points relative to its parent only when neither the element nor its templates have an anchor or `setAllPoints`. The points of the element, else those of the template, are the only points, as for `<Texture>` and `<MaskTexture>` (INFERRED for `<VectorGraphics>` from the shared Region loader of item 46). A `<Line>` never gets default corners.

## How it works

- [XML template system and native evidence](../wiki/systems/xml-template-system.md#layered-vectorgraphics)
- [XML warning cursor](../wiki/systems/addon-loading.md#animationgroup-warning-location)

## Implementation inventory

- `crates/sim-xml/src/types_elements.rs` — layered region declarations.
- `src/xml/diagnostics/layer_templates.rs` — diagnostic source positions and missing-template status text.
- `src/loader/xml_layer_batch.rs` — template lookup and layer creation.
- `src/loader/xml_vector_graphics.rs` — local region properties.

## Tests asserting this spec

- `tests/wowless_lua_warnings.rs` — `vector_graphics_xml_*` tests for region state, frame continuation, and warning text and position.

## Out of scope

- XML `file` loading, vector geometry and rendering, VectorGraphics-specific template definitions, and any inherited field effects not supplied by the existing factory. Item 46 does not establish later effects from Lua callbacks or rendering.
