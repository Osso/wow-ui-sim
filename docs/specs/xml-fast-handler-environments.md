# XML fast-handler environments

Generated fast XML handlers must use the same loading environment as the XML scripts they replace. This covers Retail secure-addon and scoped XML loading; it does not change Blizzard Lua.

## What it must do

- [x] A fast handler created while loading a secure addon resolves globals from its secure environment.
- [ ] A scoped script environment, when supplied, takes precedence over the addon environment.
- [ ] Public-addon handlers retain the public environment.

- [x] Inline `IsShown` / `Hide` / `Show` toggles resolve the current global path when invoked. A target can be declared later in XML or replaced after binding.

## How it works

- [XML template system](../xml-template-system.md)

## Implementation inventory

- `crates/sim-frames/src/lua_api/globals/create_frame/template_chain/builders.rs` prepares generated handler factories.
- `crates/sim-frames/src/lua_api/globals/create_frame/template_chain/builder_global_family/tooltip_misc.rs` resolves visibility toggle paths in the handler environment.

## Tests asserting this spec

- `tests/store_tree.rs::store_product_card_buy_button_click_completes_without_store_upvalue_error` exercises the original secure Store purchase path.
- `tests/store_tree.rs::store_notice_show_updates_cover` checks the notice-to-cover transition.

- `tests/xml_templates/inline_flow/conditionals_checked.rs` checks a late, replaced nested target.
- `tests/tooltip_instance_lock.rs` clicks the original Raid Info button, declared before its target in `RaidFrame.xml`.

## Known gaps (current cycle)

- [ ] Deferred template instantiation and per-file environment overrides need independent proof.
- [ ] Scoped and public environment preservation need separate behavioral tests.

## Out of scope

Changes to Blizzard Store code and unrelated secure-environment policy are excluded.
