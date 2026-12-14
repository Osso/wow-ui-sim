# Quest tracker inputs and encounter records

VERIFIED: `Blizzard_ObjectiveTracker.toc` selects the popup and quest tracker files on Retail, Forever and PTR. `QUEST_AUTOCOMPLETE` calls `AddAutoQuestPopUp` through the original quest tracker. Evidence: keep-models-91 clean-room Q1, Q3, Q4, Q8 (Retail 70688, Forever 70707, PTR 12.1.7).

## What it must do

- [x] VERIFIED (Retail and Forever): `GetNumAutoQuestPopUps` returns the current count. `GetAutoQuestPopUp` requires a numeric index, returns ID and type for a valid row, and returns zero values outside 1 through min(count, 175). INFERRED: truncate fractions.
- [x] VERIFIED (Retail and Forever): `AddAutoQuestPopUp` accepts OFFER or COMPLETE, errors on other types and returns false for quest ID zero. VERIFIED (Retail): `RemoveAutoQuestPopUp` uses the selected quest without a numeric argument and returns no values. INFERRED: same removal on Forever.
- [x] VERIFIED (PTR): the popup queries are published. The cached tracker calls both mutators. INFERRED: PTR uses the same contracts. Keep the existing simulator policy for active log membership and duplicates.
- [x] VERIFIED (Forever): `GetTasksTable` clears and reuses an optional table, or returns a new array for nil or no argument. VERIFIED (Retail and Forever): invalid arguments raise an error. INFERRED: Retail uses the same reuse contract. Do not change task selection or publish `GetTaskInfo` on PTR.

## How it works

- [Event dispatch](../event-system.md)
- [Quest readiness](quest-readiness-dialog.md)

## Implementation inventory

- `quest_surface/register.rs` and `temporary/quest_objective_defaults.rs`: popup publication and classic defaults.
- `real/quest_dialog.rs`: popup inputs and reads.
- `quest_surface/task_quest.rs`: task output arrays.

## Tests asserting this spec

`tests/keep_models_91.rs`: stock completion event, popup bounds, selection, argument errors and supplied task array identity.

## Known gaps (current cycle)

- [ ] UNKNOWN: duplicate-add behavior, add capacity, removal order and task filter meanings. Keep existing policies.

## Out of scope

UNKNOWN: native QuestUtil internals, target-spell mapping and timeline feature values. Do not replace Blizzard Lua or change those producers.
