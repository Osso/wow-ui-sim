# Forever outfit slot topology

Forever's original wardrobe uses the same inventory-slot mapping and linked shoulder topology as the shared outfit model. `Blizzard_APIDocumentationGenerated/TransmogOutfitInfoDocumentation.lua:231–244,480–493` declares both methods; `TransmogOutfitConstantsDocumentation.lua:112–125` defines the distinct outfit slot enums. `Blizzard_Transmog.toc` selects `Blizzard_Transmog.lua:3267–3320` and the `Blizzard_TransmogTemplates.xml:3` script where the original custom-set card reads these APIs. Native projection rules are **INFERRED** from these declarations and original consumers, not a measured native table.

## What it must do

- [ ] Translate zero-based inventory slots to their actual outfit enum slots, not inventory identity. Nonappearance or unknown slots return no values.
- [ ] Return the primary and secondary shoulder location pair for a shoulder selector. Unlinked slots return no values.
- [ ] The unchanged Forever custom-set card marks matching shoulder appearance pairs as applied/pending and hides the marker when the secondary appearance differs.

## How it works

- [Transmog outfits](../wiki/systems/transmog-outfits.md#consumer-boundary)

## Implementation inventory

- `src/c_api/c_transmog_outfit_info/slots.rs` — shared projection and linked topology.
- `src/lua_api/workarounds/temporary/transmog_outfit_slot_defaults.rs` — inverse-profile compatibility only.

## Tests asserting this spec

- `tests/forever_shipped_scenario.rs::original_custom_set_card_matches_primary_and_secondary_shoulders`
- `src/lua_api/workarounds/temporary/transmog_outfit_slot_defaults.rs::tests::outfit_slot_from_inventory_slot_preserves_valid_nonnegative_values`

## Known gaps (current cycle)

- [ ] Native linked-pair publication rules when asymmetric shoulder selection is disabled.

## Out of scope

Native 3D model rendering, armor eligibility, pricing and account save acknowledgments.
