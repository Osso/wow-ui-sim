# Issue 13 host defaults

For Retail, PTR, and WoW Forever:

- `C_PlayerInteractionManager.IsReplacingUnit()` returns false. User-approved default, not native evidence. Both pinned `PlayerInteractionManagerDocumentation.lua:64-70` declare one boolean result.
- `C_VoiceChat.CanAccessSettings()` initially returns false. VERIFIED against PTR 12.1.7, Retail 12.1.5 and Forever 1.60.1 binaries: it is the AND of voice-service readiness state and starts false (see `native-evidence-12.1.7/C_VoiceChat.CanAccessSettings.md`). Supplied observations still override it. See [voice settings access](voice-settings-access.md).
- **INFERRED (R88dy, R88h42, native evidence pending):** Retail and Forever `UnitPowerDisplayMod(powerType)` read the supplied per-power-type modifier from `A_Admin.SetUnitPowerDisplayMod(powerType, modifier)`; unset types keep the existing 1.0 simulator default. **VERIFIED:** The pinned `UnitDocumentation.lua:2697` (Retail) and `:2786` (Forever) declare a numeric result. Forever's `Blizzard_UnitFrame.toc:77` excludes the active `camelot` game type from the ShardBar consumer. Forever has API-level preservation coverage, not an original-consumer proof.
- `FlashClientIcon(briefly?)` returns no values and has no host effect. User-approved default, not native evidence. Pinned Retail, PTR, and Forever `ClientDocumentation.lua:10-16` declare it. Window attention is intentionally unsupported.
