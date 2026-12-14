# keep-models-91: PTR tracker globals, empty encounter-event catalog

Status: implemented simulator model. PTR publishes the Rust tracker
globals; Retail/Forever unchanged; classic profiles keep base
temporary Lua. `C_EncounterEvents` catalog is empty on all profiles
(fabricated IDs removed).

Authority: clean-room answer for keep-models-91 (builds Retail
12.1.5.70688, PTR 12.1.7, Forever 1.60.1.70707; relayed copy in
handoff evidence, source sha256 cfbf188f…dee0). Labels below match
that answer exactly.

## What it must do

- [x] PTR publishes Rust `GetTasksTable`, `GetTaskInfo`, popup
      quartet (`Add/Get/GetNum/RemoveAutoQuestPopUp`),
      `SpellCanTargetQuest`, `C_QuestHub.IsAreaPOICurrentlyRelatedToHub`,
      `C_LFGList.CanCreateQuestGroup` — VERIFIED PTR publication;
      handler contracts INFERRED equal to Retail/Forever.
- [x] `GetTasksTable([table])`: optional table/nil arg reused
      (cleared) VERIFIED (Forever; Retail same intent); other types
      error VERIFIED; always exactly one table VERIFIED.
- [x] `GetAutoQuestPopUp(index)`: required number VERIFIED;
      out-of-range returns 0 values VERIFIED; fractional INFERRED
      truncated.
- [x] `AddAutoQuestPopUp`: 1 boolean VERIFIED; questID 0 returns
      false VERIFIED; unknown type errors VERIFIED; duplicate-add
      behavior UNKNOWN (model dedupes by questID; unasserted).
- [x] `RemoveAutoQuestPopUp([questID])`: 0 values, no usage errors
      VERIFIED (Retail). Order/compaction UNKNOWN (model retains
      order; unasserted).
- [x] `SpellCanTargetQuest`: VERIFIED formula over target GUID/flags;
      pending-spell mapping INFERRED (existing model; empty = false).
- [x] `IsAreaPOICurrentlyRelatedToHub`: required int args VERIFIED;
      unknown IDs false VERIFIED (Retail); PTR INFERRED same.
      Relation-test order VERIFIED (Retail); simulator keeps the
      host-supplied relation sets (INFERRED R88h114, unchanged).
- [x] `C_LFGList.CanCreateQuestGroup`: required int, bad arg errors
      VERIFIED; unknown unasserted beyond false default INFERRED.
- [x] `C_EncounterEvents.GetEventList()` empty VERIFIED shape
      (null source gives empty list, Forever); catalog UNKNOWN —
      no fabricated IDs. `GetEventInfo` not-found 0 values VERIFIED
      (Forever). Color/sound setters keep the existing override
      store gated on catalog membership (INFERRED store shape).
- [x] Kept temporary (UNKNOWN internals): timeline demo Lua on
      non-model profiles; QuestCache/QuestUtil helper Lua off
      Retail/Forever; `IsFeatureAvailable/Enabled` runtime values
      UNKNOWN (no assertion; model unchanged).

## Consumer evidence

- VERIFIED (PTR cache): `BonusObjectiveTracker:LayoutContents` ->
  `GetTasksTable` -> `AddQuest` -> `GetTaskInfo` ->
  `SetUpQuestBlock` -> `QuestUtil.CanCreateQuestGroup` /
  `QuestShowsItemByIndex`; `AutoQuestPopupTrackerMixin` ->
  popup quartet; `WorldQuestDataProvider`/`WorldMapActionButton`
  -> `SpellCanTargetQuest`; `QuestOfferDataProvider` ->
  `IsAreaPOICurrentlyRelatedToHub`; `LFGListInfoDocumentation`
  -> `CanCreateQuestGroup`.
- VERIFIED (base): PTR had Lua `{}` tasks, Lua 0/nil popups, Lua
  false spell/hub queries; classic profiles keep that surface.

## Tests asserting this spec

`tests/keep_models_91.rs`: PTR producer/task-reuse/popup/error,
bonus-tracker opener; Retail/Forever preservation; classic base
preservation; empty encounter catalog (all profiles).
