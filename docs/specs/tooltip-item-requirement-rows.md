# Race, ability, skill and reputation rows of an item tooltip

VERIFIED on Retail, PTR, Forever and Mists by the clean room answers 587, 591 and 592, if a rule does not say INFERRED. On Wrath, Era and Anniversary all rules are INFERRED: they do as Mists.

## Data

- `tools/gen_use_requirements.py CACHE_DIR [CLIENT...]` writes `data/use_requirements/<client>-*.tsv` from `ItemSparse`, `ItemSet`, `SpellItemEnchantment`, `ChrRaces`, `SkillLine`, `SpellName` and `Faction`. `provenance.json` has the build and the hash of each table. Anniversary uses the files of Era.

## What it must do

- [ ] The rows stand between the durability and the description in this order: races, classes, level, ability, skill, reputation. INFERRED: the ability stands before the skill on Retail, PTR and Forever also.
- [ ] A row is red when the player does not meet it, else white.
- [ ] Races: a mask of all races of one side, and of no race of the other side, is `ITEM_REQ_ALLIANCE` or `ITEM_REQ_HORDE`. INFERRED: `Flags_1` 0x1 (Horde) and 0x2 (Alliance) do the same for an item that allows all races.
- [ ] Another mask is `ITEM_RACES_ALLOWED` with the names; each name stands there once. A mask of all races or of none has no row.
- [ ] Ability: `ITEM_REQ_SKILL` with the name of the spell; the player must know it. INFERRED: a riding spell counts as known when the riding skill of the player is as high as the spell gives.
- [ ] Skill: `ITEM_MIN_SKILL` with the name and the rank. INFERRED: rank 0 and 1 have only the name (`ITEM_REQ_SKILL`).
- [ ] The rank of the player: the skill list of the character, else the learned professions. INFERRED: a riding skill is the riding skill of the player, also for the skill of one race.
- [ ] Reputation: `ITEM_REQ_REPUTATION` with the name of the faction and of the standing. INFERRED: the standing with a faction that is not in the list of the player is neutral.
- [ ] A set with a skill has the same row between its name and its pieces.

## Known gaps

- The early row that names only the skill of an item: its condition is UNKNOWN.
- Rows for specialization, PvP rank, holiday, area, duration, a readable item and a locked item.
- Mists and Retail have no skill list in the simulator, so weapon skills and secondary skills without a profession are not known there.

## Implementation inventory

- `src/lua_api/globals/missing_surface/tooltip_info/use_requirement_lines.rs`: the rows and the state of the player.
- `src/use_requirements.rs`: the reader.

## Tests

- `tests/tooltip_item_spell/use_requirement_lines.rs`, the tests of the reader, `tools/test_gen_use_requirements.py`.
