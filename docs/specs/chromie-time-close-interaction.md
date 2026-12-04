# Chromie Time close interaction

VERIFIED: `ChromieTimeUIDocumentation.lua:11` declares `CloseUI` and `PlayerInteractionManagerConstantsDocumentation.lua:58` declares the Chromie Time NPC interaction on Retail, PTR and Forever. On Retail the selected `Blizzard_ChromieTimeUI.toc:4–6` loads the panel whose XML `OnHide` calls `CloseUI` from `Blizzard_ChromieTimeUI.lua:11–28`.

## What it must do

- [ ] INFERRED: Close removes the active Chromie Time interaction without issuing a duplicate manager hide notification. It leaves other interaction types and campaign state unchanged.
- [ ] INFERRED: Closing an inactive interaction has no effect. `A_Admin.OpenChromieTime()` supplies the start of an active NPC interaction through the original panel.

## Tests

- `tests/blizzard_chromie_time_ui_loads.rs` exercises the original close button with an active and an inactive interaction.

## Out of scope

- VERIFIED R88h167: the original hide handler clears the highlighted choice before calling the zero-result API. UNKNOWN: The native call-to-event order and inactive-call side effects.
