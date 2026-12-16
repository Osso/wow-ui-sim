# Kiosk session namespace (W11)

## Scope and evidence

Task W11 from `cleanroom-answer-3.md` (Retail 70688 / Forever 70707, VERIFIED):
the namespace is the global `Kiosk`; `C_Kiosk` is absent. One common gate byte
controls every gated method: while the kiosk is inactive, each gated method
returns 0 values on both builds. `GetKioskLoginInfo` has no gate.
VERIFIED (W17): `IsCompetitiveModeEnabled` and `IsEnabled` each return one boolean false while inactive. Active-state effects send packets; `ShutdownSession`
resets the state block. The exact return counts in the active branches are
UNKNOWN.

Published members:

- Both builds: `StartSession`, `IsExpired`, `EnableGodMode`, `IsInLobby`,
  `RequestHousingReset`, `IsHousingResetPending`, `ShutdownSession`,
  `GetKioskLoginInfo`, `IsCompetitiveModeEnabled`, `IsEnabled`.
- Retail only: `GetCharacterTemplateSetIndex`.
- Forever only: `GetCharacterTemplateSetID(experience)`,
  `GetSessionDuration(experience)`, `GetSecondsRemaining` (`max(end - now, 0)`),
  `IsSessionTimed`, `IsSessionActive`, `ShouldDeleteAllCharacters`. Every
  Forever-only method is VERIFIED absent on Retail. Forever `StartSession`
  takes `durationSeconds`; Retail `StartSession` reads no Lua argument.

Cached consumers confirm the shapes: Retail
`Blizzard_Kiosk/Housing/Game.lua` calls `StartSession()`,
`IsHousingResetPending()`, `RequestHousingReset()`, `IsInLobby()`,
`IsExpired()`, `EnableGodMode()`; `Housing/Glue.lua` calls
`IsCompetitiveModeEnabled()` and `GetCharacterTemplateSetIndex()`. Forever
`BlizzCon2026/Game.lua`, `Glue.lua`, `ReadinessCheck.lua`, `Gamescom2025/Game.lua`
and `BlizzCon2026/Utils.lua` call the Forever-only members with
`Enum.KioskExperience` inputs and fall back on nil (`or DEFAULT`).

## Simulator policy

Registration stays in `src/c_api/kiosk.rs`, Retail and Forever only
(`register_runtime_client_services`). No session input means the offline
inactive gate: every gated method returns 0 values. The two enabling predicates are not gated. The pre-existing backed session
model is preserved: `A_Admin.SetKioskSession({enabled, competitive,
accountName?, password?, realmAddress?})` (see `docs/admin-api/kiosk.md`) still
supplies the `IsEnabled`/`IsCompetitiveModeEnabled` booleans and the three
`GetKioskLoginInfo` strings, and on Forever `A_Admin.SetBlizzCon2026Session`
still supplies `Kiosk.IsSessionActive` independently of event activation. An explicit false result is distinct from no supplied observation (zero results). With `enabled = true` those queries
return one boolean, so the original selected consumers (for example
Retail `PVEFrame.lua` `ToggleLFDParentFrame`, Forever `BlizzCon2026/Utils.lua`
`IsColdSwapEnabled`) keep their behavior.

Unresolved, not invented:

- The native state byte is not modeled. While a supplied session is enabled,
  `IsEnabled`/`IsCompetitiveModeEnabled` return booleans, not the native byte.
- Active `StartSession`, `EnableGodMode`, `RequestHousingReset`,
  `ShutdownSession`, `GetSecondsRemaining`, `IsSessionTimed`,
  `ShouldDeleteAllCharacters`, `GetCharacterTemplateSetIndex`,
  `GetCharacterTemplateSetID`, `GetSessionDuration`, `IsInLobby`, `IsExpired`
  and `IsHousingResetPending` effects are packet sends with UNKNOWN returns.
  The simulator reports an unresolved native outcome for active gated calls and
  does not clear the supplied session; tests do not encode active arity or
  success. Offline they return 0 values and change no state.
- `Enum.KioskExperience` values are not published by this change; the offline
  gate ignores the experience argument.

Legacy profiles and PTR keep their existing surface unchanged: the inert Lua
defaults in `kiosk_namespace_defaults.rs` (profiles other than Retail/Forever)
and no Rust `Kiosk` registration on PTR.

## Tests

`tests/wowless_kiosk.rs`: per-build publication and 0-value inactive returns, including `IsSessionActive` when no session is supplied. `tests/stub_o_navigation.rs` covers the supplied session.
