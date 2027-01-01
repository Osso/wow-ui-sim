# Spell item condition match

VERIFIED: Retail `ItemDocumentation.lua:154–166` and PTR `ItemDocumentation.lua:176` declare an ItemLocation to Boolean query. Retail `Blizzard_FrameXMLUtil.toc` selects `ItemUtil.lua` for Game, and `ItemUtil.lua:129–130` uses the result to accept or reject bag item targets.

## What it must do

- [ ] INFERRED: An owned item matches only an observation supplied for that item identity and the pending spell. Equal template IDs do not share decisions.
- [ ] INFERRED: Clearing a supplied match or removing the pending condition makes the query reject the item.

INFERRED: `A_Admin.SetSpellItemConditionMatch(spellID, itemLocation, matches)` sets or clears a match for an owned item identity and a spell. The query reports that observation only while the supplied pending spell requests an item condition. Unsupplied or missing items do not match. Equal item template IDs do not share the decision. Updating [owned item context](owned-item-context.md) must preserve this condition. Clearing it must not clear an enchanting match.

## Implementation and tests

- `crates/sim-items/src/c_api/item_spell/spell_item_condition.rs` validates the Lua-facing query and simulator input.
- `src/c_api/item_overlay/owned_context.rs` stores the condition with the other owned-item observations and matches the pending spell.
- `tests/retail_visible_ui_audit6.rs` drives the original Blizzard consumer.

VERIFIED R88h167: the consumer checks that the item exists before it calls the predicate. UNKNOWN: Exact native registration at the examined builds, condition database, and direct behavior on malformed or missing locations. INFERRED: The simulator rejects a malformed location as an argument error.
