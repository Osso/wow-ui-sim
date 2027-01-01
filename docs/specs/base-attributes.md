# Base attributes of the player

The attributes of a character without items follow its race, class and level.

## What it must do

- [ ] On Era, Anniversary, Forever and Wrath, `UnitStat("player", 1..5)` without items gives the values of the race, class and level. The spell texts and the regeneration from Spirit read the same values.
- [ ] A change of the race, class or level changes the attributes at once. The other stats, such as a supplied parry chance, stay.
- [ ] A race is a fixed difference from a human at each level. Wrath has its own differences for some races.
- [ ] A death knight starts at level 55. Below this level he has the values of level 55, and a level above the last known one has the values of that one.
- [ ] An unknown race has the values of a human. This includes the new Forever races.
- [ ] Retail, PTR and Mists keep the fixed scenario values 120, 100, 350 and 100, and Spirit 0.

## Sources

The client files that were checked have no table of these values: they come from the server.

- Level 1 and the differences between races: the `Race` pages of the vanilla archive and of the WoWWiki archive (Wrath values).
- Level 60: published tables of all Classic combinations. A player post of 2005 has the same values for the night elf druid.
- Level 80: values that a player read in the Wrath Classic beta with naked characters (gists of NoobTaco, 2022-08-29).
- INFERRED: the levels between these points follow a quadratic curve. For the druid it gives the values of a public level table at level 59, and at level 62 with a difference of 1 in one value.
- INFERRED: the contribution of items is the simplified model of `CharacterStats`, not the stats of the items.

## Known gaps

- The racial bonuses of 5% (Human Spirit, Gnome Intellect) are not in the values.
- The dwarf hunter of level 80 has Strength 79 here and 70 in the player list.

## Files

- `crates/sim-base/src/base_attributes.rs`
- `crates/sim-base/src/lua_api/state_types/character_world.rs`: `CharacterStats::set_attributes`

## Tests

- `crates/sim-base/src/base_attributes_tests.rs`
- `tests/character_stats.rs`: `the_base_stats_follow_the_race_the_class_and_the_level`
