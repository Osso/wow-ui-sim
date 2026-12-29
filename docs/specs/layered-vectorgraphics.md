# Layered XML VectorGraphics

Retail and Forever load `<VectorGraphics>` from `<Layers><Layer>` in addon XML and in instantiated frame templates. See [Layered VectorGraphics](../wiki/systems/xml-template-system.md#layered-vectorgraphics) for the address-level evidence from clean-room item 46.

## What it must do

- [x] Ignore `alpha` and `hidden` attributes on the region.
- [x] Apply `<Color>` RGBA as vertex color on Forever. Retail does not apply child colors.
- [x] On a missing layered template, report `Couldn't find inherited node: NAME`, using the cursor from before the region load when source locations are enabled. Load the local region, following regions, child frames, and animations. Layered Texture reports the same miss without changing its existing template application. A direct Lua `CreateVectorGraphics` call still rejects a missing template.
- [x] Use the enclosing layer's draw sub-level, clamped to `[-8, 7]`.
- [x] Give a region two corner points relative to its parent only when neither the element nor its templates have an anchor or `setAllPoints`. The points of all levels add up, bases first, as for `<Texture>` and `<MaskTexture>` (INFERRED for `<VectorGraphics>` from the shared Region loader of item 46). A `<Line>` never gets default corners.
- [ ] Take the parts of each level of its texture templates that every region has: mixin, key values, scale, size, points, `parentKey`, `parentArray`, animation groups and scripts, then `OnLoad` and `OnShow`. The image, the color, `alpha` and `hidden` of a texture template do not apply. The XML element and `CreateVectorGraphics` do the same, the factory inside the call (**INFERRED** from the shared Region loader of item 46 and from clean-room 475 and 477; no answer traces this factory).

## How it works

- [XML template system and native evidence](../wiki/systems/xml-template-system.md#layered-vectorgraphics)
- [XML warning cursor](../wiki/systems/addon-loading.md#animationgroup-warning-location)

## Implementation inventory

- `crates/sim-xml/src/types_elements.rs` — layered region declarations.
- `src/xml/diagnostics/layer_templates.rs` — diagnostic source positions and missing-template status text.
- `src/loader/xml_layer_batch.rs` — template lookup and layer creation.
- `src/loader/xml_vector_graphics.rs` — the element and the parts that it takes from texture templates.
- `src/loader/region_template.rs` — the same content for `CreateVectorGraphics`.

## Tests asserting this spec

- `tests/wowless_lua_warnings.rs` — `vector_graphics_xml_*` tests for region state, frame continuation, and warning text and position; `vector_graphics_gets_the_region_content_of_every_template_level` for both ways.

## Out of scope

- XML `file` loading, vector geometry and rendering, VectorGraphics-specific template definitions. Item 46 does not establish later effects from Lua callbacks or rendering.
