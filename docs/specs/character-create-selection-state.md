# Character creation selection state

VERIFIED: Retail Glue `Blizzard_CharacterCreate/Blizzard_CharacterCreate.toc:2,5` selects `Blizzard_CharacterCreate.lua:1634–1683`. Forever Glue `Blizzard_CharacterCreate/Blizzard_CharacterCreate.toc:2,6–7` selects `Camelot/Blizzard_CharacterCreate.lua:1770–1783`. Their original `UpdateState` reads the selected race ID and derives the faction from its catalog row. These methods have no matching declaration in either pinned generated API documentation set.

VERIFIED: Retail `Blizzard_CharacterCreate.lua:1663–1668` reads the selected class row. Forever `Camelot/Blizzard_CharacterCreate.lua:1799–1813,1822–1829` combines the selected class ID with the matching catalog entry, and can request another class. No matching selection-method declarations were found in either pinned generated API documentation set.

VERIFIED (original executables 70688 and 70707): `GetSelectedRace` selects a signed byte from one of two stored values using a mode byte. `GetAvailableRaces` and `GetAvailableClasses` publish a fresh list and fresh row tables on each call. The simulator accepts the resolved race selection; it does not infer the native mode or its transitions.

## What it must do

- [ ] INFERRED: Retail and Forever read the supplied current race ID from simulator state. The original UI displays the matching race and faction.
- [ ] INFERRED: A valid `SetSelectedRace` updates that same state, clearing altered form only when the race changes. `CharacterCreateRaceButtonMixin:OnClick` calls the original refresh path through this setter.
- INFERRED: Preserve the existing offline Human selection and first catalog row behavior for unknown requested IDs. Native default and invalid-ID policy are UNKNOWN.

- [x] VERIFIED (70688 and 70707): The selected class lookup publishes no table for an absent `ChrClasses` row. Its native Lua result count is UNKNOWN. The simulator returns no results on that miss.
- INFERRED: `SetSelectedClass` updates the same state and preserves altered form while the selected race has a model. The existing offline first class and unknown-ID behavior are preserved; native defaults are UNKNOWN.

- [x] VERIFIED (70688 and 70707): Each race query publishes fresh ability rows in ascending signed `ChrRaceRacialAbility.Order`. When the next primary and extra rows have equal keys, publish the extra row first. Keep every row, including rows with blank descriptions; do not pad the list. The order of equal keys within either input list is UNKNOWN.
- [x] VERIFIED (enUS CSV exports): Retail 70688 has 145 ability records across 33 race IDs and Forever 70707 has 40 across 10 race IDs. The producer uses `DescriptionShort_lang`, not `Description_lang`. A zero icon publishes nil; other icons publish signed values. INFERRED: An explicitly supplied race input replaces its base rows without changing other races.
- [x] VERIFIED (native text sources): The primary name comes from `ChrRaces.Name_lang`, or the nonempty `Name_female_lang` for a female selection. `ClientFileString` and `LoreDescription_lang` supply separate fields. Retail race 5 gives `Undead` and `Scourge`, not the lore name `Forsaken`.
- VERIFIED (original consumers): Retail `Blizzard_CharacterCreate.lua:1186–1194,1998–2024` consumes the hovered race's ordered rows. Forever `Camelot/Blizzard_CharacterCreate_Templates.lua:102–141` uses the ordered details and `Camelot/Blizzard_CharacterCreate.lua:1307–1325` skips blank descriptions only for narration.
- [ ] VERIFIED (70688 and 70707): Each class or race catalog call returns an independent array and independent rows.
- VERIFIED (Forever Camelot UI): The original refresh selects the first enabled class in list order when the selected class is incompatible. Retail refresh does not do this. The simulator does not implement that UI decision in `SetSelectedRace`.

## Class detail and animation data

- [x] VERIFIED (enUS `ChrClasses` export and original Glue consumers): Class buttons use DB2 names and file names. The Retail tooltip uses `Description_lang`, `RoleInfoString_lang` and `DisabledString_lang`; Camelot details consume the description. An available class row does not publish visual kits or a loop wait.
- [x] VERIFIED (base data and original Retail animation consumer): The selected class supplies its nonzero base main and ground visual kits and the wait in seconds. The consumer uses those fields for its next request; the 2D simulator records the requested kit ID, not playback. Camelot substitutes its available-class row on an ID match, so it does not request the kits on that path.
- UNKNOWN: Live membership, an alternate selection's state, and any nonzero race/class visual overrides outside the base inputs measured here. Do not add classes to the offline roster based only on DB2 presence.

## New-character reset

- [x] VERIFIED (70688/70707): The reset selects the prepared race by the high 32 bits of the unsigned draw × candidate count product, or uses race 1 if no candidates exist. The ordinary class chooser uses the accepted race-row default or selects from qualifying alternatives by the same rule. The original Glue `OnShow` refresh displays both selections.
- VERIFIED (70688/70707): With no qualifying class, the examined chooser returns class byte 0. Game modes 2 and 3 instead store class bytes 14 and 15. These bytes do not establish the Lua result of a missing catalog row.
- INFERRED: A host supplies the ordered candidate lists, the accepted default class, and both draws. The offline scenario supplies Human/Warrior. Native eligibility, random-source lifetime, the alternate selection source, and Lua publication of a missing class row remain UNKNOWN.
- VERIFIED (selected consumer): Retail `Blizzard_CharacterCreate.lua:193–221` and Forever `Camelot/Blizzard_CharacterCreate.lua:220–271` call `ResetCharCustomize` with no arguments before refreshing a new character. No matching method declaration was found in either pinned generated API documentation set.

## Implementation inventory

- `src/c_api/c_character_creation.rs`: selection and catalog lookup.
- `crates/sim-base/src/lua_api/state/sim_state.rs`: supplied race and class selection and racial-ability records.

## Tests asserting this spec

- `tests/glue_character_select.rs`: original race and class selection and racial-trait narration consumers.
- `tests/character_create_altered_form.rs`: altered form transitions.

## Out of scope

Native race eligibility and complete race catalog replacement.
