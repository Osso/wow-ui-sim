# ServerSnapshot action slots and Edit Mode

The ServerSnapshot addon captures settings that the game keeps on its server. The simulator starts with them from the SavedVariables file, without a variable or an option. Bags have [their own contract](server-snapshot-bags.md).

## Action slots

- [ ] Each captured action kind is on its slot: `spell`, `companion`, `macro`, `item` (also toys), `summonmount` (also the random favorite), `summonpet`, `equipmentset`, `flyout` and `outfit`.
- [ ] The capture has the data that the action ID does not give: the toy, mount, pet or flyout of the slot, all account and character macros, and all equipment sets. An object that the simulator does not have is added with this data.
- [ ] A macro that shows a spell or an item gives the ID of that target. The slot text (the macro name) then selects the macro. The capture reads the text from `C_ActionBar`, because the global `GetActionText` of the client needs `loadDeprecationFallbacks`. INFERRED limit: of two macros with the same name the first one is taken.
- [ ] A slot stays empty when neither the capture nor the simulator knows its object. The log names these slots.
- [ ] A capture without `macros` or `equipmentSets` keeps those of the simulator. A capture without `actionBars.slots` keeps the slots.

## Edit Mode

- [ ] The capture has the saved layouts with their systems, the account settings, and the index and name of the active layout.
- [ ] The simulator starts with the captured active layout. A saved layout is found by its name, a preset by its index, because its name is localized. A layout that is not in the list leaves the selection and is reported.
- [ ] `edit-mode-cache-account.txt` and `edit-mode-cache-character.txt` stay the source of their layouts: they have data that the API does not give. The captured layouts and account settings are used only for a file that is absent.
- [ ] A [saved simulator copy](edit-mode-save.md) wins over the files and the capture.
- [ ] A second world entry of the same process has the same layouts.

Wrath has no Edit Mode.

## Verification

`tests/server_snapshot_server_state.rs` runs the addon in a synthetic client, writes the file and starts a second simulator with it. `crates/sim-edit-mode/src/state/snapshot/tests.rs` has the selection with and without cache files.
