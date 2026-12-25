# XML frame input and behaviour attributes

Attributes of a frame node in XML that set input and behaviour flags. One
function applies them for every creation route:
`src/lua_api/globals/template/direct/node_flags.rs`. See the
[XML template system](../wiki/systems/xml-template-system.md).

## What it must do

Order and routes:

- [ ] Apply the intrinsic node, then the templates (own bases first, left to
  right), then the element.
- [ ] Give the same result for an XML element, a child of a plain XML frame,
  `CreateFrame` with a template, a child of a template and `CreateFrame` with an
  intrinsic type.
- [ ] An absent attribute changes nothing.

Input, switch on only (`false` does nothing, also against a widget default):

- [ ] `enableMouse="true"` switches on mouse clicks and mouse motion.
- [ ] `enableMouseClicks="true"` switches on mouse clicks only.
- [ ] `enableMouseMotion="true"` switches on mouse motion only.
- [ ] `enableKeyboard="true"` switches on keyboard input.

Behaviour, the last explicit value wins (`true` or `false`):

- [ ] `toplevel`, `movable`, `resizable`, `clampedToScreen`,
  `flattenRenderLayers`, `dontSavePosition`.
- [ ] A later `HitRectInsets` element replaces all four insets.

Not inherited:

- [ ] A frame does not take `id` from a template.

## How it works

- [XML template system](../wiki/systems/xml-template-system.md)

## Implementation inventory

- `crates/sim-xml/src/types.rs`: parsed attributes.
- `src/lua_api/globals/template/direct/node_flags.rs`: applies one node.
- `src/lua_api/globals/create_frame/template_chain.rs`: intrinsic and template
  nodes.
- `src/lua_api/globals/create_frame/template_chain/runtime.rs`: child nodes of
  templates.
- `src/loader/xml_frame/setup.rs`: XML element nodes.

## Tests asserting this spec

- `src/loader/tests/xml_node_flags.rs`
- `src/loader/tests/xml_basics_extra.rs`: `slider_orientation_attribute_applies`
- `src/loader/tests/mod.rs`: `test_xml_hit_rect_insets`

## Known gaps (current cycle)

- [ ] Scripts in XML switch input on unless `autoEnableInput="false"`. The
  simulator does this for `OnMouseWheel`, and for `OnEnter`, `OnLeave`,
  `OnMouseDown` and `OnMouseUp` only when the loader installs the handler with
  `SetScript`. It does not read `autoEnableInput` for the mouse handlers.
- [ ] `enableMouseWheel` is not read. No Blizzard XML of the seven profiles uses
  it.
