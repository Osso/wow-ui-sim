# Quest-giver close and decline

`CloseQuest` and `DeclineQuest` on every client but Wrath. Wrath keeps its own 3.3.5a path ([accept](wrath-quest-accept.md), [turn-in](wrath-quest-turn-in.md)).

## What it must do

### Open quest giver

- [ ] A quest giver is open while its greeting, offer, progress or reward panel is open.
- [ ] A new NPC from `A_Admin.OpenQuestNpc` or `OpenMultiQuestNpc` replaces the old quest giver. An open quest giver first closes with the `CloseQuest` events, then the new NPC sends its event (order INFERRED).
- [ ] `A_Admin.CloseQuestNpc` closes an open quest giver in the same way, then sends `GOSSIP_CLOSED`.

### CloseQuest

- [ ] With an open quest giver, on every panel, also on the greeting without a selected quest, it clears the offer, the dialog, `questnpc` and the `QuestGiver` interaction (type 4) at the call, without a server step.
- [ ] It then sends `QUEST_FINISHED`, then `PLAYER_INTERACTION_MANAGER_FRAME_HIDE(4)`. The state is clear before the events, so a `CloseQuest` from the stock `OnHide` does nothing.
- [ ] With no open quest giver it sends no event.
- [ ] `CloseQuestFrame` does the same.

Native code also dispatches `PLAYER_INTERACTION_MANAGER_FRAME_HIDE(0)` and, except on Mists, a second `QUEST_FINISHED` (clean-room answer 200). How many times Lua listeners see them is UNKNOWN. The simulator sends each of the two events once. Era and Anniversary are not in the answer; their behaviour is INFERRED.

### DeclineQuest

- [ ] For a quest of an NPC it sends a request and waits: no event and no state change at the call. A second call while the request waits does nothing.
- [ ] Simulator policy (the server reaction is UNKNOWN): the answer arrives at the next tick. An NPC with another quest sends `QUEST_GREETING`. Otherwise the quest giver closes with the `CloseQuest` events.
- [ ] A quest of `A_Admin.SetQuestAutoLaunched(questID, true)` closes at the call.
- [ ] `CloseQuest` cancels a waiting request.
- [ ] Without an offer or dialog it does nothing.

### Accept and claim

- [ ] `AcceptQuest` and `GetQuestReward` close the quest giver: `QUEST_ACCEPTED` or `QUEST_TURNED_IN`, then the `CloseQuest` events (simulator policy).

## Tests asserting this spec

- `tests/quest_giver_close.rs` (every client but Wrath)
- `tests/classic_quest_buttons.rs` `the_decline_button_drops_the_offer`
- `tests/world_state_requests.rs` (Retail)

## Known gaps (current cycle)

- [ ] A quest giver supplies no `npc` unit, so there is no matching `npc` to clear.
- [ ] Giver types that close a decline at once are not modeled.
- [ ] A gossip window that the quest panel replaces calls `CloseGossip`, which also clears `questnpc` and an open progress or reward dialog.
