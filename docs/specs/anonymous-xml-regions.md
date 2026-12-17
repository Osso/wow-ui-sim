# Anonymous XML regions

On Retail and WowForever, unnamed XML `<Texture>`/`<Line>`/`<MaskTexture>` and
`<FontString>` layer children are created with a nil name, so no `__tex_N` or
`__fs_N` synthetic name is published to `_G` or a secure environment. Other
profiles keep the legacy synthetic-name behavior unchanged.

## What it must do

- [x] Anonymous layer-batch textures/fontstrings pass nil, never a generated `__tex_N`/`__fs_N` name, on Retail and WowForever.
- [x] The direct fontstring path (`create_fontstring_from_xml_with_ref`) follows the same rule.
- [x] Explicit names, including lookalikes such as `$parent.__tex_42`, publish exactly as before.
- [x] `parentKey`, `parentArray`, text, anchors, and texture animations keep attaching to the same created child.
- [x] An ancestor-derived alias such as `$parentIcon` on an unnamed owner never replaces its explicit `parentKey="Icon"` binding.
- [x] No name-prefix filtering and no after-the-fact global deletion; the synthetic name is never created.
- [x] An unkeyed unnamed direct XML wrapper publishes its layer keys on the named ancestor used for `$parent` without reparenting the region.
- [x] A nil-named template wrapper parent forwards parent-key publication to its parent, matching the legacy `__tpl_` wrapper path. Layer keys and arrays must not cross a Lua-created anonymous template root to reach a named ancestor.

## How it works

The batch generator passes `nil` as the create name for anonymous regions and
stages the created handles in a chunk-local table returned through
`LoaderEnv::exec_generated`. Rust extracts widget ids from that table and uses
them for attachments, animation setup, and fontstring text sync. Both named and anonymous regions use the same identity path. A single font string returns its handle directly.

## Implementation inventory

- `src/loader/xml_layer_batch.rs` — staging, generated-chunk execution, id-based attachments/anims/text sync, unnamed-wrapper forwarding.
- `src/loader/xml_texture.rs` — optional create name; animation targets by id.
- `src/loader/xml_fontstring.rs` — optional create name, staged return, id-based text/parent-key sync.
- `src/loader/xml_lua_args.rs` — nil name binding and the Retail/WowForever gate.
- `src/lua_api/loader_env.rs` — `exec_generated` returns chunk values.

## Tests asserting this spec

- `tests/xml_templates/registry.rs` — direct XML and runtime wrapper aliases, unchanged Rust hierarchy.
- `tests/wowless_anonymous_regions.rs` — no `_G` leak, explicit lookalikes stay, parentKey/parentArray/text, animations, sibling anchors.

## Out of scope

- Runtime template/child creation outside the XML layer batch and direct fontstring paths.
- Legacy-profile behavior changes.
