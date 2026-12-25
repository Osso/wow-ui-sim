# Macro actions: directive query and tooltip

The PTR `C_ActionBar.IsMacroActionWithShowTooltip(actionID)` query reads the body of the macro currently assigned to an action slot. Backing associations and recognition live in `src/c_api/action_macros.rs`; [Lua API architecture](../lua-api.md) describes the runtime boundary. The pinned 12.1.5 register establishes the API occurrence, not the recognition rules below.

## What it must do

- [x] Retail 12.1.5+ and PTR return a boolean for positive action slots; empty, spell, outfit, and macros without a matching directive return false. Earlier retail does not expose the query, including through namespace fallback.
- [x] Query reads current `MacroInfo.body`, so `EditMacro` changes results without reassignment.
- [x] INFERRED (R88h234 on Retail, each client): An action slot dispatched by the original secure button runs the stored macro body through the existing macro executor. An explicit `#showtooltip` changes hover, not which spell the body casts.
- [x] `A_Admin.SetMacroActionSlot(slot, macroID)` assigns an existing macro; `GetActionInfo` returns `"macro", macroID, nil` and `HasAction` recognizes it. Existing spell assignment positional arguments remain unchanged.
- [x] Admin clear/replace, cursor macro pickup/place, and `PutActionInSlot` preserve a single action kind per slot and remove obsolete associations.
- [x] `CreateMacro` creates an assignable macro whose body is queried; `DeleteMacro` clears bound slots and matching cursor/running state without renumbering IDs. Reusing a deleted ID does not restore old assignments.

- INFERRED (Retail audit 52): the original action-button hover resolves an explicit item name to item tooltip rows. Existing spell resolution has precedence; native name ambiguity, item-ID syntax and exact item-macro metadata remain UNKNOWN.

### Simulator assumptions, not native facts

- Recognition is case-sensitive lowercase `#showtooltip`, at the beginning of any LF/CRLF line after optional ASCII spaces/tabs. The token must end the line or be followed by an ASCII space/tab. Remaining text is not evaluated.
- Any positive `u32` slot is accepted. Assignment requires an existing nonempty macro name. Zero slots and nonexistent macro IDs produce errors; no native maximum-slot or coercion claim is made.
- Creation uses the first empty account slot 1–120 or character slot 121–138; deletion leaves a reusable empty slot. These allocation rules are simulator conventions, not verified native behavior.

## Resolved result on Wrath, Mists, Era and Anniversary

Each macro has one result: a spell, an item, an equipment set or nothing. The tooltip, the icon, `GetMacroSpell` and the action charges read this result. VERIFIED on Mists 5.5.4 (clean room answer 241), INFERRED on Wrath, Era and Anniversary, unless a line has another label. Retail, PTR and Forever have no change.

- [x] `#show` and `#showtooltip` with text give the result of the text. No command line replaces an unknown name. UNVERIFIED: the text reads a spell name before an item name, and it does not name an equipment set.
- [x] Without a directive text, the result comes from the first command line whose conditions pass. The search stops there, also when that line gives nothing.
- [x] Conditions and `;` choices apply only to text that starts with `[`. Text with a leading digit is an inventory slot or `bag slot`, never a spell ID. `item:ID` needs no bag check; another item name needs a worn or carried item.
- [x] `/cast` reads a spell, then an item. `/use` reads an item, then a spell. `/equip` and `/usetoy` read items only. `/equipslot` reads the item after its slot number (INFERRED from the Mists slash handler). `/castrandom` reads the first name. `/equipset` reads the exact set name.
- [x] `/castsequence` reads the step that `QueryCastSequence` of the client chat code names.
- [x] INFERRED: `/spell`, `/usetoy`, `/userandom`, `/equipslot` and `/equipset` are command names too.
- [x] `C_TooltipInfo.GetAction` of a macro gives the tooltip of the result only with `#showtooltip`. In all other cases it gives one line, the macro name in the highlight color.
- [x] `GameTooltip:SetAction` of a macro returns one boolean: false for the name only; for an equipment set, true only if the macro is re-evaluated (it has `[`, `/castsequence`, or the selected text starts with a digit); true for a spell or item. UNVERIFIED: the value for a spell or item of a macro that is not re-evaluated.
- [x] `GameTooltip:GetSpell` gives `name, spellID` and `GetItem` gives `name, link`; with nothing they give zero values.
- [x] A macro with the question mark icon shows the icon of its result, with or without a directive. A chosen icon stays.
- [x] `GetActionInfo` stays `"macro", index`.

Not modeled: the Attack exception (spell effect `4e`), the spell override step, `SetMacroSpell` and `SetMacroItem` overrides, cooldown, usability and range of macro actions, the resolved icon of `GetMacroInfo`, and the re-evaluation of a shown tooltip on each frame.

## How it works

- [Lua API and state](../lua-api.md)
- [Event dispatch](../event-system.md)

## Implementation inventory

- `src/c_api/action_macros.rs`: slot association operations, recognition and profile publication.
- `src/c_api/action_macros/resolved.rs`: the resolved result of the original clients.
- `src/lua_api/globals/missing_surface/tooltip_info/original_macro.rs`: the macro tooltip of the original clients.
- `src/lua_api/frame/methods/widgets/tooltip/{content,line_data,shown_item}.rs`: `SetAction`, `GetSpell`, `GetItem`.
- `src/lua_api/state{.rs,/sim_state.rs}`: existing spell/outfit maps plus macro associations.
- `src/lua_api/globals/action_bar_api{.rs,/registration.rs}`: action queries and moves.
- `src/lua_api/globals/admin{.rs,_actionbars_bags.rs}`: explicit assignment and replacement/clear controls.
- `src/lua_api/globals/inventory_verbs.rs`: legacy action info and cursor operations.
- `src/lua_api/globals/spell_macro_verbs.rs`: stored macro creation, editing, deletion and existing body execution.
- `src/lua_api/globals/combat_verbs.rs`: placed macro execution via the original action dispatch.

## Tests asserting this spec

- `tests/action_macro_tooltip.rs`, within the existing integration target: directive boundaries, edit visibility, assignment/replacement/movement/clear, validation and profile absence.
- `tests/ui_fix_66.rs`: Flash of Light and Holy Light body casts with distinct hover spells.
- `tests/classic_macro_tooltips.rs`: the resolved result, the icon and the `GameTooltip` values on the original clients.

## Known gaps (current cycle)

- [ ] Native directive parsing, validation, secret/taint access and valid-slot boundaries remain unverified. The existing tests exercise positive slots, a nonexistent macro ID, and slot zero; empty-name macro assignment remains an untested simulator rule.
- [ ] Existing macro UI info/count fixtures and macro execution do not model full native macro storage or execution.

## Out of scope

- `IsMacroActionWithShowTooltip` evaluates no condition and resolves no name: it only recognizes the directive.
- General action-kind redesign, tooltip rendering, macro event timing and security enforcement: separate compatibility work.
