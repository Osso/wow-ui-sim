# Talebound input (A_Admin, PTR)

Contract: [talebound.md](../specs/talebound.md).

The values of the experience bar, the stats and the visual kits are visible only in WoW Hack.

- `A_Admin.SetGameModeExperience(level, xp, maxXP)` supplies the experience bar and sends `GAME_MODE_EXP_BAR_DATA_UPDATED`.
- `A_Admin.SetActiveTale(active)` starts or ends a run, without progress.
- `A_Admin.AddTaleProgress(questID, description, completed)` adds a line to the run.
- `A_Admin.SetWoWHackStatPoints(spellID, points)` supplies one stat.
- `A_Admin.SetWoWHackVisualKits({spellVisualKitID, ...})` supplies the visual kits of the auras.
- `A_Admin.SetMeleeHitChanceTaken(percent)` supplies `GetMeleeHitChanceTakenModifier()`.
