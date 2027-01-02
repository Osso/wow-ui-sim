# Macro getter model

Macro getters expose the shared `MacroInfo` records and icon catalog to legacy Lua APIs and `C_Macro` on each client but Wrath. Wrath has its own shapes ([Wrath globals](wrath-globals.md)). See [Lua API architecture](../lua-api.md).

Retail, PTR and WowForever publish the documented slot limits in `Constants.MacroConsts`: PTR 12.1.7.70493 `Blizzard_APIDocumentationGenerated/MacroConstantsDocumentation.lua:10–11` declares `MAX_ACCOUNT_MACROS=120` and `MAX_CHARACTER_MACROS=30`, and vendor `Blizzard_MacroUI.lua:166,174,218` reads them before comparing macro counts. Mists, Era and Anniversary `Blizzard_UIParent` `UIParent.lua:18–19` sets the same limits as globals.

## What it must do

- [x] Read macro names, icons, and bodies from the `MacroInfo` rows on each client but Wrath. **INFERRED** for Mists, Era and Anniversary: their consumers read the same return shape.
- [x] Return account and character counts from the shared rows using the existing 120/30 slot split.
- [x] Return the macro icon lists from `MacroIconInputs`. They start as the tables of the client; `A_Admin.SetMacroIconCatalog` replaces all four lists.
- [x] `GetMacroIcons` returns the rows of `ManifestInterfaceActionIcon`, `GetMacroItemIcons` those of `ManifestInterfaceItemIcon`, as icon file IDs in ascending order (counts below). **VERIFIED** on Retail, Mists and Forever (clean room answer 160), **INFERRED** on PTR, Era and Anniversary: the two tables; no sort by name, no duplicate removal, no added, removed or reserved question mark; the numbers follow the entries of the supplied table, and that one table is the result. **INFERRED**: the ascending order. The native client leaves out icons whose file is not available; the simulator keeps each row.
- [x] `GetLooseMacroIcons` and `GetLooseMacroItemIcons` return empty lists: the simulator has no local icon files. **VERIFIED** on Retail, Mists and Forever: no files give an empty table, and a name has no folder and keeps its last dot (`MyIcon.tga` is `MyIcon.`). `A_Admin.SetMacroIconCatalog` takes the names in this form.
- [x] The macro window of each client but Wrath, the Mists equipment set window and the Mists guild bank tab window show these icons and save the selected one.
- [x] Back `C_Macro.GetNumMacros`, `GetMacroName`, and `GetSelectedMacroIcon` from the same records.
- [ ] Treat `C_Macro` macro IDs as one-based for the cached MacroFrame consumer. **INFERRED** (R88l.24; native index semantics pending).
- [x] Show a macro made in the Mists, Era or Anniversary macro window, and let the user edit, run and delete it there.
- [x] Back `C_Macro.GetMacroName` and `GetSelectedMacroIcon` on Mists, Era and Anniversary. Their documentation does not declare `C_Macro.GetNumMacros`.
- [x] `C_Macro.GetNumIcons` on Mists, Era and Anniversary returns the row count of `ManifestInterfaceActionIcon` only, without item icons, loose files or the question mark of `IconDataProvider.lua`. The source is **VERIFIED** on Mists (answer 160), **INFERRED** on Era and Anniversary.
- [x] `GetMacroSpell(macro)` on Mists, Era and Anniversary returns the ID of the spell of the [resolved macro result](macro-action-showtooltip.md#resolved-result-and-tooltip); nil if the result is no spell. **INFERRED**: the single return value of the modern engine, and that Era and Anniversary have the global as Mists does.
- [ ] `SetMacroSpell(macro, spell [, unit])` and `SetMacroItem(macro, item [, unit])` give a macro a spell or an item. The action button, `GetMacroSpell` and `GetMacroItem` (name and link) use it when the text of the macro names none (INFERRED), until the text changes (INFERRED). The result is true for a positive ID, else false and the macro has none; an unknown macro gives no value. Each action slot with the macro sends `ACTIONBAR_SLOT_CHANGED`; there is no `UPDATE_MACROS`. **VERIFIED** on Retail, PTR and Forever (answer 651j), **INFERRED** on the Classic clients.
- [ ] `GetRunningMacro()` gives the index of the macro that runs and `GetRunningMacroButton()` its mouse button, else nil.
- [x] Let `CreateMacro` fill 30 character slots (18 on Wrath) and raise an error for the next one.

## Icon tables

VERIFIED: exports of https://wago.tools/db2 for the build of the UI files.

| Client | Build | Spell icons | Item icons |
|---|---|---|---|
| Retail | 12.1.5.70688 | 2690 | 27560 |
| PTR | 12.1.7.70493 | 2690 | 27604 |
| Forever | 1.60.1.70707 | 2688 | 25077 |
| Mists | 5.5.4.70268 | 1730 | 8873 |
| Era and Anniversary | 1.15.9.70003 | 1106 | 4532 |

A binary has one table, 4 bytes for each icon (Retail 121 kB, Era 23 kB). It is static data: start-up does no work for it. Only a getter call makes the Lua list, and `IconDataProvider.lua` drops its lists when the last icon window closes.

## How it works

- [Lua API architecture](../lua-api.md)
- [Macro name lookup](macro-name-lookup.md)

## Implementation inventory

- `src/lua_api/globals/real/macro_getters.rs` — legacy getter registrations and shared row projections.
- `crates/sim-base/src/macro_icon_catalog.rs` — the icon table of the client, from `data/blizzard/macro_icons/<client>.rs` (`tools/gen_macro_icons.py`).
- `src/c_api/c_macro.rs` — `C_Macro` getters and macro test-state setters.
- `crates/sim-combat/src/c_api/c_macro/readers.rs` — the two `C_Macro` readers of each client but Wrath.
- `crates/sim-combat/src/c_api/c_macro/icon_count.rs` — `C_Macro.GetNumIcons`.
- `crates/sim-combat/src/lua_api/globals/real/macro_getters/macro_spell.rs` — `GetMacroSpell`.

## Tests asserting this spec

- `tests/macro_getter_consumers.rs`
- `tests/classic_macros.rs`
- `tests/macro_icon_consumers.rs`
- `tests/macro_window_icons.rs`
- `tests/classic_guild_bank.rs`
- `tests/test_showuipanel_lod.rs`

## Known gaps (current cycle)

- [ ] Native `C_Macro` index and missing-row results remain unverified; the one-based adapter serves the pinned MacroFrame consumer and is labeled INFERRED (R88l.24).
- [ ] Native macro persistence remains outside this model.
- [ ] Wrath: `GetNumMacroItemIcons` and `GetMacroItemIconInfo` list the question mark, then each icon of the client's item table, in path order (**INFERRED**). The macro window lists only the icons of the spellbook model. The 12340 source of both lists is **UNKNOWN**.

- [ ] On Mists, Era and Anniversary, the events after a macro change are **UNKNOWN**; only Retail `DeleteMacro` sends them.

## Out of scope

Macro persistence, and native creation/editing parity.
