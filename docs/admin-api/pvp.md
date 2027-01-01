# PvP

### `A_Admin.SetBattlefieldQueue(index, queued)`

Replaces the supplied battlefield queue. On Forever this sends `UPDATE_BATTLEFIELD_STATUS(index)` synchronously after the write, so the stock queue indicator and hover can read the new queue. The event number payload is VERIFIED in R88h257 (`PvpInfoDocumentation.lua:1545–1553`); the host emission and order are INFERRED. Native activation/deactivation timing and equal-write suppression are UNKNOWN.

### `A_Admin.SetBattlefieldWinner(winner)`

All clients except Wrath: supplies a completed battlefield's winning-team identifier. Pass nil to clear the outcome. `GetBattlefieldWinner()` returns the supplied integer or nil; winner identifiers and native completion rules are not inferred. The original `BattlegroundChatFilters.lua:173` uses the presence of a winner to distinguish end-of-match chat filtering. The supplied-state behavior is INFERRED; the unsupplied state is nil.

### `A_Admin.SetBattlefieldScoreboard(json)`

All clients except Wrath: replaces the scores of the battleground or arena. `stage` is the match state (0 = none, 3 = running, 5 = finished), `teams` has the Horde and then the Alliance, `statColumns` and the `stats` of a player connect through `pvpStatID`. The classic clients also read `rank` of a player (5 is the first rank of the ladder) and `icon` of a column; the window adds the faction index to that path. On Mists the stock window divides `honorGained` by 100.

### `A_Admin.SetBattlefieldActiveQueue(index, name, remainingMs)` and `A_Admin.SetArenaSurrenderAllowed(allowed)`

All clients except Wrath: put the player into the battleground of this queue slot, and permit the surrender of an arena.

### A_Admin.SetPvpTalentTooltipRecord(talentID, spellID, overridesSpellID, levelRequired, categoryPositionMask)

Replaces one Retail tooltip catalog row with validated simulator input. IDs and level are signed 32-bit integers where documented by the producer; spell IDs and the category mask are unsigned. This setter does not invent eligibility, grant, or inspect outcomes.

### A_Admin.SetPvpTalentTooltipResolution(spellID, resolvedSpellID)

Sets or clears one Retail PvP tooltip spell-resolution override. Both IDs are unsigned 32-bit integers; nil clears the override. An absent override preserves the original spell ID.

### A_Admin.SetPvPEnabled(enabled)

Supplies the PvP choice and the PvP flag of the player.

- **enabled** `boolean`
- **Affects:** `UnitIsPVP("player")`, `GetPVPDesired()`
- **Fires:** `UPDATE_FACTION` (Forever)

Forever (INFERRED, R88h264): this host setter supplies both the existing desired observation and a separate actual player flag. The stock Camelot player badge reads the actual flag; after an actual transition the host also sends `UNIT_FACTION("player")`. This does not model PvP requests, server acceptance, timer transitions, or native notification order.
- **Example:**
```lua
A_Admin.SetPvPEnabled(true)
print(UnitIsPVP("player"))  -- true
```

### A_Admin.SetHonorReward(level, name, badgeFileDataID, achievementRewardedID)

Supplies a reward milestone for a positive honor level. Pass nil for `name` to remove the milestone. INFERRED (R88h80): `C_PvP.GetNextHonorLevelForReward` selects the next supplied milestone above the queried level, or nil after the last one.

### A_Admin.SetHonorLevel(level)

Sets the player's honor level.

- **level** `number` -- Honor level (1-500)
- **Affects:** `UnitHonorLevel("player")`, which Mists, Era and Anniversary do not have, and `UnitPVPRank("player")`
- **Example:**
```lua
A_Admin.SetHonorLevel(50)
print(UnitHonorLevel("player"))     -- 50
```

### `A_Admin.SetArenaOpponent(unit, exists[, guid, classIndex, specID[, gender]])`

Retail 12.0.5+ and WoW Forever. Supplies or removes one opponent token, `arena1` through `arena5`. When `exists` is true, `guid`, `classIndex`, and `specID` are required. The GUID must be nonempty; class index must identify a known class; spec ID must be an unsigned integer. `gender` is a `UnitSex` value, 2 (male) by default. When false, all detail arguments must be nil. Invalid values raise an error. The default opponent set is empty. The setter fires the arena specialization and opponent update events. `UnitExists`, `UnitGUID`, and `UnitClass` read the supplied state. `GetArenaOpponentSpec` is declared in Retail and Forever `PvpInfoDocumentation.lua:188`. `GetNumArenaOpponents` and `GetNumArenaOpponentSpecs` are not declared in those files; CompactArenaFrame calls them at `CompactArenaFrame.lua:23-35`.

INFERRED R88g9 (native evidence pending): supplied opponent records represent the host arena roster; `specID = 0` means no known specialization; the two count globals return counts derived from the supplied roster.

### `A_Admin.SetArenaCrowdControl(unit, spellID[, startTime, duration])`

Retail 12.0.5+ and WoW Forever. Supplies the arena crowd-control removal spell for the unit's GUID and its cooldown window in `GetTime` seconds. Spell ID, start time and duration must be nonnegative; timing values must be finite. Invalid inputs and unknown units raise an error. For `arena1` through `arena5`, the setter fires `ARENA_CROWD_CONTROL_SPELL_UPDATE(unit, spellID)` so the CompactArenaFrame updates its icon and cooldown. `C_PvP.GetArenaCrowdControlInfo(unit)` returns `spellID, startTime * 1000, duration * 1000` (`0, 0` outside the window); `C_PvP.GetArenaCrowdControlDuration(unit)` reads the same window; `C_PvP.RequestCrowdControlSpell(unit)` fires the synchronous update event. A spell ID of 0 clears the unit.

INFERRED R88g9 (native evidence pending): a unit without a supplied spell makes `GetArenaCrowdControlInfo` return nothing and `RequestCrowdControlSpell` fire nothing.
