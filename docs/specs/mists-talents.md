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

## Implementation inventory

- `src/c_api/mists_talents.rs`: talents, learned talents, functions
- `src/lua_api/globals/real/talent_wipe.rs`: the reset

## Tests asserting this spec

- `tests/mists_talents.rs`
- `tests/mists_talents_glyphs_panel.rs`

## Known gaps

- Each class shows the Paladin talents. Death Knight rows open at the same levels.
- To unlearn costs nothing: the reagent of the client is not modeled (`GetTalentClearInfo`).
- Inspected players have no learned talents. There is one talent group.
- Learned talents change no spells and no stats.
