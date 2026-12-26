# Player chat languages

Every client exposes the player's chat languages through the four legacy language globals. The implementation lives in [`player_languages.rs`](../../src/lua_api/globals/real/player_languages.rs); descriptive notes belong in the [player languages system page](../wiki/systems/player-languages.md).

## What it must do

- [x] **INFERRED (R88eg, native evidence pending):** The real Blizzard ChatFrame language menu lists Common for a supplied Human and Orcish plus Troll for a supplied Troll; its selected default language matches each player's faction language.
- [x] **INFERRED (R88eg, native evidence pending):** The ChatFrame consumer stores the alternative default language for a supplied Human as nil and a supplied Troll as Troll.
- [ ] **INFERRED (R88eg, native evidence pending):** Supply the correct faction and racial language names, IDs, ordering, and alternative default for every supported race.
- [x] Register the modeled globals on every client; no client has a Lua default.
- [x] Era, Anniversary, Wrath and Mists: names, IDs and races follow the client tables below.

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

## How it works

- [Player languages system](../wiki/systems/player-languages.md)
- [Lua API architecture](../lua-api.md)

## Implementation inventory

- [`src/lua_api/globals/real/player_languages.rs`](../../src/lua_api/globals/real/player_languages.rs) — derives language queries from player race and faction state.
- [`src/lua_api/globals/real/mod.rs`](../../src/lua_api/globals/real/mod.rs) — declares the modeled global module.
- [`src/lua_api/globals/register.rs`](../../src/lua_api/globals/register.rs) — registers the globals for supported profiles.

## Tests asserting this spec

- [`tests/player_languages.rs`](../../tests/player_languages.rs) — loads real Blizzard UI and checks the chat-language menu and its defaults for two supplied races.

- [`tests/native_fallback_providers.rs`](../../tests/native_fallback_providers.rs) — checks Human and Dwarf on every client.

## Known gaps (current cycle)

- [ ] Mists Pandaren with a faction (`ChrRaces` 25 and 26: 7 Common with 43, 1 Orcish with 44): the simulator has only the neutral race.
- [ ] Retail 12.1.5.70688 rows differ from the model: 33 is Forsaken, 14 is Zandali, Worgen has no language of its own, Dracthyr and Earthen have base language 7 or 1. Not changed.
- [ ] **INFERRED (R88eg, native evidence pending):** Verify the complete race-to-language table and alternative-default behavior against native evidence.

## Out of scope

- Modeling chat message delivery or language-learning mutations.
