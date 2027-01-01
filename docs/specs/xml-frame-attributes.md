# XML frame input and behaviour attributes

Attributes of a frame node in XML that set input and behaviour flags. One
function applies them for every creation route:
`crates/sim-frames/src/lua_api/globals/template/direct/node_flags.rs`. Input defaults and script
handlers: [frame input](frame-input.md).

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
- [ ] `ignoreParentAlpha`, `ignoreParentScale`, `collapsesLayout` of frames, textures and font
  strings: as `SetIgnoreParentAlpha`, `SetIgnoreParentScale`, `SetCollapsesLayout`. Not on Wrath.
- [ ] `ignoreChildrenForBounds`, `fixedFrameStrata` of frames: as `SetIgnoringChildrenForBounds`,
  `SetFixedFrameStrata`. Not on Wrath.
- [ ] `registerForDrag`, `passThroughButtons`: a list of mouse buttons with commas; a later list
  replaces the earlier one. Not on Wrath.
- [ ] `roundLayoutToNearestPixel` of frames, textures and font strings: as
  `SetRoundLayoutToNearestPixel`. Retail, PTR and Forever only, as the method.
- [ ] `nonspacewrap` of a font string: as `SetNonSpaceWrap`.
- [ ] `numeric`, `alphabeticOnly`, `countInvisibleLetters`, `visibleBytes` of an EditBox: as
  `SetNumeric`, `SetAlphabeticOnly`, `SetCountInvisibleLetters`, `SetVisibleTextByteLimit`.
- [ ] `autoFocus` of an EditBox: as `SetAutoFocus`, after `hidden` of the same node
  ([focus rules](editbox-focus-callbacks.md)).
- [ ] `valueStep`, `obeyStepOnDrag` of a Slider: as `SetValueStep`, `SetObeyStepOnDrag`; the XML
  value moves to the step without a call of `OnValueChanged` (INFERRED).
- [x] `checked` of a CheckButton, `hyperlinkFormat` of a SimpleHTML.
- [ ] `useCircularEdge` of a Cooldown.

Not inherited:

- [ ] A frame does not take `id` from a template.

Order:

- [ ] The own `id` of a frame applies before its templates, so OnLoad of a
  template child reads it with `self:GetParent():GetID()`.

## How it works

- [XML template system](../wiki/systems/xml-template-system.md)

## Implementation inventory

- `crates/sim-xml/src/types.rs`: parsed attributes.
- `crates/sim-frames/src/lua_api/globals/template/direct/node_flags.rs`: applies one node.
- `src/lua_api/globals/create_frame/template_chain.rs`: intrinsic and template
  nodes.
- `src/lua_api/globals/create_frame/template_chain/runtime.rs`: child nodes of
  templates.
- `src/loader/xml_frame/setup.rs`: XML element nodes.

## Tests asserting this spec

- `src/loader/tests/xml_node_flags.rs`
- `tests/xml_widget_values/flags.rs`
- `src/loader/tests/xml_basics_extra.rs`: `slider_orientation_attribute_applies`
- `src/loader/tests/mod.rs`: `test_xml_hit_rect_insets`

## Known gaps (current cycle)

- [ ] `enableMouseWheel` is not read. No Blizzard XML of the seven profiles uses
  it.
