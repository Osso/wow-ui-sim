# Player chat languages

Every client exposes the player's chat languages through the legacy language globals. The implementation lives in [`player_languages.rs`](../../crates/sim-system/src/lua_api/globals/real/player_languages.rs).

## What it must do

- [x] `GetDefaultLanguage` ignores its argument and never raises an error. It returns name and ID of the base language in the race record of the player.
- [x] `GetNumLanguages` and `GetLanguageByIndex` use one list: the languages that the player knows, in ascending ID order. The list does not use the default language.
- [x] `GetLanguageByIndex` cuts a fraction. An index outside the list returns no values. A missing or non-number index raises `Usage: GetLanguageByIndex(index)`.
- [x] `GetAlternativeDefaultLanguage` returns the same language as `GetDefaultLanguage`. Wrath does not have it: the 3.3.5 registration list has only the three other functions ([`coverage.tsv`](../wowdecomp-audit/coverage.tsv), `ChatFrame_Scripts.cpp`).
- [x] The ChatFrame language menu lists Common for a Human, and Orcish plus Zandali (Forever: Troll) for a Troll.
- [x] `C_ChatInfo.CanPlayerSpeakLanguage` reads the same list (INFERRED).
- [x] Register the modeled globals on every client; no client has a Lua default.
- [x] Every client: names, IDs and races follow the client tables below.

Source of the behavior: clean-room answer 280.

| Statement | Retail | Mists | Forever | Era, Anniversary, Wrath, PTR |
|---|---|---|---|---|
| Default from the race record, argument not read | VERIFIED | VERIFIED | VERIFIED | INFERRED |
| List of known languages, ascending ID | VERIFIED (ID order INFERRED) | the same | the same | INFERRED |
| No values outside the list; usage error | VERIFIED | VERIFIED | INFERRED | INFERRED |
| Alternative equals default without the aura | VERIFIED | VERIFIED | INFERRED | INFERRED (not Wrath) |

A language is known when the player has its spell and a skill line that is valid for the race. The simulator uses the rows with `Availability` 1 and automatic learning (`AcquireMethod` 2) for the race: INFERRED, the server sends the real spells.

### Classic language data

Source: DB2 tables of wago.tools, builds 1.15.9.70003, 2.5.6.71321, 3.4.3.53788 and 5.5.4.70268. VERIFIED in the rows: `ChrRaces.BaseLanguage`, `Languages`, and the language spells (`SpellEffect` with effect 39). `BaseLanguage` is the default language. INFERRED: the player also knows the languages in the column Other.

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

Source: the same tables, builds 12.1.5.70448 (Retail), 12.1.7.70493 (PTR) and 1.60.1.70707 (Forever). VERIFIED in the rows: `ChrRaces.BaseLanguage`, `Languages`, `SkillRaceClassInfo`, `SkillLineAbility` and the language spells. INFERRED: the same join as above. Retail and PTR give the same values for the races below.

| Race | Retail and PTR | Forever |
|---|---|---|
| Human, Orc, Dwarf, Night Elf, Tauren, Gnome | as Classic | as Classic |
| Undead | 1 Orcish, 33 Forsaken | 1 Orcish, 33 Gutterspeak |
| Troll | 1 Orcish, 14 Zandali | 1 Orcish, 14 Troll |
| Blood Elf | 1 Orcish, 10 Thalassian | 1 Orcish |
| Draenei | 7 Common, 35 Draenei | 7 Common |
| Worgen | 7 Common | 7 Common |
| Goblin | 1 Orcish, 40 Goblin | default 7 Common; knows only 1 Orcish |
| Pandaren (neutral) | 42 Pandaren | default 42 Pandaren; knows none |
| Dracthyr | 7 Common, 11 Draconic | 7 Common |
| Earthen | 7 Common, 9 Titan | 7 Common |

- `Languages` row 39 is Gilnean. The rows of its skill line have `Availability` 0, so Worgen does not get it. Row 304 is Earthen, also with `Availability` 0, so an Earthen does not get it.
- Earthen knows 9 Titan: VERIFIED in the skill data of Retail and PTR as a starting skill. The row of skill line 140 for the Earthen races has `Availability` 1, and its ability has `AcquireMethod` 2. INFERRED: the server sends it.
- `ChrRaces` has Dracthyr as 52 (Alliance, 7) and 70 (Horde, 1), and Earthen as 85 (Alliance, 7) and 84 (Horde, 1). INFERRED simulator choice: the simulator has one neutral race for each, which uses the Alliance row.
- Forever Goblin: `BaseLanguage` is 7, but the skill data permits only Orcish. The default is thus not in the list of the player. The function is VERIFIED, the result INFERRED.
- Forever neutral Pandaren: `BaseLanguage` is 42, and no language spell gives 42. The empty list is INFERRED.

## How it works

- [Lua API architecture](../lua-api.md)

## Implementation inventory

- [`crates/sim-system/src/lua_api/globals/real/player_languages.rs`](../../crates/sim-system/src/lua_api/globals/real/player_languages.rs) — derives the language queries from the race of the player.
- [`src/lua_api/globals/real/mod.rs`](../../src/lua_api/globals/real/mod.rs) — declares the modeled global module.
- [`src/lua_api/globals/register.rs`](../../src/lua_api/globals/register.rs) — registers the globals for supported profiles.

## Tests asserting this spec

- [`tests/player_languages.rs`](../../tests/player_languages.rs) — loads real Blizzard UI and checks the chat-language menu and its defaults for two supplied races.
- [`tests/native_fallback_providers.rs`](../../tests/native_fallback_providers.rs) — checks default and list of each race of a client (not Blood Elf and Draenei on Anniversary and Wrath), arguments, and the alternative default.

## Known gaps (current cycle)

- [ ] The simulator has no faction selection. After it, a Pandaren has the default 7 Common or 1 Orcish, and knows that language, then 42 Pandaren (INFERRED). Mists data also permits 43 (Alliance) and 44 (Horde); whether the server gives them is UNKNOWN.
- [ ] `LANGUAGE_LIST_CHANGED` has no sender. The client sends it when the player learns a language spell in play, not at login (Retail, Mists VERIFIED). The simulator has no such action. The faction selection must send it once for the learned Common or Orcish.
- [ ] `GetAlternativeDefaultLanguage` swaps Common and Orcish when the player has a special unit flag and an aura of type 489 for the base language (Retail, Mists VERIFIED). The simulator models neither.
- [ ] An aura of type 244 adds a language to the list on Mists (VERIFIED). The simulator does not model it.
- [ ] Horde Dracthyr (70) and Horde Earthen (84) have 1 Orcish in place of 7 Common; the simulator has only the neutral race.
- [ ] Skyborne of Forever (`ChrRaces` 95: 7 with 2 Darnassian; 96: 1 with 2 Darnassian): the simulator does not have these races.
- [ ] Demon Hunters also know 8 Demonic (class mask 2048 in `SkillRaceClassInfo`): the model has languages by race only.

## Out of scope

- Modeling chat message delivery or language-learning mutations.
