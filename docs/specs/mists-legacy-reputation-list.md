# Mists legacy reputation list

The Mists Classic legacy reputation globals project the shared faction scenario rows into the original reputation-frame contract. VERIFIED native evidence from Mists 5.5.4.70631 covers visible counts, lookup by index, tuple arities, invalid header operations, selected faction identity and watched-slot requests. The Mists-only publication lives in `crates/sim-quests/src/c_api/mists_reputation_list.rs`; [the investigation](../wiki/investigations/mists-r21-classic-apis.md) records evidence limits and consumer selection.

## What it must do

- [x] Keep one sorted backing array with visible rows first and collapsed children after them. `GetNumFactions()` returns the visible-prefix length; ordinary populated lists show the next header at index 2 after `CollapseFactionHeader(1)` (INFERRED from native sort behavior).
- [ ] `GetFactionInfo(index)` reads all rows, visible rows first, and returns 16 values for a row with a faction record (the last two are booleans), 14 for a header without a record and 13 for a missing row. An argument that is not a number or a numeric string raises `Usage: GetFactionInfo(index)`.
- [ ] VERIFIED: a header without a record ("Inactive", "Other", faction ID 0) returns `name, "", 1, 0, 0, 0, nil, nil, true, isCollapsed, nil, nil, nil, 0`. A header with a record and no reputation returns standing 4, bar 0 to 3000, value 0 and boolean flags.
- [ ] VERIFIED: the index limit is all rows, not `GetNumFactions()`, thus an index above the visible count returns the data of a hidden row. Index 0, a negative index and an index above all rows + 1 use faction ID 0: the "Other" header if the list has it, else the missing row. UNKNOWN: exactly all rows + 1; tests must not assert it. `IsFactionInactive` returns one boolean; INFERRED: it uses the same lookup, and it is false outside the list.
- [ ] VERIFIED: result 12 (`isWatched`) is true if the row's reputation index equals the player's watched index. Index -1 also matches. INFERRED: -1 is the index of a player that watches nothing. The "Other" and "Inactive" headers return nil. A row without `reputation_index` returns false.
- [ ] `SetFactionInactive` moves a faction below the "Inactive" header, `SetFactionActive` moves it back, and `FactionToggleAtWar` changes the war flag. The original detail panel calls all three. INFERRED: the header is the last header and exists while it has a faction.
- [x] Sort headers with the special header first, then the native numeric header field descending, then by name; record-backed headers precede synthetic headers when earlier keys tie. The field's identity as Expansion is INFERRED. The simulator treats a nonzero `factionID` as record-backed (INFERRED mapping). The model field `header_sort_value` is simulator metadata, not a claim about the native field name.
- [x] Sort same-group rows with the header first, then named faction records ascending. Missing records compare equal. Different hidden groups compare equal in an unstable sort; tests must not assert hidden-row order.
- [x] A missing row returns `nil, nil, 1, 0, 0, 0, nil, nil, nil, nil, nil, nil, nil`.
- [x] `ExpandFactionHeader` and `CollapseFactionHeader` use one-based positions of the full backing array; an invalid or non-header index expands or collapses all headers.
- [ ] VERIFIED (clean room answers 116 and 124): `ExpandFactionHeader` and `CollapseFactionHeader` fire one `UPDATE_FACTION` before they return, for one header and for all headers, also without a change. INFERRED: `ExpandAllFactionHeaders` and `CollapseAllFactionHeaders` do the same.
- [ ] VERIFIED (clean room answer 124): `SetFactionInactive` and `SetFactionActive` accept a row of the full list, also a hidden row, with a nonzero faction ID, a faction record and a reputation slot from 0 to 999. A header must also be the first one in the client's header table. An accepted row fires `UPDATE_FACTION` before the call returns, also when it already has the state. A rejected row and an index outside the list do nothing and raise no error.
- [ ] INFERRED: the first header of the list is the first one of the header table (the client's first header depends on the player). A faction row without `reputation_index` has a slot; a header row without it has none. UNKNOWN: the result at `N+1`, where the simulator does nothing, and the place of an inactive header, which the simulator does not move.
- [ ] VERIFIED (clean room answer 116): a `FactionToggleAtWar` that changes the flag fires `UNIT_FACTION` with `player` before it returns, and not `UPDATE_FACTION`. A blocked call fires neither.
- [ ] VERIFIED: `SetSelectedFaction(index)` stores the faction ID of the row, also of a hidden row; index 0, a negative index and an index above all rows + 1 store ID 0. An argument that is not a number or a numeric string raises `Usage: SetSelectedFaction(index)`. It fires no event.
- [ ] VERIFIED: `GetSelectedFaction()` returns the position of the first visible row with the stored ID, else 0. The ID stays while its row is hidden. The reset state stores ID 0, thus the "Other" header is selected when it is visible.
- [ ] VERIFIED (clean room answer 175): `SetWatchedFactionIndex(index)` uses the one-based positions of the full list. It compares the signed 16-bit reputation slot of the row with the slot that the player watches. For another slot it sends a request; for the same slot it does nothing. It changes no state, fires no event before it returns, and returns no values. Index 0, an index outside the list, and a row without a faction record or reputation slot request `-1`, which clears the watch (INFERRED meaning). An argument that is not a number or a numeric string raises `Usage: SetWatchedFactionIndex(index)`. UNKNOWN: index `N+1`; tests must not assert it.
- [ ] VERIFIED (answer 175): the change of the player's watched slot fires one `UPDATE_FACTION`; an equal slot fires nothing. Two equal requests before the change are possible. INFERRED: the server supplies the change. In the simulator the next timer pass changes the slot and then fires the event.
- [ ] VERIFIED (clean room answer 174): the list, `GetFactionInfoByID`, `SetWatchedFactionIndex` and `C_Reputation` use one state.
- [ ] VERIFIED (answer 175): the client has `GetFactionInfoByID(factionID)`, and it uses the result builder of `GetFactionInfo`, also for a faction whose row is hidden. `Blizzard_QuestChoice.lua:144` uses the name.
- [ ] VERIFIED (answer 175; wowless `wow_classic`, build 5.5.4.71317): the client has no `GetWatchedFactionInfo` and no `SetWatchedFaction` global.

## How it works

- [The Mists R21 native evidence and selected-consumer proof](../wiki/investigations/mists-r21-classic-apis.md)
- [Reputation data and namespace](mists-reputation-fixture.md)

## Implementation inventory

- `crates/sim-quests/src/c_api/mists_reputation_list.rs` — Mists legacy list globals over `SimState.reputation`; one sorted list carries the visible prefix and hidden tail.
- `crates/sim-quests/src/lua_api/globals/real/reputation_placeholder_rows.rs` — values of a header without a record and of a missing row, for all classic clients.
- `SimState.watched_reputation_slot` — the slot that the player watches; each getter reads it. `SimState.watched_faction_requests` — the requests without an answer.
- `src/lua_api/env_init/mod.rs` — registers the Mists globals after profile bootstrap.

## Tests asserting this spec

- `tests/mists_r21_reputation.rs` — original Mists `ReputationFrame.lua`, visibility, lookup of hidden rows and outside the list, tuple counts, fallback, selection, the watched flag in each getter, the reputation reward of the original quest choice, all-header behavior, header values, the detail checkboxes and watched-slot mapping.

## Known gaps (current cycle)

- Native behavior at index `N+1` (`N` is all rows) is UNKNOWN; the regression does not assert it. The simulator leaves this case without a new request.
- `FactionToggleAtWar` in combat can fire `UI_ERROR_MESSAGE` (VERIFIED, answer 116); the simulator does not model this restriction. Events from a later server response are UNKNOWN.
- Player/connection availability is not modeled; the simulator accepts each request.
- `GetFactionInfoByID` gives nothing for a faction that is not in the list. The native result is UNKNOWN.

## Out of scope

- Native faction data and server-supplied selection defaults.
- The names of result positions 15 and 16. INFERRED: `hasBonusRepGain` and `canBeLFGBonus`.
- Era, Anniversary and Wrath: see [their rows](wrath-reputation-rows.md).
