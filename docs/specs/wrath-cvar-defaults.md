# Wrath CVar defaults

The 12340 vendor code reads CVars that the shared simulator table does not have. A missing CVar gives nil, and the options panels then set the related Lua setting to nil.

## What it must do

- [ ] Each CVar in `WRATH_VENDOR_CVAR_DEFAULTS` (`crates/sim-base/src/cvars.rs`) has its default on Wrath only.
- [ ] After startup the Lua settings of the options panels have their default values.
- [ ] The CVar `breakUpLargeNumbers` and the function `BreakUpLargeNumbers` do not exist (INFERRED: patch 6.0.2 added the function, `data/project/patch-api/sources/6.0.2-wikitext-register.json`, and no 12340 file of the client uses either). [Amounts](tooltip-item-use-line.md#amounts) have plain digits, also when an addon registers a CVar with this name.
- [ ] `enableCombatText` "1" loads `Blizzard_CombatText` at startup without Lua errors. `CombatTextSetActiveUnit(unit)` stores the unit that the add-on selects (`Blizzard_CombatText.lua:114,120,537`).

## Sources

All values are INFERRED for 12340. No native client was read.

1. The "WotLK CVars" list with defaults, posted for build 12340 (`https://forum.warmane.com/showthread.php?t=454302`). It was read as search extracts; the page is not public now. It is the source of all values that are not named below.
2. The 3.3.2 `cvarlist` output in the WoWWiki archive (`Console_variables/Complete_list`): `mapQuestDifficulty`, `OutboundChatVolume`, `Sound_EnableHardware`, `Sound_EnableSoftwareHRTF`, `talentFrameShown`, `useEnglishAudio`, `windowResizeLock`. These are values of one client and can differ from the coded default.
3. `targetStatusText` "0": a later default list (Warlords) and the same value of the player, pet and party settings.

Conflicts:

- `questFadingDisable` is "0", the vendor default (`InterfaceOptionsFrame.lua:315`). Source 1 gives 1. The vendor table and source 1 agree for the other 20 settings that both have.
- `fctLowManaHealth` is "1" and `autoRangedCombat` is "1" (source 1). Source 2 gives 0 for both; the vendor default of `fctLowManaHealth` is "1" (`InterfaceOptionsFrame.lua:325`).

## Known gaps

- [ ] `gxWindow` and `gxFixLag` have no default: source 1 marks both as unknown.
- [ ] `lfgDebug` has no source. Its only reader treats nil as off (`LFGFrame.lua:10`).
- [ ] The Mac CVars (`iTunes*`, `MovieRecording*`) have no Wrath source.

## Tests asserting this spec

- `tests/wrath_vendor_cvars.rs`
