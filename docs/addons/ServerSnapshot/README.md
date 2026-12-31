# ServerSnapshot

ServerSnapshot is a small World of Warcraft addon that records character UI state into `SavedVariables`. The main target is state that wow-ui-sim cannot reliably recover from static WTF files alone: action bar slot contents, carried bag contents, addon enable state as exposed by the live AddOn List APIs, and keybindings.

## Install

From the repository root, install into an existing client AddOns directory:

```text
./docs/addons/ServerSnapshot/deploy.sh "/syncthing/World of Warcraft/_retail_/Interface/AddOns"
```

The Python 3 deployment entry point updates only `ServerSnapshot.lua` and `ServerSnapshot.toc` inside `ServerSnapshot/`; it does not modify SavedVariables or other addons.

## Use

Log into the character whose data you want to capture. The addon snapshots automatically on login, entering the world, coalesced bag updates, bag-container changes, and action bar, spell, talent, macro, equipment set, Edit Mode, keybinding, and specialization changes. It also snapshots on logout and when the AddOn List OK path is available.

Slash commands:

```text
/serversnapshot
/ssnap
```

Both commands take a fresh snapshot and print the character key plus action slot count. Use `/reload` or logout after a capture so WoW flushes `ServerSnapshotDB` to disk.

## Saved Data

WoW writes the database at logout or `/reload`:

```text
World of Warcraft/_retail_/WTF/Account/<ACCOUNT>/SavedVariables/ServerSnapshot.lua
```

The global table is:

```lua
ServerSnapshotDB
```

Snapshots are stored by character key:

```lua
ServerSnapshotDB.characters["Realm/Character"]
```

Each snapshot includes metadata, action bar slot contents, carried bags when ready, addon enable states, sampled keybinding state, spellbook data when available, macros when available, talent/loadout details where Blizzard exposes a public API, and the active EditMode layout.

### Carried bags

`snapshot.bags` captures backpack container 0 and equipped bag containers 1 through `NUM_TOTAL_EQUIPPED_BAG_SLOTS` (including reagent bag 5), or through `NUM_BAG_SLOTS` on the Classic clients, which do not define the first name:

```lua
bags = {
    maxBagID = 5,
    containers = {
        [0] = { numSlots = 16, family = 0, items = { [1] = { itemID = 100, stackCount = 4, hyperlink = "item:100" } } },
        [1] = { numSlots = 2, family = 8, name = "Herb Bag", inventorySlot = 20, itemID = 500, hyperlink = "item:500", items = {} },
        [2] = { numSlots = 0, family = 0, inventorySlot = 21, items = {} },
        [3] = { numSlots = 0, family = 0, inventorySlot = 22, items = {} },
        [4] = { numSlots = 0, family = 0, inventorySlot = 23, items = {} },
        [5] = { numSlots = 36, family = 1024, inventorySlot = 24, items = {} },
    },
}
```

`numSlots` and the complete container range identify empty bags and slots; missing `items[slot]` means an empty slot. `family` is the second result of `C_Container.GetContainerNumFreeSlots`. `inventorySlot` comes from `C_Container.ContainerIDToInventoryID` for equipped bags only; bag name, equipped item ID/link, and occupied slot hyperlink are optional. Bank containers are not captured. Capture omits the entire `bags` domain if required modern `C_Container` functions or container-to-inventory mapping are unavailable, any container/slot read fails, or backpack size is zero (not ready). It does not reuse previous bags: absent `snapshot.bags` means *not captured*, not an authoritative empty bag set. A populated domain replaces carried bag state on import.

### Action slots, macros and equipment sets

`snapshot.actionBars.slots[slot]` has the values of `GetActionInfo` and, by kind, a `toy`, `mount`, `pet` or `flyout` table with the data of that object. `snapshot.macros.entries` has account and character macros by index. `snapshot.equipmentSets` has ID, name, icon, specialization, item IDs and ignored slots of each set.

### EditMode layout

`snapshot.editMode` records the live client's EditMode state:

```lua
editMode = {
    activeLayoutName = "Ultrawide",   -- EditModeManagerFrame:GetActiveLayoutInfo().layoutName
    activeLayout = 3,                 -- C_EditMode.GetLayouts().activeLayout; it counts the presets
    layoutNames = { "Ultrawide" },    -- the saved layouts, without the presets
    layouts = { ... },                -- C_EditMode.GetLayouts().layouts
    accountSettings = { ... },        -- C_EditMode.GetAccountSettings()
}
```

The addon refreshes this on `EDIT_MODE_LAYOUTS_UPDATED`, so the capture has the layout that you selected last.

## wow-ui-sim Import

When wow-ui-sim starts with SavedVariables enabled, it looks for:

```text
WTF/Account/<ACCOUNT>/SavedVariables/ServerSnapshot.lua
```

If present, the simulator loads `ServerSnapshotDB`, picks `lastCharacterKey` when available, and falls back to the newest captured character snapshot.

Before third-party addon loading, wow-ui-sim uses the captured `addons.entries[*].enabled` values as an enable-state overlay. This is more reliable than trying to infer the AddOn List UI state from `AddOns.txt` alone.

Before Blizzard addons load, wow-ui-sim applies captured keybindings, macros and equipment sets, clears the action slots and fills them from the capture. An object that neither the simulator nor the capture knows leaves its slot empty; the log names the slot.

A present `bags` domain replaces carried capacities and contents, including empty slots and unequipped bags, without replacing non-carried storage or ordinary equipment. Bag import works without action-bar data. Invalid bag payloads report their field and leave inventory unchanged. Container queries expose captured capacities, counts and available links; the importer emits bag notifications after installing the full state. See the [bag contract](../../specs/server-snapshot-bags.md).

Snapshots made before addon 0.3.0 have no bag data. Install the update, log into the source character, run `/ssnap`, then `/reload` or log out. Restart the simulator with SavedVariables enabled to import that fresh capture.

The simulator starts with the captured active Edit Mode layout; no environment variable is necessary. Layouts come from the `edit-mode-cache-*.txt` files when they are present, else from the capture. See the [contract](../../specs/server-snapshot-server-state.md).

Captures of an addon before 0.4.0 have only the name of the layout and no data for mounts, toys, pets, flyouts, equipment sets and character macros.

On a client with the CVar `loadDeprecationFallbacks` off, captures of an addon before 0.4.1 have no macro name, texture, count, cooldown or usability of the action slots, so a slot with a macro that shows a spell or an item cannot find its macro. Install the update, then run `/ssnap` and `/reload`.

## Notes

- Empty action slots are recorded as `{ empty = true }`.
- Missing APIs are skipped instead of breaking the addon; unavailable bag capture omits `snapshot.bags`.
- Keybinding capture stores `GetBinding()` rows plus a sampled key map for common/default keys so explicit unbinds can shadow simulator defaults.
- `## Interface` may need to be updated for the exact WoW client build. In game, run `/run print(select(4, GetBuildInfo()))`.
