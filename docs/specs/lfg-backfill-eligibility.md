# LFG backfill eligibility

`CanPartyLFGBackfill()` reports whether the current party can continue an LFG activity.

## What it must do

- [x] INFERRED: Retail and PTR accept `partyLfgBackfillAllowed` in `A_Admin.SetGlobalObservations` and return the supplied boolean. False preserves the prior offline scenario. PTR uses the narrow `ptr_party_lfg_backfill` module because the shared `global_observations` module is gated to Retail/Forever.
- [ ] VERIFIED source selection: Retail `Blizzard_GroupFinder_Mainline.toc:7,12–13` selects `Shared/LFGFrame.lua:175–205` and the event-frame XML. The consumer retains a deferred continue offer on a roster change only while eligible. PTR has the equivalent call at `Shared/LFGFrame.lua:178,197`.

- [ ] VERIFIED (Retail 70688, R88h197): `GetPartyLFGBackfillInfo()` returns name, ID, type and a dungeon-derived number when eligible; otherwise it returns no values. INFERRED: the simulator resolves the active party slot against the dungeon catalog.
- [ ] VERIFIED (Retail 70688, R88h197): `PartyLFGStartBackfill()` rechecks eligibility and returns one true on its start path or no values if ineligible. INFERRED simulator behavior: record the slot and queue category as a request, not server acceptance. Replacing the party slot clears the local record.
- [ ] VERIFIED selection: Retail `Blizzard_GroupFinder_Mainline.toc:12–13` selects `Shared/LFGFrame.lua:2150–2166`; `Blizzard_StaticPopup_Game.toc:4–5` selects the continue dialog in `GameDialogDefs.lua:2736–2746`.

The pinned generated documentation does not declare these legacy names; their call sites establish the inferred types. Forever excludes the shared group finder on Camelot.

## How it works

- [Host observations](../admin-api/scenario-observations.md)

## Implementation inventory

- `src/lua_api/globals/real/global_observations.rs`: backfill eligibility observation (Retail).
- `src/lua_api/globals/real/ptr_party_lfg_backfill.rs`: PTR-only supplied observation and query.
- `src/c_api/c_lfg_info.rs`: party dungeon projection and backfill request.

## Tests asserting this spec

- `tests/api_gaps_45_consumers.rs::original_group_finder_refresh_retains_only_eligible_backfill_offer`
- `tests/ptr_party_lfg_backfill.rs`: PTR true/false/cleared supplied input.
- `tests/retail_visible_ui_18.rs`: original backfill cover and continue popup.

## Known gaps (current cycle)

- [ ] UNKNOWN: native eligibility calculation and server lifetime.
- [ ] VERIFIED (Retail 70688, R88h197): result four is zero for dungeon type other than 1 or 6. Otherwise the first match wins: stored subtype 3–7 plus one; map instance type 2 gives 3; difficulty flags bit 0 gives 2; otherwise 1. A missing map does not suppress the difficulty test. The simulator accepts supplied raw joined rows because its presentation subtype is not the stored DB2 subtype.

## Out of scope

- Queue submission, automatic matchmaking and instance completion.
