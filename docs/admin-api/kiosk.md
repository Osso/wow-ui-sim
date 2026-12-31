# Kiosk session input (A_Admin)

`A_Admin.SetKioskSession(session)` supplies kiosk-session state to Retail, PTR and WoW Forever scenarios. This is a simulator-only setter. **INFERRED (R88fd (native evidence pending)):** no supplied session means kiosk mode and competitive mode are disabled, and `Kiosk.GetKioskLoginInfo()` returns no values.

```lua
A_Admin.SetKioskSession({
    enabled = true,
    competitive = false,
    accountName = "account",
    password = "password",
    realmAddress = "realm",
})
```

- `enabled` and `competitive` are required Booleans. They supply `Kiosk.IsEnabled()` and `Kiosk.IsCompetitiveModeEnabled()`.
- `accountName`, `password`, and `realmAddress` are optional strings. Supply all three or omit all three. When supplied, `Kiosk.GetKioskLoginInfo()` returns the three values in that order.
- Each call replaces the current kiosk-session input. `enabled = false` does not imply that other session fields are absent.

**INFERRED (R88fd (native evidence pending)):** These defaults and supplied-field rules describe simulator scenarios. Native kiosk-session creation and credential behavior are not modeled. With `enabled = true` on Forever, active gated methods follow the [kiosk session spec](../specs/kiosk-session.md): `StartSession`, `RequestHousingReset` and `ShutdownSession` return 0 values, mode queries return booleans, and `GetSecondsRemaining` returns remaining seconds. Other active returns are UNKNOWN; `EnableGodMode` is an INFERRED no-op returning 0 values. Retail has no native active reconstruction: active behavior is UNKNOWN and the simulator keeps the prior 0-value preservation.

## Forever BlizzCon experience

`A_Admin.SetBlizzCon2026Session(active, experience, coldSwapEnabled, sessionActive)` supplies four independent observations. The experience must be `Enum.Bc26Experience.Skyborne` or `Enum.Bc26Experience.Dungeon` (70707 `BlizzCon2026Documentation.lua:75–85`). The first two values are returned by the matching `C_BlizzCon2026` queries declared at lines 11–37. The cold-swap query returns true only when both the event and the feature are active (VERIFIED R88h189). `Kiosk.IsSessionActive` returns the last value, as required by the original selected `BlizzCon2026/Utils.lua:18–25`.

INFERRED: a fresh session is inactive and does not allow cold swap; the fallback experience is Skyborne. Native session-start and feature enablement policy are UNKNOWN.
