# Pet action bar tooltip

**VERIFIED (cached declarations):** Retail and Forever `Blizzard_APIDocumentationGenerated/TooltipInfoDocumentation.lua:678` declare `GetPetAction`. The original hover selects it at `Blizzard_ActionBar/Shared/PetActionBar.lua:320` (Retail) and `:282` (Forever). The selected TOCs load that file at lines 64–65 and 50–51 respectively.

## What it must do

- [x] **INFERRED:** `C_TooltipInfo.GetPetAction(slot)` on Retail and Forever uses the live, one-based supplied pet action-bar slot, consistent with `GetPetActionInfo`. A populated slot with a spell ID uses the shared spell tooltip. An empty or out-of-range slot supplies no tooltip. A slot without a spell ID does not supply a tooltip unless it is a recognized Forever command.
- [x] Preserve the original simple text hover when `UberTooltips=0` and show the supplied spell's title and rich rows when `UberTooltips=1`.
- [x] **VERIFIED (R88h241):** Forever Follow and Stay use `PET_ACTION_FOLLOW` and `PET_ACTION_WAIT`, with their respective `_TOOLTIP` body keys. Their action tuple has numeric token `1`, a supplied active flag, no spell ID, and false autocast and range flags. Use the [pinned Forever catalog](forever-global-strings.md) for text, without substituting Retail strings or synthesizing a spell ID.
- [x] **VERIFIED (native enhanced builder):** Use `HIGHLIGHT_FONT_COLOR` for the title, then `NORMAL_FONT_COLOR` and wrapping for the body. The simulator must not suppress the second row if the body key is missing; the row is empty in that case. The missing-body path is not exercised by the two pinned command fixtures.
- [x] Leave the separate `C_PetInfo.GetSpellForPetAction` mapping, stock spell-subtext lifetime, and other profiles' projections unchanged.

## Tests

`tests/visible_ui_defects.rs`: independent original action button hovers for Roar of Sacrifice and Kill Command, with simple hover and independent spell catalog controls, plus an empty-slot query.

`tests/forever_visible_ui_15.rs`: original simple and enhanced hovers for supplied Follow and Stay command slots, and the action tuple for each.

**UNKNOWN:** Complete native tooltip data, live slot assignment, and exact live localized text. R88h241 verifies the keys; the matching build-tagged CSV verifies the simulator's strings, not a live hover.
