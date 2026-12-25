# Player helpful aura cancellation

VERIFIED: Selected Retail and Forever `BuffFrame.lua` calls `CancelUnitBuff` (877/1183). `Shared/SlashCommands.lua` routes numeric cancellation to `C_Spell.CancelSpellByID` (declared at Retail/Forever `SpellDocumentation.lua:11/35`), and name cancellation to `CancelSpellByName`.

## What it must do

- [ ] INFERRED: Cancel the addressed helpful player aura by the original button's one-based filtered index, a spell ID, or a spell name.
- [ ] INFERRED: Leave other auras unchanged and notify the original HUD through `UNIT_AURA` when an aura was removed.

- [ ] The Classic clients have the same functions; Wrath has only `CancelUnitBuff`. Its index follows the list of `UnitAura`.
- [ ] Wrath also accepts `CancelUnitBuff(unit, name, rank)`. VERIFIED consumers: `ChatFrame.lua:1076`, `SecureTemplates.lua:391`. INFERRED: a rank that does not agree cancels nothing.

## How it works

- [Aura container options](aura-container-options.md)

## Implementation inventory

- `src/c_api/aura_cancellation.rs`: Cancellation lookup, mutation and notification.

## Tests asserting this spec

- `tests/visible_ui_17_cancel_aura.rs`: Original HUD right-click and original chat Enter, on Forever and Retail.
- `tests/wrath_macro_commands.rs`, `tests/classic_pet_aura_commands.rs`: Classic clients.

## Known gaps (current cycle)

- VERIFIED (R88h169): The native numeric path subtracts one before reading the supplied filter. The three calls do not establish a shared native eligibility or notification policy.
- UNKNOWN: Duplicate-name selection and native eligibility beyond modeled ownership and aura polarity.

## Out of scope

- Server aura arbitration and expiry.
