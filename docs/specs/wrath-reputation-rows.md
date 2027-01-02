# Wrath, Era and Anniversary reputation rows

Wrath `GetNumFactions()` and `GetFactionInfo(index)` read supplied `SimState.factions` rows in order. `FrameXML/ReputationFrame.lua:124` consumes the count; lines 158 and 278 consume the 13 fields. The historical signature is in `data/third-party/warcraft-wiki/patch-api/sources/3.0.2-api-changes.wikitext:454`. `FrameXML/ReputationFrame.xml:776–778` wires the load, show and event handlers; `FrameXML/ReputationFrame.lua:23–41` registers `UPDATE_FACTION` and invokes the update on show or on the event while visible.

The initial empty list is a simulator scenario default. All 13 fields of a row with a faction record come from supplied state, including at-war, header, collapsed, watched, and child flags; none is a fixed native default. `FactionEntry::default()` provides zero, empty, and false values when a scenario omits fields; those are simulator scenario defaults, not native values. The returned flags describe supplied rows only: native population and filtering are outside this contract.

Headers collapse and expand, a faction can move to the "Inactive" header at the end, and the selection stays on its faction when rows move. `crates/sim-quests/src/lua_api/globals/real/legacy_reputation.rs` implements the list for all three clients.

Era and Anniversary load `Blizzard_UIPanels_Game/Vanilla/ReputationFrame.lua` (VERIFIED from the TOC). It unpacks 16 values, so these clients also get `factionID`, `hasBonusRepGain` and `canBeLFGBonus`.

INFERRED from Mists 5.5.4 (clean room requests 102 and 104), on all three clients:

- A header without a faction record ("Inactive", "Other", faction ID 0) has standing 1 and bar values 0, 0, 0. `isHeader` and `isCollapsed` are booleans; the other flags are nil. It returns 14 values, on Wrath 13.
- The headers of the game scenario have a faction record without reputation: standing 4, bar 0 to 3000, value 0, `hasRep` false.
- An index outside the list returns the "Other" header if the list has it, else `nil, nil, 1, 0, 0, 0` and seven nils. A non-number is a usage error.
- `SetSelectedFaction` outside the list clears the selection, and it fires no event. The panel refreshes itself.
- `IsFactionInactive` returns one boolean.
- `SetWatchedFactionIndex` (answer 175) changes nothing before it returns, and returns no values. The next timer pass changes the watch and then fires one `UPDATE_FACTION`. The watched faction again: no change and no event. Index 0, an index outside the list and a header without reputation clear the watch. A non-number is a usage error.

The original panels do not need the change before the setter returns. Wrath `ReputationFrame.xml:758-763` updates the watch bar directly after the setter, and `:911-923` updates it again on `UPDATE_FACTION`. Era and Anniversary `Vanilla/ReputationFrame.xml:822-825` only call the setter; `Vanilla/ReputationFrame.lua:17-20` and `Blizzard_ActionBar/Classic/StatusTrackingManagerOverrides.lua:3` listen for the event.

Tests: `tests/wrath_character_pane.rs`, `tests/classic_reputation_pane.rs`, `tests/faction_probes.rs`.

`C_Reputation` on Wrath has no list, selection or watch members; the original frame uses the legacy globals. The paragon and major faction queries stay registered.

## Era and Anniversary

`SimState.factions` is the one reputation model: the legacy globals, `C_Reputation`, the merchant reputation requirement and the watch bar use it. These clients have no Lua reputation state.

- `C_Reputation` has `GetGuildFactionData`, `GetWatchedFactionData`, `IsAccountWideReputation`, `RequestFactionParagonPreloadRewardData` and the paragon and major faction queries (VERIFIED: wowless `wow_classic_era` and `wow_anniversary` have these members).
- `GetWatchedFactionData` returns the watched row, else nil. While no faction is watched the watch bar is hidden.
- `IsAccountWideReputation` returns false (INFERRED).
- `GetGuildFactionData` returns nil outside a guild; in a guild faction 1168, reaction 8, value 1000 of 0 to 1000 (INFERRED). Difference: Mists returns the record of faction 1168 also without a guild (VERIFIED there, [Mists data](mists-reputation-fixture.md)). Whether Era and Anniversary do the same is UNKNOWN.
- The clients have no `SetWatchedFaction` and `GetWatchedFactionInfo` globals (VERIFIED: wowless).

The game scenario gives the default character the factions of client build 1.15.9.70003 (`data/blizzard/factions/era.tsv`, VERIFIED IDs, headers, names, descriptions and base reputations): the side header of the race, "Steamwheedle Cartel", then `FACTION_OTHER`, each with its factions by name. These are simulator choices: the factions listed, the order, each standing as the base reputation for race and class, and no watched faction. At war follows faction flag 2. War cannot be toggled on a header, with flag 16 or below Unfriendly (INFERRED).

Tests: `tests/classic_reputation_pane.rs`; `tests/blizzard_ui/blizzard_actionbar/behavior_reputation_bar_update.rs` for the original watch bar.

Not modeled: reputation gain (`CHAT_MSG_COMBAT_FACTION_CHANGE`), `CollapseAllFactionHeaders` and `ExpandAllFactionHeaders`.
