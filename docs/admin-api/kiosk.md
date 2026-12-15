# Kiosk session input (A_Admin)

`A_Admin.SetKioskSession(session)` supplies kiosk-session state to Retail and WoW Forever scenarios. This is a simulator-only setter. **VERIFIED (W11, cleanroom-answer-3; Retail 70688 / Forever 70707):** no supplied session means the kiosk gate is inactive, so every gated `Kiosk` method — including `IsEnabled` and `IsCompetitiveModeEnabled` — returns 0 values, and `Kiosk.GetKioskLoginInfo()` returns no values. Gated methods publish exactly per build (Retail: `GetCharacterTemplateSetIndex`; Forever: `GetCharacterTemplateSetID`, `GetSessionDuration`, `GetSecondsRemaining`, `IsSessionTimed`, `IsSessionActive`, `ShouldDeleteAllCharacters`); see `docs/specs/kiosk-session.md`.

```lua
A_Admin.SetKioskSession({
    enabled = true,
    competitive = false,
    accountName = "account",
    password = "password",
    realmAddress = "realm",
})
```

- `enabled` and `competitive` are required Booleans. While `enabled` is true they supply one boolean each from `Kiosk.IsEnabled()` and `Kiosk.IsCompetitiveModeEnabled()`; while false both queries return 0 values (the W11 inactive gate). The native state byte (0 lobby, 1 session-active, 2 expired) is not modeled.
- `accountName`, `password`, and `realmAddress` are optional strings. Supply all three or omit all three. When supplied, `Kiosk.GetKioskLoginInfo()` returns the three values in that order.
- Each call replaces the current kiosk-session input. `enabled = false` does not imply that other session fields are absent.

**INFERRED (R88fd (native evidence pending)):** These defaults and supplied-field rules describe simulator scenarios. Native kiosk-session creation and credential behavior are not modeled.

## Forever BlizzCon experience

`A_Admin.SetBlizzCon2026Session(active, experience, coldSwapEnabled, sessionActive)` supplies four independent observations. The experience must be `Enum.Bc26Experience.Skyborne` or `Enum.Bc26Experience.Dungeon` (70707 `BlizzCon2026Documentation.lua:75–85`). The first two values are returned by the matching `C_BlizzCon2026` queries declared at lines 11–37. The cold-swap query returns true only when both the event and the feature are active (VERIFIED R88h189). `Kiosk.IsSessionActive` returns the last value, as required by the original selected `BlizzCon2026/Utils.lua:18–25`.

INFERRED: a fresh session is inactive and does not allow cold swap; the fallback experience is Skyborne. Native session-start and feature enablement policy are UNKNOWN.
