# Raid locks

`A_Admin.SetCompletedEncounters(rows)` replaces the supplied raid-lock rows. Each row has `mapID`, `difficultyID`, and an ordered `completedEncounterIDs` array. Example:

```lua
A_Admin.SetCompletedEncounters({
    { mapID=100, difficultyID=14, completedEncounterIDs={501, 502} },
    { mapID=100, difficultyID=15, completedEncounterIDs={501} },
})
```

VERIFIED (Forever 1.60.1.70707) R88fb: `C_RaidLocks.IsEncounterComplete(mapID, encounterID, difficultyID?)` scans valid matching-map rows. When `difficultyID` is supplied, it tests the matching map-and-difficulty row. When omitted, it tests only the first valid row for that map, then stops; it does not combine completions across difficulties.

INFERRED (Retail 12.1.5.70688) R88fb: the native loop bypasses the difficulty comparison when the optional argument is omitted. The matched-result continuation is unresolved, so the full Retail result behavior is not proved.

VERIFIED from the pinned `RaidLocksDocumentation.lua:27-40`: `C_RaidLocks.IsEncounterComplete(mapID, encounterID, difficultyID?)` returns a non-nil boolean, and `difficultyID` is optional. The simulator returns `true` only when the selected row contains `encounterID`; unmatched rows or IDs return `false`.

INFERRED (simulator behavior): `RequestRaidInfo()` queues `UPDATE_INSTANCE_INFO` for a later simulator timer tick. It does not dispatch the event during the function call. All clients use this model (test: `tests/instance_info.rs`).

All clients but Wrath: `A_Admin.SetRaidDifficultyRedirects(rows)` replaces the supplied difficulty redirects read by `C_RaidLocks.GetRedirectedDifficultyID(mapID, difficultyID)`. Each row has `mapID`, `difficultyID` and `redirectedDifficultyID`. A pair without a row returns `difficultyID` (INFERRED; native evidence pending).

All clients: `A_Admin.SetSavedInstances(info)` replaces the saved locks and the saved world bosses, and queues `UPDATE_INSTANCE_INFO`. The stock raid information window reads them with `GetSavedInstanceInfo` and `GetSavedWorldBossInfo`. Only `link` is optional.

```lua
A_Admin.SetSavedInstances({
    instances = {{
        name = "Molten Core", instanceID = 4021, reset = 172800, difficultyID = 4,
        locked = true, extended = false, extendDisabled = false, isRaid = true,
        maxPlayers = 25, mapID = 409, link = "",
        encounters = {{ name = "Lucifron", texture = 0, isKilled = true }},
    }},
    worldBosses = {{ name = "Galleon", id = 1, reset = 86400 }},
})
```
