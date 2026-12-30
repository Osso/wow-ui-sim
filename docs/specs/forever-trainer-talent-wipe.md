# Trainer talent wipe

The original trainer confirmation calls `ConfirmTalentWipe()` with no arguments (Forever 70707 `PlayerScriptDocumentation.lua:143–145`; Retail `GameDialogDefs.lua:2362`).

## What it must do

- [ ] INFERRED (R88h145): A supplied all-talents trainer quote targets the active config. Accept consumes the quote once, charges exactly the quoted copper, and clears the active config's staged and committed ranks and selections. Do not charge if the trainer is out of range, funds are insufficient, or the targeted config has changed.
- [ ] INFERRED (R88h145): Update the money and original talent consumers after a successful wipe.

## How it works

- `SpecializationInfoDocumentation.lua:465–475` declares the prompt payload. The selected Mainline `Blizzard_Game/EventImplementation.lua:427–430` and `Blizzard_StaticPopup_Game/GameDialogDefs.lua:96–99,2391–2405` route the real popup.
- [Forever talents](../wiki/systems/forever-talents.md)

## Implementation inventory

- `src/lua_api/globals/real/talent_wipe.rs` stores and accepts the supplied quote.

## Tests asserting this spec

- `tests/forever_trainer_talent_wipe.rs` confirms two funded quotes after committed purchases.
- `tests/class_talents_config.rs`: `a_confirmed_talent_wipe_takes_the_price_once` (Retail, PTR).
- `tests/classic_talent_panel.rs`: the tree talents of Wrath, Era and Anniversary ([classic talents](classic-talents.md)).

## Known gaps

- Mists has neither `ConfirmTalentWipe` nor `CheckTalentMasterDist`: its talent choice is only in `src/mists/compat_bootstrap.lua`, where the reset cannot reach it.

## Out of scope

- Trainer prices, pet talent wipes and native server completion timing.
