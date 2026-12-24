# Retail cooldown activation

Contract for the original Retail panel consumer.

## What it must do

- [x] INFERRED: a positive `SetCooldown` activates an explicitly hidden Cooldown widget in Retail. Original Toy Box cooldown updates show the supplied timing and hide inactive cooldowns.
- [x] INFERRED: Mists, Era and Anniversary do the same, and `Clear` hides the widget. Their `CooldownFrameTemplate` is hidden, and `Blizzard_ActionBar/Shared/ActionButton.lua` calls only `SetCooldown` and `Clear`. Wrath does not: `FrameXML/Cooldown.lua:2-9` calls `Show` and `Hide` itself.
- [x] INFERRED (R88h237): a Retail `A_Admin.SetItemCooldown` start or clear for a catalog toy emits `SPELL_UPDATE_COOLDOWN` for the original Toy Box and retains `BAG_UPDATE_COOLDOWN`. The native event set and order are UNKNOWN.

## Implementation inventory

- `src/lua_api/frame/methods/widgets/cooldown.rs`.

## Tests asserting this spec

- `tests/retail_visible_ui_12.rs`.
- `tests/spell_casting.rs`: `original_action_button_shows_charges_only_for_a_charge_spell`, all clients except Wrath.
- `tests/ui_fix_67.rs`: two visible toy buttons must refresh without a hover or manually injected event, then agree with the original tooltip.

## Known gaps (current cycle)

- Native behavior for explicitly hidden widgets and other profiles is unverified. Original `Blizzard_Collections/Blizzard_CollectionTemplates.lua:8–46` and `Blizzard_FrameXMLUtil/Cooldown.lua:2–9`.
