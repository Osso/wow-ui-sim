# Auth challenge dialog

`C_AuthChallenge` drives the stock `Blizzard_AuthChallengeUI` dialog on every client except Wrath. VERIFIED on Mists and Retail (clean room answer 345, part 8) unless a point says INFERRED; PTR, Forever, Era and Anniversary are INFERRED. There is no network: the host supplies each server step.

## What it must do

- [ ] All five functions are for secure code. A tainted call is reported as blocked and returns no value (INFERRED on Retail for all but `SetFrame`).
- [ ] `SetFrame(frame)` ignores a value that is not a table. A missing part or a wrong object type raises `Invalid challenge frame`.
- [ ] A challenge start cancels an active challenge, then shows `WaitFrame` and the dialog. INFERRED: the spinner starts at that time. Without a valid frame it fires `AUTH_CHALLENGE_UI_INVALID` and shows nothing.
- [ ] A form with 1 to 4 inputs shows `InputFrame`, with prompt, errors joined with `|n`, labels, length limits and password mode. Unused boxes and empty texts are hidden. Another number of inputs ends the challenge as failed. The height of `InputFrame` follows its contents (INFERRED rule).
- [ ] `Submit()` reads and clears (INFERRED) the boxes, sends the values and shows `WaitFrame`, without an event. Without a form it acts as `Cancel()`.
- [ ] `Cancel()` hides the dialog and fires `AUTH_CHALLENGE_FINISHED`, also without a challenge. An active challenge sends "cancelled".
- [ ] `OnTabPressed(editBox, shift)` moves the focus to the next or previous shown box, with a wrap.
- [ ] The end of a challenge fires `AUTH_CHALLENGE_FINISHED`. Success and cancel close the dialog; the error code `DENIED` shows `DeniedFrame` and another error shows `ErrorFrame`. `DidChallengeSucceed()` is true only if the last finished challenge succeeded; a new start does not reset it. A frame that becomes invalid in an active challenge fires `AUTH_CHALLENGE_UI_INVALID`, then `AUTH_CHALLENGE_FINISHED`.
- [ ] A typed value never appears in a debug text of the state.

## Host inputs

- `A_Admin.StartAuthChallenge()`
- `A_Admin.SetAuthChallengeForm(prompt, errors, inputs)`; each input has `id`, `label`, `password` and `maxLength`
- `A_Admin.FinishAuthChallenge(errorCode)`; nil is success

## Implementation inventory

- `src/c_api/c_auth_challenge.rs`: functions, state and host inputs
- `crates/sim-social/src/c_api/c_auth_challenge/dialog.rs`: frame check, texts and screens

## Tests asserting this spec

- `tests/auth_challenge_dialog.rs`

## Out of scope

- The HTTP requests and the JSON format. A request that cannot start is not modeled.
- The clear of the stored frame when the UI unloads.
