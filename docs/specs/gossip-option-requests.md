# Gossip option requests

`C_GossipInfo.RefreshOptions`, `SelectOption`, and `SelectOptionByIndex` use the active simulator gossip dialog. The pinned Retail, Forever and PTR `GossipInfoDocumentation.lua:173,197,209` declares them.

## What it must do

- [ ] INFERRED: Resolve `SelectOption` by gossip option ID and `SelectOptionByIndex` by the displayed row's `orderIndex`, not the position in the host list. A missing option or a closed dialog must not submit a selection.
- [ ] INFERRED: If the host supplies a confirmation for a row, send its ID, text and cost to `GOSSIP_CONFIRM` on an unconfirmed selection. A confirmed selection submits the canonical option ID, the optional text, and its optional confirmed flag as a host request.
- [ ] INFERRED: For the active dialog, record a refresh request. A supplied reply replaces the visible rows before `GOSSIP_OPTIONS_REFRESHED`. No reply must not replace the list or fire the event. Closing or opening another dialog discards any staged reply and confirmation data.

## How it works

- [Original task and gossip consumers](../wiki/investigations/consumer-selection-and-red-proof.md#retail-task-quests-and-gossip-option-consumers)
- [Gossip dialog presentation](gossip-dialog-presentation.md)

## Implementation inventory

- `src/c_api/c_gossip_dialog/option_actions.rs`: option selection, confirmation, refresh replies and host requests.
- `src/lua_api/sim_substates/mod.rs`: dialog owns the option action state.

## Tests asserting this spec

- `tests/gossip_option_requests.rs`: original gossip option button, StaticPopup confirmation callback and Torghast picker; shared host request and inactive dialog behavior.

## Known gaps (current cycle)

- [ ] UNKNOWN: native network timing, invalid option policy, confirmation lifetime, and input-code prompts.

## Out of scope

- NPC service effects and deductions; these requests do not grant rewards, teleport, or spend money.
