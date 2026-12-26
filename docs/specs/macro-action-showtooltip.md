# Macro actions: directive query and tooltip

The PTR `C_ActionBar.IsMacroActionWithShowTooltip(actionID)` query reads the body of the macro currently assigned to an action slot. Backing associations and recognition live in `src/c_api/action_macros.rs`; [Lua API architecture](../lua-api.md) describes the runtime boundary. The pinned 12.1.5 register establishes the API occurrence, not the recognition rules below.

## What it must do

- [x] Retail 12.1.5+ and PTR return a boolean for positive action slots; empty, spell, outfit, and macros without a matching directive return false. Earlier retail does not expose the query, including through namespace fallback.
- [x] Query reads current `MacroInfo.body`, so `EditMacro` changes results without reassignment.
- [x] INFERRED (R88h234 on Retail, each client): An action slot dispatched by the original secure button runs the stored macro body through the existing macro executor. An explicit `#showtooltip` changes hover, not which spell the body casts.
- [x] `A_Admin.SetMacroActionSlot(slot, macroID)` assigns an existing macro; `GetActionInfo` reports `"macro"` and `HasAction` recognizes it. Existing spell assignment positional arguments remain unchanged.
- [x] Admin clear/replace, cursor macro pickup/place, and `PutActionInSlot` preserve a single action kind per slot and remove obsolete associations.
- [x] `CreateMacro` creates an assignable macro whose body is queried; `DeleteMacro` clears bound slots and matching cursor/running state without renumbering IDs. Reusing a deleted ID does not restore old assignments.

### Simulator assumptions, not native facts

- Recognition is case-sensitive lowercase `#showtooltip`, at the beginning of any LF/CRLF line after optional ASCII spaces/tabs. The token must end the line or be followed by an ASCII space/tab. Remaining text is not evaluated.
- Any positive `u32` slot is accepted. Assignment requires an existing nonempty macro name. Zero slots and nonexistent macro IDs produce errors; no native maximum-slot or coercion claim is made.
- Creation uses the first empty account slot 1–120 or character slot 121–138; deletion leaves a reusable empty slot. These allocation rules are simulator conventions, not verified native behavior.

## Resolved result and tooltip

Each macro has one result: a spell, an item, an equipment set or nothing. The tooltip, `GetActionInfo`, the icon and the action charges of all clients read this result. On Retail, PTR and Forever the action cooldown reads it too; on Wrath, Mists, Era and Anniversary `GetMacroSpell` does. VERIFIED on Mists 5.5.4 (clean room answers 241 and 242), and for the parser and the tooltip choice on Retail 12.1.5 (answer 241). INFERRED on PTR, Forever, Wrath, Era and Anniversary, unless a line has another label.

