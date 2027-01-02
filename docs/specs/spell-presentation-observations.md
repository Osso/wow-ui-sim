# Spell presentation observations

VERIFIED: Forever `SpellDocumentation.lua:139`, `362`, `659` declares modified appearance IDs, item-location spell description and the active toggled spell query. Retail `SpellDocumentation.lua:98`, `321` declares the first two queries, not the toggled query.

## What it must do

- [x] INFERRED: `A_Admin.SetSpellModifiedAppearances(spellID, jsonIDs)` supplies the ordered appearance IDs; the original `TalentFrameBaseMixin:GetItemModifiedAppearanceIDs` (Forever `Blizzard_SharedTalentFrame.lua:956–963`) projects the distinct rows. An absent row yields an empty array.
- [x] INFERRED: `A_Admin.SetSpellToggled(unitToken, spellID, active)` supplies active spell membership. The original Camelot `GamepadFlyoutPopupButtonMixin:UpdateState` (`FlyoutRadial.lua:171–175`) changes the check mark and overlay. The optional unit defaults to player or pet for pet spells.
- [x] INFERRED: for a known spell, the original `SpellMixin:GetSpellDescriptionForItemLocation` (`Blizzard_ObjectAPI/Mainline/Spell.lua:57–59`) returns the existing description model. An unknown spell has zero results. VERIFIED on Retail (answer 482): for a recipe spell the item selects the enchant of the text, so the two scrolls of one recipe have their own amounts; INFERRED: by its item ID, and so on PTR. Another item gives the default enchant. Forever has no such rows. Test: `the_item_selects_the_enchant_of_a_recipe_text`.

## How it works

- [C API boundary](../wiki/index.md)

## Implementation inventory

- `src/c_api/c_spell/presentation.rs` — supplied appearance and active spell observations.
- `src/c_api/c_spell.rs` — spell descriptions and API surface.

## Tests asserting this spec

- `tests/spell_api.rs::original_talent_display_uses_supplied_spell_appearance_ids`
- `tests/spell_api.rs::original_gamepad_flyout_checks_supplied_toggled_spell`
- `tests/spell_api.rs::original_spell_object_reads_item_location_description`

## Known gaps (current cycle)

- [ ] UNKNOWN: native mapping of spell activations, aliases, target identity changes and appearance catalog.

## Out of scope

- Server spell execution or equipment scaling.
