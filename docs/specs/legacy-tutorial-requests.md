# Legacy tutorial trigger

`TriggerTutorial` starts a tutorial of the stock `TutorialFrame`. The sources are the clean-room answers 253, 255 and 256: VERIFIED for Mists and Retail where the text says so.

## What it must do

- [x] Exist on every client, with `GetPrevCompleatedTutorial` and `GetNextCompleatedTutorial`. VERIFIED (wowless lists) for every client but Wrath.
- [x] Accept the IDs 1–61 on Mists, Era and Anniversary and 1–65 on the other clients. Another number does nothing.
- [x] Keep two sets, as the client does: *triggered* (`TriggerTutorial` checks it) and *flagged* (`IsTutorialFlagged` reads it).
- [x] Keep the ordered list of the flagged tutorials: a new one goes to the end, no duplicates. `ResetTutorials` empties the sets and the list. `ClearTutorials` fills the sets, but adds nothing to the list.
- [x] `TriggerTutorial` returns no values and does nothing for a triggered ID. For another ID:

| Clients | `showTutorials` not zero | `showTutorials` zero |
|---|---|---|
| Mists (VERIFIED), Era and Anniversary (INFERRED) | flags the ID (sets and list), then the event | flags the ID, no event |
| Retail (VERIFIED), PTR, Forever and Wrath (INFERRED) | only the event; the next call sends it again until something flags the ID | flags the ID, no event |

- [x] The event is `TUTORIAL_TRIGGER(id, false)`. INFERRED: its name and arguments.
- [x] `GetPrevCompleatedTutorial(id)` and `GetNextCompleatedTutorial(id)` walk the ordered list. No value: at an end, for an ID that is not in the list, and for Next when the neighbor is the last ID (61 or 65). A fraction is cut off; another type is the error `Usage: GetNextCompleatedTutorial("tutorial")` (or `GetPrev…`). VERIFIED for Mists and Retail, INFERRED for the others.

## Native quirk: the neighbor plus 1

VERIFIED for Mists and Retail (answer 256), INFERRED for the others: the result is the ID of the neighbor **plus 1**. With 5 and 9 in the list, `Next(5)` is 10 and `Prev(9)` is 6. This is an error of the client. Do not repair it here, and do not patch the stock window.

The effect in the stock window (probed): on Wrath the previous button of tutorial 2, after 42, opens 43. Retail and Forever skip an ID without tutorial data, so a button can stay off. No Lua error: `DISPLAY_DATA` answers an unknown ID with fallback data.

## Why two rules

The windows of Wrath and Retail return at once for a flagged tutorial and call `FlagTutorial` themselves. The window of Mists, Era and Anniversary does not ask, so it opens although the ID is flagged before the event.

## Tests asserting this spec

- `tests/legacy_trigger_tutorial.rs`: publication, both rules, reset, order and neighbors.
- `tests/classic_tutorial_settings.rs`: the stock Classic window and its alert button.
- `tests/wrath_option_toggles.rs`: the stock Wrath window with its previous and next buttons.
- `tests/test_camera_tutorial_consumers.rs`, `tests/forever_camera_tutorial_consumers.rs`, `tests/task_quest_interactions.rs`: stock callers.

## Known gaps

- The client keeps the ordered list in the CVar `flaggedTutorials`; the simulator does not store the tutorials between sessions.
- `GetPrevCompleatedTutorial(0)` matches an empty slot of the native list and returns the last entry plus 1. The simulator returns no value.
- Kiosk mode does not restrict `CanResetTutorials`.
- The simulator default of `showTutorials` is 0; the native default is 1.
