# Legacy tutorial trigger

`TriggerTutorial` starts a tutorial of the stock `TutorialFrame`. The source is clean-room answer 253: VERIFIED for Mists, INFERRED for the other clients.

## What it must do

- [x] Exist on every client.
- [x] Accept the IDs 1–61 on Mists, Era and Anniversary and 1–65 on the other clients. Another number does nothing.
- [x] Keep two sets, as the client does: *triggered* (`TriggerTutorial` checks and sets it) and *flagged* (`IsTutorialFlagged` reads it). `FlagTutorial` and `ClearTutorials` fill both; `ResetTutorials` clears both.
- [x] For an ID that is not triggered: mark it, then fire `TUTORIAL_TRIGGER(id, false)` only when `showTutorials` is not zero. INFERRED: the event arguments.
- [x] For a triggered ID: do nothing.
- [x] Return no values.
- [x] On Wrath, Retail, PTR and Forever, `GetPrevCompleatedTutorial(id)` and `GetNextCompleatedTutorial(id)` return the nearest flagged ID below or above `id`, or nil. INFERRED from the buttons of the stock window.

`TriggerTutorial` does not set the *flagged* set. The stock window of Wrath and Retail returns at once for a flagged tutorial, and it calls `FlagTutorial` itself when it shows one.

## Tests asserting this spec

- `tests/legacy_trigger_tutorial.rs`: publication, mark, event, second call and reset.
- `tests/classic_tutorial_settings.rs`: the stock Classic window and its alert button.
- `tests/wrath_option_toggles.rs`: the stock Wrath window with its previous and next buttons.
- `tests/test_camera_tutorial_consumers.rs`, `tests/forever_camera_tutorial_consumers.rs`, `tests/task_quest_interactions.rs`: stock callers.

## Known gaps

- The simulator does not store the tutorials between sessions.
- Kiosk mode does not restrict `CanResetTutorials`.
- The simulator default of `showTutorials` is 0; the native default is 1.
