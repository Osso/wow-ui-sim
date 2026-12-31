# Quest Session controls

All clients but Wrath project the host's Quest Session control snapshot through `C_QuestSession`. See [Quest Session controls](../wiki/systems/quest-session-controls.md) for the producer and evidence.

## What it must do

- [x] **INFERRED:** `A_Admin.SetQuestSession(phase[, pendingCommand[, enabled]])` replaces the control state. `phase` is `none`, `eligible`, `waiting`, `member` or `owner`. The optional command is `None`, `Start` or `Stop` from `Enum.QuestSessionCommand`; omission clears it. The snapshot defaults to enabled when supplied and disabled before the host supplies it.
- [x] **INFERRED (R88h144):** `CanStart` requires an enabled manager, `eligible` and no pending command. `CanStop` requires an enabled manager, `owner` and no pending command. A `waiting` session exists but is not joined; a `member` or `owner` session exists and is joined.
- [x] **INFERRED (R88h147):** The proposed maximum is the lowest modeled level in the active party, including the player. With no active party, it is the player's level. The 70688 native query uses eligible entries and content tuning, not a raw party minimum (VERIFIED, R88h147). Exact arbitrary-party results and tuning inputs are UNKNOWN. A raw minimum is an explicit simulator policy.
- [x] **INFERRED (R88h144):** `RequestSessionStart` records pending `Start` only if the start guard succeeds. It does not create a session, join it, or dispatch lifecycle events. Both pinned profiles declare the cap query and Start request at `QuestSessionDocumentation.lua:56,101`.
- [x] **INFERRED:** `RequestSessionStop` records pending `Stop` only for an enabled owner with no pending command. It preserves the joined session until the host supplies a lifecycle response (Retail QuestSessionDocumentation.lua:105).
- [ ] **INFERRED:** The available command selects `Start`, then `Stop`, then `SessionActiveNoCommand` for a joined session, otherwise `None`. The pending query reads the separate pending command. The host replays events separately; the snapshot alone does not invent a native event sequence.
- [x] The original Retail quest log hides absent controls, shows an execute button for Start, displays waiting help for a pending Start, and shows active status without the execute button for an active member.
- [ ] **INFERRED:** `GetSuperTrackedQuest` reads the quest that `SetQuestIsSuperTracked` sets; `C_SuperTrack` reads the same one.

## How it works

- [Original consumer and evidence](../wiki/systems/quest-session-controls.md)

## Implementation inventory

- `src/c_api/c_quest_session.rs` — state and query projection.

## Tests asserting this spec

- `tests/retail_namespace_consumers.rs::original_quest_session_panel_switches_commands`
- `tests/retail_visible_ui_17.rs::original_quest_session_stop`
- `tests/startup_namespace_models.rs`

## Known gaps (current cycle)

- [ ] **UNKNOWN:** Full native eligibility, server submission and confirmations, and native event order.

## Out of scope

- Live server requests, invitation payloads, quest replay changes, and pending-command completion.
