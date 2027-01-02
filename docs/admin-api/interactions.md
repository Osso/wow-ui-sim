# Interactions

### A_Admin.SetSystemVisible(system, visible)

Shows or hides an `Enum.UISystemType` system for `C_SystemVisibilityManager.IsSystemVisible` and sends `SYSTEM_VISIBILITY_CHANGED`. Retail, PTR and Forever only. In the client, spell effects do this.

### A_Admin.SetItemLocationInputs(inventoryCount, inventoryModeActive, availableEquipmentSlots)

Supplies Retail ItemLocation bounds. `inventoryCount` is a signed integer or nil, `inventoryModeActive` is a Boolean or nil, and `availableEquipmentSlots` is an array of signed equipment-slot integers. Missing values remain unknown and reject locations that require them.

### A_Admin.SetItemInteractionScenario(interactionType, acceptedItemIDs, selectionID, recordID, descriptorJSON?)

Supplies a Retail item-interaction scenario. `interactionType` and `selectionID` are signed integers; `recordID` and every `acceptedItemIDs` entry are unsigned integers. The setter replaces the current interaction record, explicit pending-item acceptance observations, and bookkeeping IDs. Optional `descriptorJSON` supplies the `GetItemInteractionInfo` fields (for example `titleText`, `buttonText`, `description`, `textureKit`, and `flags`). Omitted fields retain the empty scenario values. **INFERRED R88h128:** the original conversion filter (`ItemUtil.lua:124`) and pending-item acceptance read the same supplied item IDs. Native eligibility and NPC descriptions are UNKNOWN.

### A_Admin.SetChromieTimeCampaigns(campaigns)

Replaces the supplied Chromie Time campaign list. Each record requires `id`, `name`, `description`, `mapAtlas`, `previewAtlas`, `completed`, `alreadyOn`, `recommended`, and `sortPriority` (R88h129, `ChromieTimeUIDocumentation.lua:54–66`). The local selection updates `alreadyOn` for a selectable record when the host marks the player eligible. This behavior is INFERRED. No native campaign catalog, quest, or world transition is implied.

### A_Admin.SetPossessActionSlot(slot, texture, spellID, enabled)

Supplies one of the two possess bar slots that `GetPossessInfo` reads, on all clients. On Mists, Era, Anniversary and Wrath the possess bar reads the new data immediately.

### A_Admin.SetPossessBarVisible(visible)

Sets the value of `IsPossessBarVisible`. On Mists, Era, Anniversary, Wrath and WoW Forever a change also sends the event on which the stock possess bar updates.

### A_Admin.SetPossessionObject(object)

Sets or clears the Retail possession object. The object requires unsigned `identityFirst` and `identitySecond` plus a `candidates` array. Each candidate supplies `spellID`, `tested`, `effects`, `identityTypePresent`, `comparedIdentityFirst`, `comparedIdentitySecond`, and optional `classificationField`. These are host observations, not native object or effect catalogs.

### A_Admin.SetPossessionSpellID(spellID)

Writes the shared Retail possession spell ID and requests `UPDATE_POSSESS_BAR` only when the value changes.

### A_Admin.UpdatePossessionPlayer(identityFirst, identitySecond)

Runs the Retail local possession rescan for the supplied unsigned identity pair. Exact object resolution and candidate ownership remain simulator projections.

These simulator-only helpers drive player-interaction state and its normal manager events. They do not simulate server responses.

## Guild rename (Retail and WoW Forever)

```lua
A_Admin.OpenGuildRename()
```

This activates `Enum.PlayerInteractionType.GuildRename` and fires `PLAYER_INTERACTION_MANAGER_FRAME_SHOW`. The Blizzard PlayerInteractionFrameManager then opens the registered GuildRename frame. Deliver server results separately with `GUILD_RENAME_STATUS_UPDATE` when a test needs them.

## Mailbox

- `A_Admin.OpenMailbox()` activates `MailInfo` and fires the profile's mailbox-open event.
- `A_Admin.CloseMailbox()` clears `MailInfo` and fires the matching close event when the interaction was active.

## World map interaction (Retail and WoW Forever)

```lua
A_Admin.OpenWorldMapInteraction()
```

This activates `Enum.PlayerInteractionType.WorldMap` (the map-table NPC interaction) and fires `PLAYER_INTERACTION_MANAGER_FRAME_SHOW`. The original registration (`WorldMapFrame.lua:1-7`) has a no-op show function, so the map itself still opens through `OpenWorldMap` or `ToggleWorldMap`. Closing the world map runs `C_Map.CloseWorldMapInteraction()`, which ends the interaction and fires `PLAYER_INTERACTION_MANAGER_FRAME_HIDE`.

## Player requests

Implementation: `src/lua_api/globals/real/player_requests.rs`. Wrath has only the
trade part. `InitiateRolePoll()` returns true and fires
`ROLE_POLL_BEGIN(playerName)` for a grouped leader or assistant; otherwise it
returns false.

### A_Admin.RequestTrade(requesterName)

Stores an incoming trade request and fires `TRADE_REQUEST(requesterName)`, which
opens the `TRADE` popup. `BeginTrade()` opens the trade with the requester and
fires `TRADE_SHOW`; `CancelTrade()` declines the request.

### A_Admin.SetPlayerRoleOptions(tank, healer, damage)

Supplies three booleans for the player, in the order returned by
`UnitGetAvailableRoles`. Without this input each role is available.

`AreClassRolesSoftSuggestions` is true only when the premade group finder style
is Vanilla (2). On Forever this is game rule 93, which starts with 2;
`A_Admin.SetPremadeGroupFinderStyle` supplies it on each client. Forever's role
poll then permits an unavailable role without the recommended mark. Retail's
role poll enforces availability.

### A_Admin.SetPendingObliterateItem(itemID, itemLink)

Supplies the observed Retail Obliterum Forge pending item and notifies its original UI. Pass nil to clear. The ID and link are supplied, not derived from an inferred eligibility rule. Cursor transfer and destruction are not modeled (R88h129, native behavior UNKNOWN).

### A_Admin.SetRuneforgeAvailability(json)

Supplies Retail Runeforge currency IDs, modifier item IDs, and item classification. The JSON has optional arrays `currencies`, `modifierItems`, `baseItems`, `legendaryItems`, and `maxLevelItems`. No unsupplied item is classified as eligible. Native eligibility/cost and crafting are UNKNOWN (R88h129).

### A_Admin.SetValidInspectTalentData(unit, specID[, purchasesJson])

INFERRED: Supplies the Retail inspect reply for the unit identity. `purchasesJson` maps node IDs to records such as `{"93010":{"entryID":102623,"rank":1}}`. If omitted, the tree has no supplied purchases. Pass nil to clear the reply and its purchases. A new inspect request also clears both; a request for the player gives the own specialization and talents. Dispatch `INSPECT_READY` separately to update the original frame. Native validity and reply timing are UNKNOWN (R88h129, R88h157).

### A_Admin.SetSoulbindView(json)

Supplies the Retail read-only Soulbind viewer snapshot (R88h129): `activeId`, `trees` keyed by soulbind ID with `editable` and authored `nodes`, `specAssignments` keyed by soulbind ID with spec ID arrays, `canModify`, `activatableIds`, `pendingSoulbindIds`, and `conduitCollectionCount`. Node records use `ID`, `row`, `column`, `spellID`, `icon`, `state`, `conduitID`, `conduitRank`, and `parentNodeIDs`. This is INFERRED view state; no activation, conduit collection contents, editing or model-scene content is implied.
