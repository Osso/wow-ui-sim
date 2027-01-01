# Kiosk session namespace (W11)

## Scope and evidence

Task W11 from `cleanroom-answer-3.md` (Retail 70688 / Forever 70707, VERIFIED):
the namespace is the global `Kiosk`; `C_Kiosk` is absent. One common gate byte
controls every gated method: while the kiosk is inactive, each gated method
returns 0 values on both builds. `GetKioskLoginInfo` has no gate.
VERIFIED (W17): `IsCompetitiveModeEnabled` and `IsEnabled` each return one boolean false while inactive. Active-state effects send packets; `ShutdownSession`
resets the state block. The Forever active branch details below are VERIFIED;
Retail has no native reconstruction and its active results remain UNKNOWN.

Published members:

- Both builds: `StartSession`, `IsExpired`, `EnableGodMode`, `IsInLobby`,
  `RequestHousingReset`, `IsHousingResetPending`, `ShutdownSession`,
  `GetKioskLoginInfo`, `IsCompetitiveModeEnabled`, `IsEnabled`.
- Retail only: `GetCharacterTemplateSetIndex`.
- Forever and PTR: `GetCharacterTemplateSetID(experience)`,
  `GetSessionDuration(experience)`, `GetSecondsRemaining` (`max(end - now, 0)`),
  `IsSessionTimed`, `IsSessionActive`, `ShouldDeleteAllCharacters`. Every
  Forever-only method is VERIFIED absent on Retail. Forever `StartSession`
  takes `durationSeconds`; Retail `StartSession` reads no Lua argument.
- [x] `Enum.KioskExperience` is `One` = 0 and `Two` = 1 on Forever and PTR, and absent on Retail (VERIFIED, wowless captures).
- [ ] PTR 70668 has these 16 functions and not `GetCharacterTemplateSetIndex` (VERIFIED, clean-room
  answer 648). INFERRED: they behave as on Forever; both clients have the same stock consumers.

Cached consumers confirm the shapes: Retail
`Blizzard_Kiosk/Housing/Game.lua` calls `StartSession()`,
`IsHousingResetPending()`, `RequestHousingReset()`, `IsInLobby()`,
`IsExpired()`, `EnableGodMode()`; `Housing/Glue.lua` calls
`IsCompetitiveModeEnabled()` and `GetCharacterTemplateSetIndex()`. Forever
`BlizzCon2026/Game.lua`, `Glue.lua`, `ReadinessCheck.lua`, `Gamescom2025/Game.lua`
and `BlizzCon2026/Utils.lua` call the Forever-only members with
`Enum.KioskExperience` inputs and fall back on nil (`or DEFAULT`).

## Simulator policy

Registration stays in `src/c_api/kiosk.rs`, Retail, PTR and Forever
(`register_runtime_client_services`). No session input means the offline
inactive gate: every gated method returns 0 values. The two enabling predicates are not gated. The pre-existing backed session
model is preserved: `A_Admin.SetKioskSession({enabled, competitive,
accountName?, password?, realmAddress?})` (see `docs/admin-api/kiosk.md`) still
supplies the `IsEnabled`/`IsCompetitiveModeEnabled` booleans and the three
`GetKioskLoginInfo` strings, and on Forever and PTR `A_Admin.SetBlizzCon2026Session`
still supplies `Kiosk.IsSessionActive` independently of event activation. An explicit false result is distinct from no supplied observation (zero results). With `enabled = true` those queries
return one boolean, so the original selected consumers (for example
Retail `PVEFrame.lua` `ToggleLFDParentFrame`, Forever `BlizzCon2026/Utils.lua`
`IsColdSwapEnabled`) keep their behavior.

Active branch (cleanroom-answer 2026-12-16):

- `enabled` is the gate; while inactive every gated method still returns 0
  values and changes no state.
- VERIFIED (Forever): active `StartSession` parses `durationSeconds`, resets
  elapsed time to 0, sets threshold bits 300.0 and 60.0, sets mode 1 and the
  duration, and sets each threshold-active byte by checking >300 and >60
  seconds; it returns 0 values. The exact native start condition is UNKNOWN;
  the simulator requires a finite nonnegative Forever duration.
- VERIFIED (Forever): active `ShutdownSession` returns 0 values, resets
  elapsed time and duration to 0, resets mode to 0, sets threshold bits 300.0
  and 60.0 and clears both threshold-active bytes; it does not write `enabled`
  or the pending byte. The native shutdown callback with reason 5 is a
  recorded native observation; the simulator has no matching kiosk shutdown
  event or callback surface, so its downstream effects and packet sends are
  UNKNOWN and not modeled.
- VERIFIED (Forever): active `IsExpired` returns one boolean `(mode == 2)`,
  `IsInLobby` returns one boolean `(mode == 0)`, and `IsHousingResetPending`
  returns one boolean from the pending byte. Active `RequestHousingReset`
  returns 0 values; its pending-byte effect is UNKNOWN in the supplied answer
  and is not invented.
- VERIFIED (Forever, W11): active `GetSecondsRemaining` returns
  `max(end - now, 0)`. INFERRED mapping: `end` is the supplied session start
  clock plus `durationSeconds` and `now` is the simulator clock; `ShutdownSession`
  clears the mapped end with duration 0.
- INFERRED: active `EnableGodMode` returns 0 values and changes no state; its
  native return values are UNKNOWN. Consumers (Retail `Blizzard_Kiosk/Housing/Game.lua`)
  only call it for its packet effect, so the simulator uses a no-op best guess
  and no test asserts its return.
- Other active returns not covered by evidence (`GetCharacterTemplateSetID`,
  `GetSessionDuration`, `IsSessionTimed`, `ShouldDeleteAllCharacters`,
  `GetCharacterTemplateSetIndex`, and Retail's active branch) are UNKNOWN.
  Retail's active calls preserve the prior 0-value result with no state
  mutation as simulator preservation, not native evidence; no test asserts an
  active Retail result. The other Forever placeholders likewise keep 0-value
  no-op results with no test assertions.
- UNKNOWN: mode 2 and a true pending byte have no supplied host input or
  verified transition. The active `IsExpired` and `IsHousingResetPending`
  initial checks are preservation checks; they do not reject a constant-false
  producer.

Unresolved, not invented:

- The native state byte is not modeled. While a supplied session is enabled,
  `IsEnabled`/`IsCompetitiveModeEnabled` return booleans, not the native byte.
- The native shutdown callback with reason 5 and packet sends are UNKNOWN
  downstream effects and are not modeled.
- The offline gate ignores the experience argument.

Mists, Era and Anniversary use the same session model. Their API lists have `GetCharacterTemplateSetIndex`, `GetKioskLoginInfo`, `IsCompetitiveModeEnabled`, `IsEnabled`, `IsExpired`, `IsInLobby`, `ShutdownSession` and `StartSession`, and no housing or god mode function. Wrath has no `Kiosk`.

## Tests

`tests/wowless_kiosk.rs`: per-build publication, 0-value inactive returns including `IsSessionActive` when no session is supplied, supplied enabled/competitive booleans on Retail and Forever, and the verified Forever active branch (`IsExpired`, `IsInLobby`, `IsHousingResetPending`, `StartSession`, `RequestHousingReset`, `ShutdownSession`, `GetSecondsRemaining`). Retail asserts no active gated result. `tests/stub_o_navigation.rs` covers the supplied session.
