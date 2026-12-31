# Mists talents

Client: Mists. Consumers: `Blizzard_TalentUI/Mists`, `Blizzard_FrameXML/Mists/TalentFrameBase.lua`.

## What it must do

- [ ] Six rows of three talents open at levels 15, 30, 45, 60, 75 and 90, for a Death Knight at 56, 57, 58, 60, 75 and 90. Each class has its talents (table `Talent`, 5.5.4). Each row holds one learned talent.
- [ ] `GetNumUnspentTalents` counts the open rows without a learned talent.
- [ ] `LearnTalents` learns all given talents, or none when a row is closed or has a talent already, or when a talent is of another class. The stock window unlearns the other talent of the row first.
- [ ] A change is visible at once. `PLAYER_TALENT_UPDATE` follows after the call returns, so that the stock window has cleared its selection. INFERRED: the server does this step.
- [ ] The spell of a learned talent is known, is in the class tab of the book (INFERRED) and goes on the bar as a trained spell does. If it replaces a spell (`OverridesSpellID`, 16 talents), it takes its place and its action slots. After the talent is unlearned, the replaced spell comes back. The spells change before `PLAYER_TALENT_UPDATE`. Test: `a_talent_spell_replaces_its_spell_in_the_book_and_on_the_bar`.
- [ ] `RemoveTalent` takes one reagent, which `GetTalentClearInfo` names with its carried count. INFERRED from the item texts: Vanishing Powder up to level 80, Dust of Disappearance from 81 to 85, Tome of the Clear Mind from 86. Without it the popup disables its button and nothing changes. The default bags have 20 Vanishing Powder, the reagent of the default level 70; at another level the user needs the other item. Tests: `the_default_bags_have_the_reagent_of_the_default_level`, `the_window_learns_switches_and_unlearns_a_talent`, `a_talent_stays_without_the_reagent`, `the_clear_reagent_follows_the_level`.
- [ ] A change of the class removes the talents, their spells and the glyphs. Test: `each_class_has_its_talents_and_its_levels`.
- [ ] The `CONFIRM_TALENT_WIPE` dialog of a trainer in range takes the price and unlearns all talents ([trainer talent wipe](forever-trainer-talent-wipe.md)).
- [ ] `C_SpecializationInfo.GetTalentInfo` finds a talent by tier and column or by talent index. INFERRED: the index counts row by row, as in `Deprecated_Specialization_Mists.lua`.
- [ ] VERIFIED (capture `wow_classic`): `LearnTalent` exists and only gives an error.

Pet specializations (the pet tab of a hunter):

- [ ] The tab lists Ferocity, Tenacity and Cunning with their role and their abilities (tables `ChrSpecialization`, `SpecializationSpells` of 5.5.4). The spec functions answer for the pet when the pet argument is true.
- [ ] A summoned pet learns the selected one after the popup; `PET_SPECIALIZATION_CHANGED` follows. INFERRED: at once and without a price. A new pet has no specialization.
- [ ] Without a pet (`IsPetActive`) the buttons are disabled.
- [ ] `PickupPetSpell(spellID)` puts the ability on the cursor, as a drag from the pet book does. INFERRED.

Glyphs (the last tab):

- [ ] Sockets 1, 3 and 5 are minor, 2, 4 and 6 are major. The pairs open at levels 25, 50 and 75. Test: `glyph_sockets_open_in_pairs`.
- [ ] The list has the 444 glyphs of the classes (tables `GlyphProperties`, `SkillLineAbility`), those of the class of the player. INFERRED: a header and the major glyphs by name, then a header and the minor glyphs. A header click closes its group; the search field keeps the names with the text. Test: `the_glyph_list_has_two_groups_and_filters`.
- [ ] A click on a glyph of the list makes its spell wait on the cursor, and `USE_GLYPH(spellID)` follows (INFERRED). The sockets of its type glow. Escape and `SpellStopTargeting` end it. Test: `a_waiting_glyph_ends_with_stop_targeting`.
- [ ] A click on an empty socket places the glyph: `UNIT_SPELLCAST_SUCCEEDED`, then `GLYPH_ADDED(socket)`. INFERRED: the cast has no time. A closed socket, a socket of the other type and a glyph that a socket has already change nothing.
- [ ] A click on a filled socket opens the stock popup; the new glyph takes the place of the old one, and `GLYPH_UPDATED(socket)` follows (VERIFIED, clean room answer 412). A right click with the shift key removes the glyph after the popup, and `GLYPH_REMOVED(socket)` follows. Each takes the reagent of the talents (INFERRED). Test: `a_glyph_is_replaced_and_removed_through_its_popups`.
- [ ] While a socket has a glyph, a spell text that names its spell (`$?s54924[..][..]`, 151 class spells and talents) shows the part for the glyph. INFERRED: the client counts the spell of the glyph as known. Test: `the_text_of_a_spell_follows_its_glyph`.
- [ ] The tooltip of a glyph has its name, type and text; a filled socket also has the hint to remove it. An empty or closed socket shows its state, its type and a help text or its level. INFERRED: the rows, their order and their colors. Tests: `tests/mists_glyph_mastery_tooltips.rs`.

## Implementation inventory

- `src/c_api/mists_talents.rs`: talents, learned talents, functions
- `src/c_api/mists_glyphs.rs`: glyphs, sockets, list, functions
- `src/c_api/talent_clear.rs`: the reagent
- `src/lua_api/state/class_kit.rs`: the spells of the talents
- `src/lua_api/frame/methods/widgets/tooltip/mists_glyphs.rs`: the glyph tooltips
- `tools/gen_mists_talents.py`: `data/talents/mists.tsv`, `data/glyphs/mists.tsv`
- `src/lua_api/globals/real/talent_wipe.rs`: the reset
- `src/lua_api/globals/real/mists_pet_specialization.rs`: the pet specializations

## Tests asserting this spec

- `tests/mists_talents.rs`
- `tests/mists_talents_glyphs_panel.rs`
- `tests/mists_windows.rs`
- `tests/mists_glyph_mastery_tooltips.rs`

## Known gaps

- The player knows all glyphs of his class. A glyph item teaches nothing.
- Glyphs change no numbers of spells: 177 glyph spells have a modifier (auras 107 and 108: cooldown, cost, cast time, range, duration, amounts), which the tooltip does not show. 19 glyphs replace a spell with another one (aura 332); the simulator keeps the first one.
- Talents change no stats, and a passive talent has no effect.
- Inspected players have no learned talents and no glyphs. There is one talent group.
- The abilities of a pet specialization are not added to the pet book.
