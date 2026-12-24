# Mists R21 Classic API behavior

This page records behavior observed in the Mists 5.5.4.70631 native binary for the Classic reputation list, engraving-mode flag, and backpack-currency list. Era and Anniversary behavior is UNKNOWN and is not changed by this lane.

## Content

### Evidence scope and selected consumers

- **VERIFIED:** Native behavior in this page is from Mists 5.5.4.70631. Era 1.15.x and Anniversary native behavior is UNKNOWN.
- **VERIFIED:** The selected Mists `Blizzard_UIPanels_Game_Classic.toc` loads `Classic/ReputationFrame.lua` and `Classic/ContainerFrame_Shared.lua`; the selected `Blizzard_TokenUI_Mists.toc` loads the Mists TokenUI consumer. The integration tests assert the actual loaded Lua sources.
- **VERIFIED (pre-fix simulator test):** `ReputationFrame_Update` originally read a hidden child at visible index 2 after collapsing the first header because the simulator had not rebuilt the backing array.

### Classic reputation list

- **VERIFIED:** `GetNumFactions()` returns the visible-prefix length. The index limit of `GetFactionInfo(index)` is all rows: an index above the visible count gives a hidden row, and only 0, a negative index or an index above all rows + 1 uses faction ID 0 (clean room request 108; it corrects request 104). The result for exactly all rows + 1 is UNKNOWN.
- **INFERRED for ordinary populated lists:** after `CollapseFactionHeader(1)`, index 2 is the next visible header. Native sorting is verified; the visible-count path can exclude some empty, ineligible headers in states not covered by this model.
- **VERIFIED:** The native row comparator puts visible rows before hidden rows. Visible groups follow the separately sorted header order. Hidden groups compare equal, and the sort is unstable; hidden-tail order is undefined and tests must not assert it.
- **VERIFIED:** Headers sort with one special header first, then a numeric field descending, then by name; record-backed headers precede synthetic headers when the prior keys tie. The numeric field's identity as Expansion is **INFERRED**.
- **VERIFIED:** Within a group, the header comes first and rows sort by faction name. Rows with missing records compare equal.
- **VERIFIED:** `ExpandFactionHeader` and `CollapseFactionHeader` use one-based backing-array positions. An invalid or non-header index takes the expand-all or collapse-all path.
- **VERIFIED:** `GetFactionInfo` returns 16 values for a row with a faction record (also a header), 14 for the "Inactive" and "Other" headers, and 13 for the missing-row fallback `nil, nil, 1, 0, 0, 0, nil, nil, nil, nil, nil, nil, nil`.
- **VERIFIED:** Selected faction identity is stored by faction ID and resolved against the visible rows; a selected faction hidden by collapse has no visible index.
- **VERIFIED:** `SetWatchedFactionIndex` uses the same one-based full-array positions. It maps a row through its faction to the signed-16-bit reputation-slot field (the field identity as `ReputationIndex` is INFERRED). Index 0 and indices at least `N+2` map to the clear value -1; `N+1` is UNKNOWN because the native inclusive bound reads one slot past the array.

The simulator rewrites the shared `__wow_reputation_state.factions` table into one visible-prefix array. Each child row keeps an internal pointer to its owning header so later sorts preserve group membership. `SetWatchedFactionIndex` records the mapped signed slot in `SimState.last_watched_reputation_slot_request`; transport, player/connection checks and current-slot deduplication are not modeled. The regression leaves `N+1` unasserted. `headerSortValue` and `isSpecialHeader` are simulator fixture fields, not claimed native field names. Treating nonzero scenario `factionID` as record-backed is an inferred simulator mapping.

### `C_Engraving` mode

- **VERIFIED:** Mists `GetEngravingModeEnabled()` takes no arguments, returns one boolean, and starts false.
- **VERIFIED:** `SetEngravingModeEnabled(enabled)` stores the boolean and synchronously fires `ENGRAVING_MODE_CHANGED(enabled)` on every call, including unchanged values.
- **VERIFIED:** WowForever 1.60.1.70707 contains no Engraving or RuneCast strings; Era behavior remains UNKNOWN.
- **VERIFIED:** The original bag consumer updates rune icons from the event. The focused mode and original-consumer tests passed before the final reputation-only implementation change.

### Backpack currency

- **VERIFIED:** Mists `GetBackpackCurrencyInfo(index)` returns `name, count, icon, currencyID`, or four nils for an empty or out-of-range one-based watched-list slot.
- **VERIFIED:** `SetCurrencyBackpack` takes a one-based currency-tab list index and a numeric zero/nonzero flag. The native getter and setter have no three-slot cap.
- **VERIFIED:** The selected Mists TokenUI displays at most three watched slots; the API can return a fourth.
- **VERIFIED:** The focused currency API test and corrected original TokenUI test passed before the final reputation-only implementation change.

### Verification status

**VERIFIED:** all ten targeted Mists tests pass: four reputation tests, two currency tests and four engraving tests. The nine original UI tests select the ReputationFrame, TokenUI and bag consumers; the watched-slot test checks backing positions and request values directly. Every run preserved the source CVar file under the O_NOATIME guard. **VERIFIED:** the final Mists all-target build has zero compiler warnings or errors. All six all-target profile builds (Retail, PTR, Mists, Era, Anniversary, WowForever) completed with zero warnings. Their library suites passed: Retail 2,243, PTR 2,239, Mists 2,027, Era 1,984, Anniversary 1,984 and WowForever 2,011; each had one ignored test. **VERIFIED against origin/master `93125f591`:** the Mists `spell` failure-name set (38 failures) and `frame_position` failure-name set (one failure, `spellbook_layout::spellbook_frame_positions`) were unchanged. **VERIFIED:** the generated manifest test `manifest_interface_data::tests::test_manifest_count` passed (1/1). The `N+1` watched-index behavior, native player/connection gate and current-slot deduplication remain unmodeled; Era and Anniversary native behavior remains UNKNOWN.

## Sources

- `/home/osso/.local/state/wow-ui-sim/handoff/pr46-49-decomp-answers.md` — R21 native findings for Mists 5.5.4.70631 and the R21-1b reputation ordering follow-up.
- [Reputation list contract](../../specs/mists-legacy-reputation-list.md) and [fixture](../../specs/mists-reputation-fixture.md).
- [Engraving mode contract](../../specs/mists-engraving-inputs.md) and [backpack-currency contract](../../specs/mists-backpack-currency.md).
- [Reputation tests](../../../tests/mists_r21_reputation.rs), [currency tests](../../../tests/mists_r21_currency.rs), and [engraving tests](../../../tests/mists_engraving.rs).
- `src/c_api/mists_reputation_list.rs` and `src/lua_api/workarounds/temporary/reputation_state.rs` — simulator row-list projection.

## See Also

- [[mists-engraving-inputs]] — original engraving consumers and supplied-input boundaries.
- [[consumer-selection-and-red-proof]] — runtime-selected consumer and RED proof requirements.
