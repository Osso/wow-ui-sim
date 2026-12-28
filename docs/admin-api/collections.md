# Collections

### Wardrobe set catalog filters

`A_Admin.SetTransmogSetCatalog(rows)` also accepts `isPvp` (boolean) per set. INFERRED (R88h81): the base-set filters are separate from the outfit-set filters; all four start checked. The Wardrobe list and filtered progress counts reflect collected/uncollected and PvE/PvP membership. Filter changes invalidate the original list via `TRANSMOG_COLLECTION_UPDATED`.

`A_Admin.SetTransmogSetCameraIDs(detailsCameraID, transmogCameraID)` supplies the optional ID metadata returned by `C_TransmogSets.GetCameraIDs`. Nil means no supplied ID. This does not implement 3D rendering.

### A_Admin.AddTransmog(appearanceId)

Marks a transmog appearance as collected by the player.

- **appearanceId** `number` -- Appearance ID from the transmog database
- **Affects:** `C_Transmog.GetAppearanceSourceInfo()` -- `isCollected` field returns `true`
- **Example:**
```lua
A_Admin.AddTransmog(12345)
```

### A_Admin.RemoveTransmog(appearanceId)

Marks a transmog appearance as uncollected.

- **appearanceId** `number` -- Appearance ID
- **Affects:** `C_Transmog.GetAppearanceSourceInfo()` -- `isCollected` field returns `false`
- **Example:**
```lua
A_Admin.RemoveTransmog(12345)
```

### A_Admin.AddTransmogAppearance(sourceID, categoryID, itemID)

Adds a collected source row with its supplied category and item identity. The simulator assigns the next visual ID. `C_TransmogCollection.GetLatestAppearance()` reports that visual ID and category. The source ID identifies the row for source icon and item queries. On Retail and Forever, if the source belongs to a set in the supplied transmog set catalog, it also becomes `C_TransmogSets.GetLatestSource()`. A host `TRANSMOG_COLLECTION_SOURCE_ADDED` event also records its source if it belongs to a set. This inferred indicator state is cleared by `C_TransmogSets.ClearLatestSource()` or by replacing the set catalog without that source. With no recent set source, the getter returns `Constants.Transmog.NoTransmogID` (0).

### A_Admin.SetTransmogAvailability(enabled)

Supplies the environment-local transmog availability observation. Published on Retail, PTR and Mists. Forever reads game rule 109 instead: `A_Admin.SetGameRule('TransmogEnabled', enabled)`.

- **enabled** `boolean` -- any other type raises `A_Admin.SetTransmogAvailability: enabled must be a boolean`
- **Affects:** `C_TransmogOutfitInfo.IsTransmogEnabled()` returns this value instead of raising the unsupplied-availability error. See [transmog availability](../specs/transmog-availability.md).
- **Example:**
```lua
A_Admin.SetTransmogAvailability(false)
```

### A_Admin.SetMountCollected(mountId, collected)

Toggles whether a mount is collected.

- **mountId** `number` -- Mount ID from `C_MountJournal`
- **collected** `boolean` -- `true` = collected, `false` = not collected
- **Affects:** `C_MountJournal.GetMountInfoByID(mountId)` -- `isCollected` field. A mount without a row in the mount journal raises an error: `GetMountInfoByID` returns nothing for it. On Forever the stored row then sends the no-payload `MOUNT_JOURNAL_USABILITY_CHANGED` so the open Mount Journal recounts and restyles rows. VERIFIED event shape (R88h268); which event a native ownership transition emits and equal-write policy are INFERRED/UNKNOWN.
- **Example:**
```lua
A_Admin.SetMountCollected(363, true)    -- Invincible
```

### A_Admin.SetPetCollected(petId, collected)

Toggles whether a battle pet is collected.