- [x] The command words are the strings `SLASH_CAST1`..`SLASH_CAST9` and the same for `USE`, `USE_TOY`, `CASTRANDOM`, `USERANDOM`, `CASTSEQUENCE`, `EQUIP`, `EQUIP_TO_SLOT` and `EQUIP_SET`. The first missing or empty string ends a list. Letter case has no effect. There is no other list.
- [x] `#show` and `#showtooltip` are case-sensitive. With text they give the result of the text. No command line replaces an unknown name. The text reads a spell, then an item, and never an equipment set. It reads an item first if a `/use` or `/userandom` line stands before the directive.
- [x] Without a directive text, the result comes from the first command line whose conditions pass. The search stops there, also when that line gives nothing. The text `none` stops the search.
- [x] Conditions and `;` choices apply only to text that starts with `[`. Text with a leading digit is an inventory slot or `bag slot`, never a spell ID. `item:ID` needs no bag check; another item name needs a worn or carried item.
- [x] A `/use` or `/userandom` line makes this line and all later lines read an item first, also if its conditions fail. INFERRED: this order applies to `/usetoy` and `/castrandom` too.
- [x] `/cast` and `/usetoy` read a spell, then an item. `/use` reads an item, then a spell. `/equip` and `/equipslot` read items only; `/equipslot` reads the text after its slot number. `/castrandom` reads the first name, spell first; `/userandom` reads it item first. `/equipset` reads an item of the name, then the set of the name. The tooltip tests the item first. INFERRED: the item name has no letter case.
- [x] `/castsequence` reads the step that `QueryCastSequence` of the client chat code names.
- [x] A name finds only a spell that the player knows. An unknown name gives nothing. One leading `!` is not part of the name. Retail, PTR and Forever read the name as in [Name lookup](#name-lookup-on-retail-ptr-and-forever).
- [x] All seven clients: the spell of a collected mount is a known name for macros, also a hidden or unusable mount (VERIFIED on Retail that the known list alone decides, clean room answer 248; INFERRED that a collected mount's spell is in it). On Wrath the mount must also be one that the character can use in the Wrath mount list. This adds no book row and no `IsSpellKnown` result. A mount of the other faction is not excluded: the mount data has no faction.
- [x] `C_TooltipInfo.GetAction` of a macro gives the tooltip of the result only with `#showtooltip`. In all other cases it gives one line, the macro name in the highlight color.
- [x] Retail, PTR and Forever: the data of a macro slot has the type `Enum.TooltipDataType.Macro` (25), also for a spell, an item, an equipment set or the name only (Retail VERIFIED, PTR and Forever VERIFIED code). `id` is not the shown spell or item. Natively it is an internal key of the macro (VERIFIED); the simulator uses its macro index as that key.
- [x] Retail, PTR and Forever: `lines[1]` of a shown spell, item or equipment set is a nested block: line type 19, `leftText` `""`, `tooltipType` (spell 1, item 0, toy 19, equipment set 14) and `tooltipID` if it is not 0. The content lines follow it, so the name is normally on `lines[2]`. VERIFIED for spell and item on Retail; toy type VERIFIED; equipment set INFERRED. A collected toy is such an item (INFERRED). The name only has one line and no nested block.
- [x] Retail, PTR and Forever: macro data has no `guid`, `hyperlink` or `overrideItemLevel` (VERIFIED on Retail). It always has `dataInstanceID`. A macro of the re-evaluated kind has `hasDynamicData`.
- [x] VERIFIED on Forever, Retail and PTR (clean room answer 245): the empty nested line gives no tooltip row. The stock `TooltipDataHandler:AddLineDataText` calls `GameTooltip:AddLine("")`, which adds none ([tooltip rows](tooltip-layout-timing.md)). The name is row 1; the handler gives the nested line `lineIndex` 0 and the name 1.
- [x] Wrath, Mists, Era and Anniversary: the data has the type of the shown spell, item or equipment set; the name only has the type Macro.

- [x] A macro with the question mark icon shows the icon of its result, with or without a directive. A chosen icon stays. VERIFIED on Mists (clean room answer 241), INFERRED on the other clients.
- [x] INFERRED: on Retail, PTR and Forever, `C_ActionBar.GetActionCooldown` and `GetActionCooldownDuration` of a macro slot use the shown spell. A shown item gives its interval as a placed item does: in `GetActionCooldown`, and in the duration object only on Forever.

The next four items are for Wrath, Mists, Era and Anniversary.

- [x] `GameTooltip:SetAction` of a macro returns one boolean: false for the name only. It is true if the macro is re-evaluated (it has `[`, `/castsequence`, or the selected text starts with a digit). For another macro it is true only while the tooltip has a line that counts down: a cooldown or a recharge of the spell, or a cooldown of the item. UNKNOWN: the value when only the global cooldown runs; the simulator returns false.
- [x] `GameTooltip:GetSpell` gives `name, spellID` and `GetItem` gives `name, link`; with nothing they give zero values.
- [x] A plain spell slot gives `GetSpell` = `name, spellID`; a plain item slot gives `GetItem` = `name, link`. `SetAction` returns one boolean from the same rule as for a macro that is not re-evaluated. Another or an empty slot returns nothing. INFERRED: the client also applies the spell override step, which the simulator does not. `PlaceAction` puts no item on a slot of these clients; only the host state does.
- [x] The Attack spell (spell effect `4e`) shows one line with `ATTACK`: from a macro, also without a directive, and from a plain slot. `SetAction` returns false and `GetSpell` gives no spell. INFERRED on all of these clients but Mists. UNVERIFIED: the color of the line. The effect data is that of Retail 12.1.5. Retail, PTR and Forever have no such branch: Attack is a spell like any other (VERIFIED on Retail for dispatch and builder; PTR and Forever have no direct call of the test).
- [x] `GetActionInfo` returns two values, `"macro", index`.

Not modeled: the spell override step, `SetMacroSpell` and `SetMacroItem` overrides, the cooldown of a macro action on Wrath, Mists, Era and Anniversary, the macro cooldown of the global `GetActionCooldown`, the usability, range, count and current-action state of macro actions, the resolved icon of `GetMacroInfo`, and the re-evaluation of a shown tooltip on each frame. For the `SetAction` boolean: the line for a cooldown that starts after combat, an item duration line, a locked item and a toy tooltip. The spell and item tooltips of these clients show no line for a running cooldown or recharge.

## Name lookup on Retail, PTR and Forever

VERIFIED on Retail (clean room answer 243 sections 4 and 5), PTR and Forever INFERRED, unless a line has another label.

- [x] One leading `!` is removed. The whole text is a name first. If it names nothing, the text splits at the first `(` and the last `)` into name and subtext. `Name()` is `Name`. A space before `(` stays in the name. Letter case has no effect.
- [x] A name gives the first spell of the name without a subtext, else the first spell of the name. A name with a subtext gives the first spell with both.
- [x] Order: the higher number in the subtext first; pet spells last. Equal spells keep the order of the player's book, then the other known spells, then the pet spells.
- [x] A passive spell has the `SPELL_PASSIVE` text as its subtext.
- [x] Passive spells are known spells (VERIFIED). Spells of another specialization and spells that the player did not learn yet are not (INFERRED).

Not modeled: the override step after the lookup, and with it the PTR and Forever rule for an overridden spell when no spell of the name is without a subtext; the client's sort number for a subtext without a number (INFERRED: the spell level); the spell attributes that keep a learned spell out of the table. Casts use their own lookup.

## `GetActionInfo` of a macro on Retail, PTR and Forever

Three values. VERIFIED on Retail (clean room answer 242 section 7), PTR and Forever have the same table. The directive flag is not necessary: `/cast` alone counts.

| The macro shows | Values |
|---|---|
| a spell | `"macro", spellID, "spell"` |
| an item that has a use spell | `"macro", slot - 1, "item"` |
| a mount spell | `"macro", slot - 1, "MOUNT"` |
| an item without a use spell, an equipment set or nothing | `"macro", index, ""` |

- [x] The values come from the resolved result (previous section). `#showtooltip` text that resolves nothing gives no other line.
- [x] INFERRED: an item without a use spell gives `""`, not `"pet"`.
- [x] INFERRED: a mount is a spell like any other: its name gives it only when the player knows its spell.

Not modeled: `"CRITTER"` for a companion spell, `"pet"` and `"assistedcombat"`, and the spell override step.

## How it works

- [Lua API and state](../lua-api.md)
- [Event dispatch](../event-system.md)

## Implementation inventory

- `src/c_api/action_macros.rs`: slot association operations, recognition and profile publication.
- `src/c_api/action_macros/resolved.rs`: the resolved result of macros and plain spell and item slots.
- `src/c_api/action_macros/known_spell.rs`: the name lookup of Retail, PTR and Forever.
- `src/c_api/action_macros/mount_spells.rs`: the names of the collected mounts' spells, all clients.
- `src/c_api/action_macros/action_info.rs`: the `GetActionInfo` values of a macro on Retail, PTR and Forever.
- `src/lua_api/globals/missing_surface/tooltip_info/resolved_action.rs`: the action tooltip of macros, and of plain slots on the original clients.
- `src/lua_api/frame/methods/widgets/tooltip/{content,line_data,shown_item}.rs`: `SetAction`, `GetSpell`, `GetItem`.
- `src/lua_api/state{.rs,/sim_state.rs}`: existing spell/outfit maps plus macro associations.
- `src/lua_api/globals/action_bar_api{.rs,/registration.rs}`: action queries and moves.
- `src/lua_api/globals/admin{.rs,_actionbars_bags.rs}`: explicit assignment and replacement/clear controls.
- `src/lua_api/globals/inventory_verbs.rs`: legacy action info and cursor operations.
- `src/lua_api/globals/spell_macro_verbs.rs`: stored macro creation, editing, deletion and existing body execution.
- `src/lua_api/globals/combat_verbs.rs`: placed macro execution via the original action dispatch.

## Tests asserting this spec

- `tests/action_macro_tooltip.rs`, within the existing integration target: directive boundaries, edit visibility, assignment/replacement/movement/clear, validation, profile absence, the `GetActionInfo` table, the name lookup and the macro tooltip of Retail, PTR and Forever.
- `tests/ui_fix_66.rs`: Flash of Light and Holy Light body casts with distinct hover spells.
- `tests/classic_macro_tooltips.rs`: the resolved result, the icon and the `GameTooltip` values of macro and plain slots on the original clients.

## Known gaps (current cycle)

- [ ] Native directive parsing, validation, secret/taint access and valid-slot boundaries remain unverified. The existing tests exercise positive slots, a nonexistent macro ID, and slot zero; empty-name macro assignment remains an untested simulator rule.
- [ ] Existing macro UI info/count fixtures and macro execution do not model full native macro storage or execution.
- [ ] `GetActionDisplayCount` of a macro slot does not read the macro's spell. Native behaviour is unverified.
- [ ] `/cast <mount>` casts the mount spell, but the completed cast does not mount the player.
- [ ] The toy step tests ownership and the item-name step reads only owned items; natively neither does (answer 248).

## Out of scope

- `IsMacroActionWithShowTooltip` evaluates no condition and resolves no name: it only recognizes the directive.
- General action-kind redesign, tooltip rendering, macro event timing and security enforcement: separate compatibility work.
