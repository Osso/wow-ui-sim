# Classic talents

The talent frame of Era, Anniversary and Wrath shows the talent trees of the player class and learns talents from them.

## What it must do

- [ ] Show the three trees of the player class with the names, icons, backgrounds, tiers, columns, ranks and prerequisite arrows of the client's Talent tables.
- [ ] Give one point for each level from level 10, up to the level cap of the client (`DEFAULT_MAX_PLAYER_LEVEL`: Era and Anniversary 60, Wrath 80). The character level stays as it is.
- [ ] Learn one rank when the player has a free point, the tab has five points for each tier below the talent, the prerequisite ranks are met and the talent is not at its maximum. Otherwise change nothing and send no event.
- [ ] Send `CHARACTER_POINTS_CHANGED` with the negative point change, then `PLAYER_TALENT_UPDATE`, after a talent is learned. On Wrath a second value, the skill point change, is 0 (**INFERRED** from the stock `ChatFrame.lua:2604-2606`); the documentation of Era and Anniversary has one value.
- [ ] Keep preview points apart from learned ranks, apply the same rules to them, send `PREVIEW_TALENT_POINTS_CHANGED`, and spend them only with `LearnPreviewTalents`. Removing a preview point must not leave another talent without its tier points or prerequisite.
- [ ] Show the talent name, `Rank n/m`, the rank description and the next rank description in the talent tooltip.
- [ ] The `CONFIRM_TALENT_WIPE` dialog of a trainer in range takes the price, forgets all ranks and preview points of the active group, and sends `PLAYER_MONEY`, `CHARACTER_POINTS_CHANGED` with the positive number of free points and `PLAYER_TALENT_UPDATE`. (**INFERRED**; the server does this step.) Mists does not have the reset: [trainer talent wipe](forever-trainer-talent-wipe.md).
- [ ] Make a talent link with the talent ID and the zero-based learned rank.
- [ ] On Era and Anniversary, report no specializations: the frame takes its tabs from the talent trees.

## Evidence

- VERIFIED: the frame calls and argument orders (`Blizzard_TalentUI` and `Blizzard_FrameXML/{Vanilla,Classic}/TalentFrameBase*.lua` of each client; `Blizzard_DeprecatedSpecialization`).
- VERIFIED: tree data from the Talent, TalentTab and Spell tables of Era 1.15.9.70003 (also Anniversary) and Wrath 3.4.3.53788 (`tools/gen_classic_talents.py`).
- INFERRED: the four tree columns of Era and Anniversary (`Talent.ColumnIndex` is 0 to 3; `Constants.TalentConsts.NumTalentColumns` has no published value).
- INFERRED: the tier and prerequisite rules and the event order (player knowledge of the game).
- Anniversary is the 1.15.9 client (user decision, 2026-12-23) and reads the Era tree file. The live Anniversary realms, now Burning Crusade, are not modeled.
- UNKNOWN: the native tab IDs, descriptions, roles and primary stats that `C_SpecializationInfo.GetSpecializationInfo` returns for a talent tree. The simulator keeps the values of the specialization with the same index.

## Implementation inventory

- `data/talents/<client>.tsv`, `tools/gen_classic_talents.py`, `tools/classic_db2.py`
- `src/c_api/classic_talents/`: catalog, learned and preview ranks, tooltip, `C_SpecializationInfo` view
- `src/lua_api/globals/real/legacy_talents.rs`, `legacy_talent_actions.rs`: legacy globals

## Tests asserting this spec

- `tests/classic_talent_panel.rs`
- `src/c_api/vanilla_tables_tests.rs`
- `tests/common/wrath_spell_panels_f10.rs` (supplied Wrath data)

## Out of scope

- Inspected talents, pet talents, glyphs, second talent group on Era and Anniversary, talent reset at a trainer.
- Spell and stat effects of learned talents.
