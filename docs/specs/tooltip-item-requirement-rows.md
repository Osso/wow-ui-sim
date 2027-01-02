# Race, ability, skill and reputation rows of an item tooltip

VERIFIED on Retail, PTR, Forever and Mists by the clean room answers 587, 591, 592 and 627, if a rule does not say INFERRED. On Wrath, Era and Anniversary all rules are INFERRED: they do as Mists.

## Data

- `tools/gen_use_requirements.py CACHE_DIR [CLIENT...]` writes `data/blizzard/use_requirements/<client>-*.tsv` from `ItemSparse`, `ItemSet`, `SpellItemEnchantment`, `ChrRaces`, `SkillLine`, `SpellName` and `Faction`. `provenance.json` has the build and the hash of each table. Anniversary uses the files of Era.

## What it must do

- [ ] The rows stand between the durability and the description in this order: races, classes, level, skill, ability, reputation.
- [ ] A row is red when the player does not meet it, else white.
- [ ] Races: a mask that is equal to the mask of one side is `ITEM_REQ_ALLIANCE` or `ITEM_REQ_HORDE`. INFERRED: the mask of a side is the mask of its playable races; the numbers of the client are UNKNOWN. A race with bit 0x1 in `ChrRaces.Flags`, as the Goblin of Era and Wrath, is not playable and has no name in a row.
- [ ] Wrath: the client has no string for a side, so each mask is `ITEM_RACES_ALLOWED` with the names (INFERRED).
- [ ] Retail, PTR and Forever: for an item of all races, `Flags_1` 0x1 (Horde) or 0x2 (Alliance) gives the same row, only to a player of the other side. The flags do not count with another mask, and not on Mists.
- [ ] Another mask is `ITEM_RACES_ALLOWED` with the names. INFERRED: each name stands there once; the client does not compare the names, and which records of one name pass is UNKNOWN. A mask of all races or of none has no row.
- [ ] Ability: `ITEM_REQ_SKILL` with the name of the spell; the player must know it. INFERRED: a riding spell counts as known when the riding skill of the player is as high as the spell gives.
- [ ] Skill: `ITEM_MIN_SKILL` with the name and the rank. Rank 0 has only the name (`ITEM_REQ_SKILL`). A player without the skill does not meet it, also for rank 0.
- [ ] The rank of the player: the skill list of the character, else the learned professions. INFERRED: a riding skill is the riding skill of the player, also for the skill of one race.
- [ ] Reputation: `ITEM_REQ_REPUTATION` with the name of the faction and of the standing. INFERRED: the standing with a faction that is not in the list of the player is neutral.
- [ ] A set with a skill has the same row, with the same type and colors, between its name and its pieces.

## Known gaps

- The early row that names only the skill of an item: its condition is UNKNOWN.
- Rows for specialization, PvP rank, holiday, area, duration, a readable item and a locked item.
- Mists and Retail have no skill list in the simulator, so weapon skills and secondary skills without a profession are not known there.

## Implementation inventory

- `crates/sim-items/src/lua_api/globals/missing_surface/tooltip_info/use_requirement_lines.rs`: the rows and the state of the player.
- `src/use_requirements.rs`: the reader.

## Tests

- `tests/tooltip_item_spell/use_requirement_lines.rs`, the tests of the reader, `tools/test_gen_use_requirements.py`.