- **petId** `number` -- Pet species ID
- **collected** `boolean`
- **Affects:** `C_PetJournal.GetNumCollectedInfo(petId)`. A species without a row in the pet journal raises an error. On Forever the stored row then sends the no-payload `PET_JOURNAL_LIST_UPDATE` so the open Pet Journal recounts and restyles rows and the current card. VERIFIED event shape (R88h268); native emission (list event, companion event, or both) stays UNKNOWN.
- **Example:**
```lua
A_Admin.SetPetCollected(39, true)       -- Mechanical Squirrel
```

### A_Admin.SetToyCollected(toyId, collected)

Toggles whether a toy is in the toy box.

- **toyId** `number` -- Item ID for the toy
- **collected** `boolean`
- **Affects:** `PlayerHasToy(toyId)`. An item without a toy row gets one, with the name and the icon of the item; an ID that is no item of the client raises an error. Newly collecting a toy sets `C_ToyBoxInfo.NeedsFanfare(toyId)` and the fifth `C_ToyBox.GetToyInfo` result; clearing fanfare preserves ownership. Uncollecting clears fanfare. Repeating collection does not rewrap a toy. On Forever the stored row then sends `TOYS_UPDATED(itemID, new, fanfare)` with fanfare read from the toy record, so the open Toy Box refreshes pages, progress, and buttons. VERIFIED tuple shape (R88h268); the exact unlearn tuple and equal-write policy are INFERRED/UNKNOWN.
- **Example:**
```lua
A_Admin.SetToyCollected(10645, true)    -- Gnomish Death Ray
```

### A_Admin.SetCampsiteCollected(campsiteId, collected)

Toggles whether a campsite (warband scene) is collected.

- **campsiteId** `number` -- Warband scene ID from `C_WarbandScene`
- **collected** `boolean`
- **Affects:** `C_WarbandScene.HasWarbandScene(campsiteId)`
- **Example:**
```lua
A_Admin.SetCampsiteCollected(3, true)
```

### A_Admin.CollectCampsite(campsiteId)

Marks a campsite as collected.

- **campsiteId** `number` -- Warband scene ID from `C_WarbandScene`
- **Affects:** `C_WarbandScene.HasWarbandScene(campsiteId)`
- **Example:**
```lua
A_Admin.CollectCampsite(3)
```

### A_Admin.UncollectCampsite(campsiteId)

Marks a campsite as uncollected.

- **campsiteId** `number` -- Warband scene ID from `C_WarbandScene`
- **Affects:** `C_WarbandScene.HasWarbandScene(campsiteId)`
- **Example:**
```lua
A_Admin.UncollectCampsite(3)
```

### A_Admin.SetAchievementEarned(achieveId, earned)

Toggles whether an achievement has been earned.

- **achieveId** `number` -- Achievement ID
- **earned** `boolean`
- **Affects:** `GetAchievementInfo(achieveId)` -- `completed` field. On Forever an earn (`earned=true`) then sends `ACHIEVEMENT_EARNED(id)` so the Camelot Legacy Challenges page refreshes realized challenge cards; an uneearn sends no event. VERIFIED consumer path (R88h268); native setter emission and equal-write policy stay UNKNOWN. `EarnAchievement` keeps its existing newly-earned-only queue on every profile.
- **Example:**
```lua
A_Admin.SetAchievementEarned(2144, true)    -- "What a Long, Strange Trip It's Been"
```

## SetPetReleaseAllowed

Retail: `A_Admin.SetPetReleaseAllowed(petGUID, allowed)` supplies release eligibility for a known pet. INFERRED (R88h116): an owned row without a positive observation is not releaseable; unknown or unowned rows return false. VERIFIED the Retail Collections Mainline TOC:16 loads `Shared/Blizzard_PetCollection.xml`, whose script checks `PetCanBeReleased(petID)` at line 940 to include the release entry. Its separate slot/battle/journal checks control enablement. The pinned generated documentation does not declare this member; the consumer establishes the call shape. This setter does not release a pet or emit an event.
