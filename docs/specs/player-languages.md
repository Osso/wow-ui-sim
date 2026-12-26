# Player chat languages

Every client exposes the player's chat languages through the four legacy language globals. The implementation lives in [`player_languages.rs`](../../src/lua_api/globals/real/player_languages.rs); descriptive notes belong in the [player languages system page](../wiki/systems/player-languages.md).

## What it must do

- [x] **INFERRED (R88eg, native evidence pending):** The real Blizzard ChatFrame language menu lists Common for a supplied Human and Orcish plus Zandali (Forever: Troll) for a supplied Troll; its selected default language matches each player's faction language.
- [x] **INFERRED (R88eg, native evidence pending):** The ChatFrame consumer stores the alternative default language for a supplied Human as nil and a supplied Troll as Zandali (Forever: Troll).
- [ ] **INFERRED (R88eg, native evidence pending):** Supply the correct faction and racial language names, IDs, ordering, and alternative default for every supported race.
- [x] Register the modeled globals on every client; no client has a Lua default.
- [x] Every client: names, IDs and races follow the client tables below.

### Classic language data

Source: DB2 tables of wago.tools, builds 1.15.9.70003, 2.5.6.71321, 3.4.3.53788 and 5.5.4.70268. VERIFIED in the rows: `ChrRaces.BaseLanguage`, `Languages`, and the language spells (`SpellEffect` with effect 39). INFERRED: `BaseLanguage` is the default language; the other language of a race is the one whose `SkillRaceClassInfo` row has `Availability` 1 and the race; the default has index 1.

| Race | Default | Other |
|---|---|---|
| Human | 7 Common | none |
| Orc | 1 Orcish | none |
| Dwarf | 7 Common | 6 Dwarvish |
| Night Elf | 7 Common | 2 Darnassian |
| Undead | 1 Orcish | 33 Gutterspeak; Mists: Forsaken |
| Tauren | 1 Orcish | 3 Taurahe |
| Gnome | 7 Common | 13 Gnomish |
| Troll | 1 Orcish | 14 Troll; Mists: Zandali |
| Blood Elf (not Era) | 1 Orcish | 10 Thalassian |
| Draenei (not Era) | 7 Common | 35 Draenei |
| Goblin (Mists) | 1 Orcish | 40 Goblin |
| Worgen (Mists) | 7 Common | none |
| Pandaren (Mists, neutral) | 42 Pandaren | none |

### Retail, PTR and Forever language data

Source: the same tables, builds 12.1.5.70448 (Retail), 12.1.7.70493 (PTR) and 1.60.1.70707 (Forever). VERIFIED in the rows: `ChrRaces.BaseLanguage`, `Languages`, `SkillRaceClassInfo`, `SkillLineAbility` and the language spells. INFERRED: the same join, default and order as above. Retail and PTR give the same values for the races below.

| Race | Retail and PTR | Forever |
|---|---|---|
| Human, Orc, Dwarf, Night Elf, Tauren, Gnome | as Classic | as Classic |
| Undead | 1 Orcish, 33 Forsaken | 1 Orcish, 33 Gutterspeak |
| Troll | 1 Orcish, 14 Zandali | 1 Orcish, 14 Troll |
| Blood Elf | 1 Orcish, 10 Thalassian | 1 Orcish |
| Draenei | 7 Common, 35 Draenei | 7 Common |
| Worgen | 7 Common | 7 Common |
| Goblin | 1 Orcish, 40 Goblin | 1 Orcish |
| Pandaren (neutral) | 42 Pandaren | 42 Pandaren |
| Dracthyr | 7 Common, 11 Draconic | 7 Common |
| Earthen | 7 Common, 9 Titan | 7 Common |

- `Languages` row 39 is Gilnean. The rows of its skill line have `Availability` 0, so Worgen does not get it. Row 304 is Earthen, also with `Availability` 0; the available row of the Earthen race is 9 Titan.
- `ChrRaces` has Dracthyr as 52 (Alliance, 7) and 70 (Horde, 1), and Earthen as 85 (Alliance, 7) and 84 (Horde, 1). INFERRED simulator choice: the simulator has one neutral race for each, which uses the Alliance row.
- Forever Goblin: `BaseLanguage` is 7, but the available language spell is Orcish. The simulator uses Orcish; the native value is UNKNOWN. Forever has a neutral Pandaren row with `BaseLanguage` 42 and no language spell.

## How it works

- [Player languages system](../wiki/systems/player-languages.md)
- [Lua API architecture](../lua-api.md)

## Implementation inventory

- [`src/lua_api/globals/real/player_languages.rs`](../../src/lua_api/globals/real/player_languages.rs) — derives language queries from player race and faction state.
- [`src/lua_api/globals/real/mod.rs`](../../src/lua_api/globals/real/mod.rs) — declares the modeled global module.
- [`src/lua_api/globals/register.rs`](../../src/lua_api/globals/register.rs) — registers the globals for supported profiles.

## Tests asserting this spec

- [`tests/player_languages.rs`](../../tests/player_languages.rs) — loads real Blizzard UI and checks the chat-language menu and its defaults for two supplied races.

- [`tests/native_fallback_providers.rs`](../../tests/native_fallback_providers.rs) — checks Human and Dwarf on every client, and seven more races on Retail, PTR and Forever.

## Known gaps (current cycle)

- [ ] Mists Pandaren with a faction (`ChrRaces` 25 and 26: 7 Common with 43, 1 Orcish with 44): the simulator has only the neutral race.
- [ ] Horde Dracthyr (70) and Horde Earthen (84) have 1 Orcish in place of 7 Common; the simulator has only the neutral race.
- [ ] Skyborne of Forever (`ChrRaces` 95: 7 with 2 Darnassian; 96: 1 with 2 Darnassian): the simulator does not have these races.
- [ ] Demon Hunters also know 8 Demonic (class mask 2048 in `SkillRaceClassInfo`): the model has languages by race only.
- [ ] **INFERRED (R88eg, native evidence pending):** Verify the complete race-to-language table and alternative-default behavior against native evidence.

## Out of scope

- Modeling chat message delivery or language-learning mutations.
