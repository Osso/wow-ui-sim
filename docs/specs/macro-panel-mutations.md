# Macro panel mutations

## Evidence

VERIFIED: Retail `Blizzard_MacroUI.toc:3–10` and Forever `Blizzard_MacroUI.toc:3–10` select the original macro panel. In both profiles `Blizzard_MacroUI.lua` bounds displayed indices by the macro count and reselects after confirmation. `Blizzard_MacroIconSelector.lua:97–119` subtracts the tab base from the result of `EditMacro`.

VERIFIED: audit 14 observed a hole after deletion and a nil arithmetic error after renaming in Forever. The shared Rust producer cleared a row without moving survivors and gave zero results on edit.

## Contract

- INFERRED: deleting an occupied row compacts the affected account or character partition without moving entries from another partition into it. Action slots, the cursor and the running macro retain their surviving macro association; references to the deleted macro clear.
- INFERRED: `EditMacro` returns the edited one-based macro index on success. Omitted fields remain unchanged. The icon accepts a numeric file data ID or a texture path.
- `CreateMacro` and `EditMacro` send `UPDATE_MACROS` without a payload, then `ACTIONBAR_SLOT_CHANGED` for each action slot of the macro in ascending order. `DeleteMacro` sends the cleared slots first, then `UPDATE_MACROS`. All events come inside the call. A delete of a missing macro sends nothing. VERIFIED on Mists 5.5.4.70631 and Forever 1.60.1.70707 (clean room answer 159), the delete order also on Retail; INFERRED on the other clients.
- UNKNOWN: reference treatment and invalid edit arguments beyond the observed successful route.

## How it works

- [Model and evidence](../wiki/investigations/forever-visible-ui-audit14.md)

## Tests asserting this spec

- `tests/macro_panel_mutations.rs`
- `tests/spell_macro_verbs.rs`: the event order on all clients.
- `tests/classic_macros.rs`: the selection of the macro window after a new macro.

## Named button lookup

- VERIFIED: Retail `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:725–742` resolves the click target before checking its type, access constraints and forbidden scripted-input aspects.
- VERIFIED (Retail, PTR, Forever and Mists; Wrath has no evidence for the name): `GetClickFrame(name)` returns the frame of any type that the global `name` holds and whose own name is exactly `name`, otherwise nil. A found frame stays when the global changes. It does not dispatch input or alter the existing access checks.
- UNKNOWN: native naming and missing-result semantics, and additional lookup restrictions.

## Action slot refresh

VERIFIED: Retail `Blizzard_ActionBar/Shared/ActionButton.lua:1065–1067` handles `ACTIONBAR_SLOT_CHANGED`. An edit changes the record before the events, so the original action button updates the name and texture. The automatic icon policy is UNKNOWN.
