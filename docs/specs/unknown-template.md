# Unknown template names

What happens when a template name has no XML node. The rules are **VERIFIED** on Retail and Forever (clean-room answer 682) and **INFERRED** on PTR. Wrath, Mists, Era and Anniversary are **UNKNOWN**: there `CreateFrame` still ignores the name.

## What it must do

- [x] `CreateFrame` with an unknown name makes nothing: no frame, no global name, no OnLoad of the other templates. The error is `CreateFrame(): Couldn't find inherited node 'LIST'`, then a new line with `No Lua Taint` or `Lua Taint: NAME`. LIST is the whole fourth argument, also when only one of its names is unknown.
- [x] The order of the checks: an empty frame type; then for each name of the list from left to right: unknown, recursive, forbidden for a tainted caller; the unknown frame type last.
- [x] A name is known if any kind of XML node has it: frame, texture, font string, font, animation or animation group (clean-room item 43b).
- [x] A known template whose own `inherits` has an unknown name does not stop the frame. The other templates apply, and `LUA_WARNING` gets `Couldn't find inherited node: NAME`.
- [x] An XML frame with an unknown name in `inherits` is made, with the same warning. A virtual frame gives no warning at its declaration, but for each frame that applies it while the name is still unknown.
- [x] With `enableSourceLocationLookup` the warning starts with `<file>:<line> ` of the node with the bad `inherits`. Without it there is no prefix; `UnknownFile` is not written (**UNKNOWN** when the client does).
- [x] `CreateFrameWithOptions` refuses an unknown name too, with its own function name in the text (**INFERRED**).

The region and animation factories have the same rule with other texts: [XML templates](../wiki/systems/xml-template-system.md), [animation factory](animation-factory.md).

## Implementation inventory

- `crates/sim-xml/src/template.rs`: `missing_template_warnings`, cached with the template chain.
- `crates/sim-frames/src/lua_api/globals/create_frame/template_scope.rs`: `requested_scope` (refusal), `warn_missing_templates`.
- `crates/sim-system/src/xml/diagnostics/layer_templates.rs`: the place of a frame's `inherits`.
- Callers of the warning: `src/lua_api/globals/create_frame/mod.rs` (Lua), `template_chain/runtime.rs` (children of templates), `src/loader/xml_frame/setup.rs` (XML).

## Tests asserting this spec

- `tests/wowless_lua_warnings.rs`: `create_frame_refuses_an_unknown_template`, `an_xml_frame_with_an_unknown_template_is_made_with_a_warning`
- `tests/wowless_loader_templates.rs`: the region and animation factories

## Stock code

Retail 70688, PTR and Forever, 2027-01-02: no stock file reached an unknown name at start, login, character selection or character creation, with all load-on-demand add-ons and with each class. The names in loaded Lua files without a template belong to files that the TOC excludes (Forever class bars and garrison pages, PTR gamepad), or to `Blizzard_TimerunningCharacterCreate`, which stock Lua loads when it needs it.
