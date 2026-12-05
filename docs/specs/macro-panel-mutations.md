# Macro panel mutations

## Evidence

VERIFIED: Retail `Blizzard_MacroUI.toc:3–10` and Forever `Blizzard_MacroUI.toc:3–10` select the original macro panel. In both profiles `Blizzard_MacroUI.lua` bounds displayed indices by the macro count and reselects after confirmation. `Blizzard_MacroIconSelector.lua:97–119` subtracts the tab base from the result of `EditMacro`.

VERIFIED: audit 14 observed a hole after deletion and a nil arithmetic error after renaming in Forever. The shared Rust producer cleared a row without moving survivors and gave zero results on edit.

## Contract

- INFERRED: deleting an occupied row compacts the affected account or character partition without moving entries from another partition into it. Action slots, the cursor and the running macro retain their surviving macro association; references to the deleted macro clear.
- INFERRED: `EditMacro` returns the edited one-based macro index on success. Omitted fields remain unchanged. The icon accepts a numeric file data ID or a texture path.
- UNKNOWN: exact native ordering, deletion notifications, reference treatment and invalid edit arguments beyond the observed successful route.

## How it works

- [Model and evidence](../wiki/investigations/forever-visible-ui-audit14.md)

## Tests asserting this spec

- `tests/macro_panel_mutations.rs`

## Named button lookup

- VERIFIED: Retail `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:725–742` resolves the click target before checking its type, access constraints and forbidden scripted-input aspects.
- INFERRED: `GetClickFrame(name)` resolves one named simulator Button or CheckButton, otherwise returns nil. It does not dispatch input or alter the existing access checks.
- UNKNOWN: native naming and missing-result semantics, and additional lookup restrictions.

## Action slot refresh

VERIFIED: Retail `Blizzard_ActionBar/Shared/ActionButton.lua:1065–1067` handles `ACTIONBAR_SLOT_CHANGED`. INFERRED: editing a macro publishes that event for each bound slot after changing the record so its original action button updates the name and texture. Native ordering and automatic icon policy are UNKNOWN.
