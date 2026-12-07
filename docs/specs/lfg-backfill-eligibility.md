# LFG backfill eligibility

`CanPartyLFGBackfill()` reports whether the current party can continue an LFG activity.

## What it must do

- [ ] INFERRED: Retail and PTR accept `partyLfgBackfillAllowed` in `A_Admin.SetGlobalObservations` and return the supplied boolean. False preserves the prior offline scenario.
- [ ] VERIFIED source selection: Retail `Blizzard_GroupFinder_Mainline.toc:7,12–13` selects `Shared/LFGFrame.lua:175–205` and the event-frame XML. The consumer retains a deferred continue offer on a roster change only while eligible. PTR has the equivalent call at `Shared/LFGFrame.lua:178,197`.

The pinned generated documentation does not declare this legacy name; the conditional call establishes the inferred boolean contract. Forever excludes the shared group finder on Camelot.

## How it works

- [Host observations](../admin-api/scenario-observations.md)

## Implementation inventory

- `src/lua_api/globals/real/global_observations.rs`: backfill eligibility observation.

## Tests asserting this spec

- `tests/api_gaps_45_consumers.rs::original_group_finder_refresh_retains_only_eligible_backfill_offer`

## Known gaps (current cycle)

- [ ] UNKNOWN: native eligibility calculation and server lifetime.

## Out of scope

- Queue submission, automatic matchmaking and instance completion.
