# Wrath, Era and Anniversary reputation rows

Wrath `GetNumFactions()` and `GetFactionInfo(index)` read supplied `SimState.factions` rows in order. `FrameXML/ReputationFrame.lua:124` consumes the count; lines 158 and 278 consume the 13 fields. The historical signature is in `data/patch-api/sources/3.0.2-api-changes.wikitext:454`. `FrameXML/ReputationFrame.xml:776–778` wires the load, show and event handlers; `FrameXML/ReputationFrame.lua:23–41` registers `UPDATE_FACTION` and invokes the update on show or on the event while visible.

The initial empty list and the absence of Lua return values for indices outside the supplied list are best-guess simulator scenario defaults: native behavior is unknown. All 13 row fields come from supplied state, including at-war, header, collapsed, watched, and child flags; none is a fixed native default. `FactionEntry::default()` provides zero, empty, and false values when a scenario omits fields; those are simulator scenario defaults, not native values. The returned flags describe supplied rows only: native population and filtering are outside this contract.

Headers collapse and expand, a faction can move to the "Inactive" header at the end, and the selection stays on its faction when rows move. `src/lua_api/globals/real/legacy_reputation.rs` implements the list for all three clients.

Era and Anniversary load `Blizzard_UIPanels_Game/Vanilla/ReputationFrame.lua` (VERIFIED from the TOC). It reads `factionID` as the 14th value, so these clients get 14 values. It also names two bonus values after it and does not use them; the model has no such data and returns nothing for them.

INFERRED: `SetSelectedFaction` with an index after the last row selects the last row, and it fires `UPDATE_FACTION`.

Tests: `tests/wrath_character_pane.rs`, `tests/classic_reputation_pane.rs`, `tests/faction_probes.rs`.
