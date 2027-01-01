# Zone & Instance

### A_Admin.SetGameTime(hour, minute)

Sets the shared game clock. Hour must be an integer from 0 to 23; minute must be an integer from 0 to 59. `A_Admin.SetGameTime(nil)` clears the clock to unknown. Invalid inputs raise an error. `GetGameTime()` and, where available, `GetLocalGameTime()` return the supplied time, or `-1, -1` when unknown.

### A_Admin.SetZone(areaId) / A_Admin.SetZone(name, zoneId)

Sets the current zone. An `AreaTable` ID alone takes the name from the client data; the ID of a subzone also sets its parent zone and the subzone. A name with an ID is used as it is and clears the subzone. An unknown area ID raises an error.

- **areaId** `number` -- `AreaTable` ID (e.g., `1637`)
- **name** `string` -- Zone name (e.g., `"Orgrimmar"`, `"Stormwind City"`)
- **zoneId** `number` -- Zone area ID
- **Affects:** `GetZoneText()`, `GetCurrentMapAreaID()`
- **Fires:** `ZONE_CHANGED_NEW_AREA` synchronously after the new zone state is stored.
- **Example:**
```lua
A_Admin.SetZone(1637)
print(GetZoneText())    -- "Orgrimmar"
A_Admin.SetZone("My Zone", 1637)
print(GetZoneText())    -- "My Zone"
```

### A_Admin.SetPlayerMap(uiMapID)

Sets the map of the player.

- **uiMapID** `number` -- UiMap ID
- **Affects:** `C_Map.GetBestMapForUnit("player")`
- **Fires:** nothing
- **Example:**
```lua
A_Admin.SetPlayerMap(84)
print(C_Map.GetBestMapForUnit("player"))    -- 84
```

### A_Admin.SetSubZone(areaId) / A_Admin.SetSubZone(name)

Sets the current sub-zone (interior area within a zone). An `AreaTable` ID takes the name and the parent zone from the client data. A name keeps the zone.

- **areaId** `number` -- `AreaTable` ID (e.g., `87` for Goldshire in Elwynn Forest)
- **name** `string` -- Sub-zone name (e.g., `"The Valley of Strength"`)
- **Affects:** `GetSubZoneText()`; with an ID also `GetZoneText()`
- **Fires:** `ZONE_CHANGED`, or `ZONE_CHANGED_NEW_AREA` when an ID changes the zone, synchronously after the new sub-zone state is stored. The original Minimap listener refreshes its persistent caption; no manual event dispatch is needed.
- **Example:**
```lua
A_Admin.SetSubZone("The Valley of Strength")
print(GetSubZoneText())     -- "The Valley of Strength"
```

### A_Admin.SetZonePVP(pvpType?, isSubZonePvP?, factionName?)

Supplies the three results of `C_PvP.GetZonePVPInfo()` (on Wrath the global `GetZonePVPInfo()`). Omitted or empty territory type defaults to `contested`; omitted subzone flag defaults to `false`; omitted or empty faction name clears the faction.

On Forever, each replacement synchronously sends `ZONE_CHANGED` after storing all three results, so the original minimap caption and its open territory tooltip update without changing the zone name or map. INFERRED (audit 52); the native event selection and equal-write policy are UNKNOWN.

The type `arena` makes the player and the group free for all (`UnitIsPVPFreeForAll`); a change of this flag sends `UNIT_FACTION` for each of them.

### A_Admin.SetInstanceInfo(name, instanceType, difficulty, maxPlayers, lfgDungeonID?, isDynamic?)

INFERRED: On PTR, `GetDungeonDifficultyID()` reads the selected difficulty if present, otherwise the current instance difficulty. It returns `1` if that value is not positive. See `tests/ptr_startup_color_difficulty.rs`.

Configures the current instance information and sets `in_instance` to true.

- **name** `string` -- Instance name (e.g., `"Blackrock Depths"`)
- **instanceType** `string` -- Instance category: `"none"`, `"party"`, `"raid"`, `"pvp"`, `"arena"`, `"scenario"`
- **difficulty** `number` -- Difficulty ID (e.g., `1` = Normal, `2` = Heroic, `14` = Normal Raid)
- **maxPlayers** `number` -- Maximum group size for this instance
- **lfgDungeonID** `number?` -- Current LFG dungeon ID; omitted or nil clears the previous ID. Stored without catalog validation or inference from other inputs.
- **isDynamic** `boolean?` -- Dynamic-instance state returned in `GetInstanceInfo()` result seven. Omitted or nil sets it to false.
- **Affects:** `GetInstanceInfo()` -- result seven reports `isDynamic`; result ten is the supplied LFG ID or nil. `IsInLFGDungeon()` reports active instance with any supplied ID. `C_LFGInfo.IsInLFGFollowerDungeon()` reports active instance with a known follower-classified ID; unknown/missing/non-follower IDs return false.
- **Example:**
```lua
A_Admin.SetInstanceInfo("Blackrock Depths", "party", 1, 5)
local name, itype, diff, diffName, max = GetInstanceInfo()
-- name="Blackrock Depths", itype="party", max=5
```

### A_Admin.SetInInstance(inInstance)

Toggles the IsInInstance() return value without clearing the current LFG dungeon ID.

- **inInstance** `boolean`
- **Affects:** `IsInInstance()`, `IsInLFGDungeon()`, `C_LFGInfo.IsInLFGFollowerDungeon()`; outside-instance membership is false even with a retained LFG ID.
- **Example:**
```lua
A_Admin.SetInInstance(true)
local isInstance, instanceType = IsInInstance()
-- isInstance=true
```

### A_Admin.SetOnDigSite(onDigSite)

Sets whether the player stands on an archaeology dig site. The start state is false.

- **onDigSite** `boolean` -- New state
- **Affects:** `CanScanResearchSite()`
- **Fires:** nothing
