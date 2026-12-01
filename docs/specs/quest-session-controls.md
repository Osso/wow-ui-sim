# Quest Session controls

Retail and Forever project the host's Quest Session control snapshot through `C_QuestSession`. See [Quest Session controls](../wiki/systems/quest-session-controls.md) for the producer and evidence.

## What it must do

- [ ] **INFERRED:** `A_Admin.SetQuestSession(phase[, pendingCommand])` replaces the control state. `phase` is `none`, `eligible`, `waiting`, `member` or `owner`. The optional command is `None`, `Start` or `Stop` from `Enum.QuestSessionCommand`; omission clears it.
- [ ] **INFERRED:** `CanStart` requires `eligible` and no pending command. `CanStop` requires `owner` and no pending command. A `waiting` session exists but is not joined; a `member` or `owner` session exists and is joined.
- [ ] **INFERRED:** The available command selects `Start`, then `Stop`, then `SessionActiveNoCommand` for a joined session, otherwise `None`. The pending query reads the separate pending command. The host replays events separately; the snapshot alone does not invent a native event sequence.
- [x] The original Retail quest log hides absent controls, shows an execute button for Start, displays waiting help for a pending Start, and shows active status without the execute button for an active member.

## How it works

- [Original consumer and evidence](../wiki/systems/quest-session-controls.md)

## Implementation inventory

- `src/c_api/c_quest_session.rs` — state and query projection.
- `src/lua_api/workarounds/temporary/startup_namespace_defaults.rs` — invitation details and unsimulated profiles retain their existing behavior.

## Tests asserting this spec

- `tests/retail_namespace_consumers.rs::original_quest_session_panel_switches_commands`

## Known gaps (current cycle)

- [ ] **UNKNOWN:** Full native eligibility, command submission, server confirmations, and native event order.

## Out of scope

- Live server requests, invitation payloads, quest replay changes, and pending-command completion.
