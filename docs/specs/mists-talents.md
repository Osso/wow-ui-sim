# Mists talents

Client: Mists. Consumers: `Blizzard_TalentUI/Mists`, `Blizzard_FrameXML/Mists/TalentFrameBase.lua`.

## What it must do

- [ ] Six rows of three talents open at levels 15, 30, 45, 60, 75 and 90. Each row holds one learned talent.
- [ ] `GetNumUnspentTalents` counts the open rows without a learned talent.
- [ ] `LearnTalents` learns all given talents, or none when a row is closed or has a talent already. The stock window unlearns the other talent of the row first.
- [ ] A change is visible at once. `PLAYER_TALENT_UPDATE` follows after the call returns, so that the stock window has cleared its selection. INFERRED: the server does this step.
- [ ] The `CONFIRM_TALENT_WIPE` dialog of a trainer in range takes the price and unlearns all talents ([trainer talent wipe](forever-trainer-talent-wipe.md)).
- [ ] `C_SpecializationInfo.GetTalentInfo` finds a talent by tier and column or by talent index. INFERRED: the index counts row by row, as in `Deprecated_Specialization_Mists.lua`.
- [ ] VERIFIED (capture `wow_classic`): `LearnTalent` exists and only gives an error.

Pet specializations (the pet tab of a hunter):

- [ ] The tab lists Ferocity, Tenacity and Cunning with their role and their abilities (tables `ChrSpecialization`, `SpecializationSpells` of 5.5.4). The spec functions answer for the pet when the pet argument is true.
- [ ] A summoned pet learns the selected one after the popup; `PET_SPECIALIZATION_CHANGED` follows. INFERRED: at once and without a price. A new pet has no specialization.
- [ ] Without a pet (`IsPetActive`) the buttons are disabled.
- [ ] `PickupPetSpell(spellID)` puts the ability on the cursor, as a drag from the pet book does. INFERRED.

Glyphs (the last tab):

- [ ] A click on a filled socket with a selected glyph, and a right click with the shift key, open the stock popups. They place or remove the glyph; `GLYPH_ADDED(socket)` or `GLYPH_REMOVED(socket)` follows. INFERRED: both are free (`GetGlyphClearInfo` has the cost 0).

## Implementation inventory

- `src/c_api/mists_talents.rs`: talents, learned talents, functions
- `src/lua_api/globals/real/talent_wipe.rs`: the reset
- `src/mists/compat_bootstrap.lua`: the glyphs
- `src/lua_api/globals/real/mists_pet_specialization.rs`: the pet specializations

## Tests asserting this spec

- `tests/mists_talents.rs`
- `tests/mists_talents_glyphs_panel.rs`
- `tests/mists_windows.rs`

## Known gaps

- There is one glyph.
- Each class shows the Paladin talents. Death Knight rows open at the same levels.
- To unlearn costs nothing: the reagent of the client is not modeled (`GetTalentClearInfo`).
- Inspected players have no learned talents. There is one talent group.
- Learned talents change no spells and no stats.
- The abilities of a pet specialization are not added to the pet book.
