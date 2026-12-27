# Loot Journal item-set scenarios

`A_Admin.SetLootJournalItemSets` supplies the item-set catalog returned by the modeled `C_LootJournal` queries on Retail and WoWForever. These are simulator scenario inputs, not claims about the native catalog. Generated item-set data has names and item membership, but not the class/spec fields needed by the Loot Journal filter.

```lua
A_Admin.SetLootJournalItemSets({
    {
        setID = 501,
        name = "Example set",
        itemLevel = 620,
        classID = 2,
        specID = 70,
        items = {
            { itemID = 41001, icon = 91001, slot = 1, invType = 13 },
        },
    },
})
```

Each call replaces the full supplied catalog. Every set needs `setID`, `name`, `itemLevel`, and an `items` array. `classID` and `specID` are optional. Each item needs `itemID`, `icon`, `slot`, and `invType`.

`C_LootJournal.GetItemSets(classID, specID)` returns the supplied sets according to the [item-set filter contract](../specs/loot-journal-item-set-filters.md). `C_LootJournal.GetItemSetItems(setID)` returns that set's items as `itemID`, `icon`, and `invType` records. An unknown set ID returns an empty array. The `slot` input is retained in scenario state but is not part of the native query result shape.

## Group loot roll scenarios

`A_Admin.StartLootRoll(rollID, durationMs, name, texture, quality, itemLevel, itemLink, options)`
accepts a file ID or texture path. A nil name is distinct from an empty string; a nil or zero file ID has no texture.
The [roll event](../specs/group-loot-roll-deadline.md) fires synchronously after storage. Its third argument is always `nil`; the admin call accepts no loot handle.

Supply the modern roll eligibility fields in the optional final table:

```lua
A_Admin.StartLootRoll(71, 60000, "Example roll", 134400, 2, 0, "", {
    count = 2, bindOnPickup = false,
    canNeed = false, canGreed = true, canDisenchant = false,
    reasonNeed = 2, deSkillRequired = -1, canTransmog = false,
})
```

On Mists, Era and Anniversary each roll also adds a row to the [loot history](../specs/classic-loot-history.md). `A_Admin.EndLootRoll(rollID, results)` ends the roll with optional results; the player indexes are those of the open roll:

```lua
A_Admin.EndLootRoll(71, {
    winner = 2,
    players = { [1] = { roll = 12 }, [2] = { rollType = 1, roll = 87 } },
})
```

These values are scenario inputs, not a native item or currency catalog. Reason fields (`reasonNeed`, `reasonGreed`, `reasonDisenchant`) remain nil when omitted; the source of live native reason codes is **UNKNOWN**. The host supplies `deSkillRequired` and `canTransmog`; existing scenarios default to zero and false. **VERIFIED** (Retail 70688 and Forever 70707): results 12 and 13 are disenchant skill requirement and Transmog availability. The Mainline row reads the latter to select the visible roll button. The legacy profiles retain their existing ten-value projection.
