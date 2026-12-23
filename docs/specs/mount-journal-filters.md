# Mount journal filters

Retail filter state is session-local. Fresh collected, source, and type masks are zero. `SetDefaultFilters` sets collected mask `3`, the valid source bits among indices 0–11, and type mask `0x1f`. It leaves search unchanged. `IsUsingDefaultFilters` compares those three masks exactly and ignores search.

Getters use zero-based bit indices. Source checks require both a set bit and valid source data. Type validity accepts 0–31 except 3; setting type 3 or an out-of-range type raises an error. Bulk type reset nevertheless sets bit 3. Collected setters accept 0–3; invalid source setters do nothing. Bulk operations replace the source and type masks rather than preserving higher bits.

The original Collections consumer registers `SetDefaultFilters` as a reset callback, but does not call it from `MountJournal_OnLoad`. Thus loading the consumer does not itself initialize the filters. **INFERRED (R88h70 pending):** the simulator gameplay login initializes the documented default masks once before `PLAYER_LOGIN` listeners, so the first original journal opening displays collected mounts. Native zero construction is unchanged; no native login caller is established. Subsequent logins in the same environment do not reset user filters.

## Collected dragonriding mounts

Retail `C_MountJournal.GetCollectedDragonridingMounts()` returns the catalog-ordered array of collected mount IDs whose dragonriding eligibility was supplied with `A_Admin.SetDragonridingMount(mountID, eligible)`. No supplied eligible mounts means an empty array. Journal search and display filters do not change that collection query. **VERIFIED** `MountJournalDocumentation.lua:77–83` declares the array; `Blizzard_Tutorials.toc` selects `Blizzard_Tutorials_RPE.lua:481–493`, which chooses an eligible mount action button. **INFERRED:** the join against collection membership. Native classification and ordering are UNKNOWN.

## Native basis (70688 behavioural spec)

The clean-room evidence is `native-evidence-70688/C_MountJournal_FilterState.md` and the function-specific files `GetCollectedFilterSetting.md`, `IsSourceChecked.md`, `IsTypeChecked.md`, `IsValidSourceFilter.md`, `IsValidTypeFilter.md`, `IsUsingDefaultFilters.md`, `SetDefaultFilters.md`, `SetSearch.md`, `SetSourceFilter.md`, `SetTypeFilter.md`, `SetCollectedFilterSetting.md`, `SetAllSourceFilters.md`, and `SetAllTypeFilters.md`. These describe build 70688, whereas the pinned Retail UI is 70575.

## Known gaps

- Event delivery timing relative to setter return is unknown. The simulator sends `MOUNT_JOURNAL_SEARCH_UPDATED` during the setter call when displayed IDs change; native listener notifications can occur even without a displayed-list change.
- Native valid-source data is runtime-dependent. Decomp M8(d) (single route, not yet corroborated) reports that the client builds the mask by OR-ing `1 << sourceType` over every loaded mount row and skips source types of 32 or more. The mask therefore lists the source types present in the mount data, not a curated list. The simulator initializes the valid-source mask from the supplied mount rows (INFERRED from M8(d)). Retail 70688 fixture rows contain sources 0–3; the source getter and displayed-list filter read each row’s `SourceTypeEnum`. Native data refresh is not modeled. The table name and the signedness of the source field are unknown.
- Exact type-error text for invalid collected indices and search argument errors is unknown.
- Verified (M8): `LE_MOUNT_JOURNAL_FILTER_COLLECTED/NOT_COLLECTED/UNUSABLE` are 1/2/3 and `NUM_LE_MOUNT_JOURNAL_FILTERS` is 3. The collected getter tests bit == index for 0–3 and returns false above 3. Blizzard_MountCollection passes the constants directly, so after `SetDefaultFilters` (bits 0 and 1) the original UI reports Collected checked and Not Collected/Unusable unchecked.
- Which native bit the displayed-list filter reads for collected, uncollected and unusable mounts is unknown. The simulator filters with the UI constants (1, 2, 3).
- The 70575-to-70688 behavior differences require native confirmation.

## Pinned declarations and consumer

Retail `Blizzard_APIDocumentationGenerated/MountJournalDocumentation.lua:86-98,420-455,518-550,564-593` declares the filter getters, setters, reset and search. `Blizzard_Collections/Mainline/Blizzard_MountCollection.lua:137-193,221-259,952-985` binds the dropdown and search. `Blizzard_Collections/Blizzard_Collections_Mainline.toc:5-6,10,14` selects the load-on-demand consumer. `Blizzard_Menu/MenuTemplates.lua:855-905` defines reset callback and visibility behavior.

## Forever (1.60.1.70707, R88h227)

**VERIFIED:** Reset ownership indices 1/2/3 select collected and not-collected when `onlyShowCollectedItemsInJournal` is off; when on, only collected is selected. All five type selection bits are set and source selection contains the allowed low twelve bits. `IsUsingDefaultFilters` compares those same masks. `MountJournalDocumentation.lua:86,429–483,536–567,592–603` declares the filter APIs. The original `Blizzard_Collections.toc:25–26` selects `Mainline/Blizzard_MountCollection.lua:914–1010` (ownership, type, and source menu toggles).

**INFERRED:** The initial simulator scenario preserves the previously visible full catalog. The source menu's one-based labels map to the supplied zero-based catalog source types; the type labels use indices 1–5. Distinct selected categories within a family are alternatives, while families and search intersect. Uncollected rows are governed by Not Collected rather than Unusable, even if unsummonable. A changed displayed list delivers one synchronous `MOUNT_JOURNAL_SEARCH_UPDATED` so the original provider refreshes. **UNKNOWN:** Native initial masks, actual allowed category mask and per-row predicate, and setter notification conditions.
