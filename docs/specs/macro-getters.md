# Macro getter model

Macro getters expose the shared `MacroInfo` records and icon catalog to legacy Lua APIs and `C_Macro` on each client but Wrath. Wrath has its own shapes ([Wrath globals](wrath-globals.md)). See [Lua API architecture](../lua-api.md).

Retail, PTR and WowForever publish the documented slot limits in `Constants.MacroConsts`: PTR 12.1.7.70493 `Blizzard_APIDocumentationGenerated/MacroConstantsDocumentation.lua:10–11` declares `MAX_ACCOUNT_MACROS=120` and `MAX_CHARACTER_MACROS=30`, and vendor `Blizzard_MacroUI.lua:166,174,218` reads them before comparing macro counts. Mists, Era and Anniversary `Blizzard_UIParent` `UIParent.lua:18–19` sets the same limits as globals.

## What it must do

- [x] Read macro names, icons, and bodies from the `MacroInfo` rows on each client but Wrath. **INFERRED** for Mists, Era and Anniversary: their consumers read the same return shape.
- [x] Return account and character counts from the shared rows using the existing 120/30 slot split.
- [x] Return macro icon lists from supplied `MacroIconInputs` without fabricated fixture entries.
- [x] Back `C_Macro.GetNumMacros`, `GetMacroName`, and `GetSelectedMacroIcon` from the same records.
- [ ] Treat `C_Macro` macro IDs as one-based for the cached MacroFrame consumer. **INFERRED** (R88l.24; native index semantics pending).
- [x] Show a macro made in the Mists, Era or Anniversary macro window, and let the user edit, run and delete it there.
- [x] Back `C_Macro.GetMacroName` and `GetSelectedMacroIcon` on Mists, Era and Anniversary. Their documentation does not declare `C_Macro.GetNumMacros`.
- [x] `C_Macro.GetNumIcons` on Mists, Era and Anniversary returns the number of entries of the four icon getters of the macro window. **INFERRED**: the question mark of `IconDataProvider.lua` is not counted.
- [x] `GetMacroSpell(macro)` on Mists, Era and Anniversary returns the ID of the known spell that the `#showtooltip` argument names, else the spell of the first `/cast`, `/spell` or `/use` line, with the macro conditionals of now; else nil. **INFERRED**: the single return value of the modern engine, and that Era and Anniversary have the global as Mists does. `/castsequence` and `/castrandom` lines are **UNKNOWN** and give nil.
- [x] Let `CreateMacro` fill 30 character slots (18 on Wrath) and raise an error for the next one.

## How it works

- [Lua API architecture](../lua-api.md)
- [Macro name lookup](macro-name-lookup.md)

## Implementation inventory

- `src/lua_api/globals/real/macro_getters.rs` — legacy getter registrations and shared row projections.
- `src/c_api/c_macro.rs` — `C_Macro` getters and macro test-state setters.
- `src/c_api/c_macro/readers.rs` — the two `C_Macro` readers of each client but Wrath.
- `src/c_api/c_macro/icon_count.rs` — `C_Macro.GetNumIcons`.
- `src/lua_api/globals/real/macro_getters/macro_spell.rs` — `GetMacroSpell`.

## Tests asserting this spec

- `tests/macro_getter_consumers.rs`
- `tests/classic_macros.rs`
- `tests/macro_icon_consumers.rs`
- `tests/test_showuipanel_lod.rs`

## Known gaps (current cycle)

- [ ] Native `C_Macro` index and missing-row results remain unverified; the one-based adapter serves the pinned MacroFrame consumer and is labeled INFERRED (R88l.24).
- [ ] Native macro persistence and icon enumeration remain outside this model.

- [ ] On Mists, Era and Anniversary, the events after a macro change are **UNKNOWN**; only Retail `DeleteMacro` sends them.

## Out of scope

Macro persistence, native creation/editing parity, and native icon enumeration.
