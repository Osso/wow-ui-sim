# Player helpful aura cancellation

VERIFIED: Selected Retail and Forever `BuffFrame.lua` calls `CancelUnitBuff` (877/1183). `Shared/SlashCommands.lua` routes numeric cancellation to `C_Spell.CancelSpellByID` (declared at Retail/Forever `SpellDocumentation.lua:11/35`), and name cancellation to `CancelSpellByName`.

## What it must do

- [ ] INFERRED: Cancel the addressed helpful player aura by the original button's one-based filtered index, a spell ID, or a spell name.
- [ ] INFERRED: Leave other auras unchanged and notify the original HUD through `UNIT_AURA` when an aura was removed.

## How it works

- [Aura container options](aura-container-options.md)

## Implementation inventory

- `src/c_api/c_unit_auras/cancellation.rs`: Cancellation lookup, mutation and notification.

## Tests asserting this spec

- `tests/visible_ui_17_cancel_aura.rs`: Original HUD right-click and original chat Enter, on Forever and Retail.

## Known gaps (current cycle)

- VERIFIED (R88h169): The native numeric path subtracts one before reading the supplied filter. The three calls do not establish a shared native eligibility or notification policy.
- UNKNOWN: Duplicate-name selection and native eligibility beyond modeled ownership and aura polarity.

## Out of scope

- Server aura arbitration and expiry.
