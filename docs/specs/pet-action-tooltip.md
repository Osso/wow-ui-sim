# Pet action bar tooltip

**VERIFIED (cached declarations):** Retail and Forever `Blizzard_APIDocumentationGenerated/TooltipInfoDocumentation.lua:678` declare `GetPetAction`. The original hover selects it at `Blizzard_ActionBar/Shared/PetActionBar.lua:320` (Retail) and `:282` (Forever). The selected TOCs load that file at lines 64–65 and 50–51 respectively.

## What it must do

- [x] **INFERRED:** `C_TooltipInfo.GetPetAction(slot)` on Retail and Forever uses the live, one-based supplied pet action-bar slot, consistent with `GetPetActionInfo`. A populated slot with a spell ID uses the shared spell tooltip; an empty or out-of-range slot, or a slot without a spell ID, supplies no tooltip.
- [x] Preserve the original simple text hover when `UberTooltips=0` and show the supplied spell's title and rich rows when `UberTooltips=1`.
- [x] Leave the separate `C_PetInfo.GetSpellForPetAction` mapping and other profiles' projections unchanged.

## Tests

`tests/visible_ui_defects.rs`: independent original action button hovers for Roar of Sacrifice and Kill Command, with simple hover and independent spell catalog controls, plus an empty-slot query.

**UNKNOWN:** Native rich tooltip field composition and native pet-slot eligibility of these fixture spells. No native eligibility or exact text parity is asserted.
