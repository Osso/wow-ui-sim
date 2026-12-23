# Forever companion chat commands

## Named summon

- **VERIFIED:** Forever 70707 `Blizzard_ChatFrameBase/Blizzard_ChatFrameBase.toc:18–19,32,39` selects `Shared/SlashCommands.lua:1674–1689`. The original edit box binds Enter in `Mainline/ChatFrameEditBox.xml:102`.
- **VERIFIED:** `FindPetIDByName` is called at line 1682; no declaration was found in the pinned `Blizzard_APIDocumentationGenerated`.
- **INFERRED:** Reuse the Retail lookup contract: compare complete case-insensitive species/custom names, prefer an owned record, otherwise return the catalog species without an owned GUID. The slash consumer forwards the owned GUID to the existing summon transition. The transition dispatches `COMPANION_UPDATE` and updates the original journal caption.
- **UNKNOWN:** Native Forever publication and name matching/return policy.

## Companion chat link

- **VERIFIED:** `Blizzard_Collections/Blizzard_Collections.toc:13,28–31` selects `Classic/Blizzard_PetCollection.lua:391–402,427–438` and `Classic/Blizzard_PetCollection.xml:97,121` for Camelot. The existing simulator's Classic expansion level selects the `GetBattlePetLink` branch for an owned row; the API was already registered but returned nil.
- **VERIFIED:** `Blizzard_FrameXML/BattlePetTooltip.lua:3–10` extracts species ID, level, breed quality, health, power and speed; `Blizzard_SharedXML/LinkUtil.lua:69–77,95–101` defines the link formatting and extraction.
- **INFERRED:** The existing Forever API returns a bracketed companion hyperlink for the owned GUID, using the model's species, level, quality, stats and custom or species name. Row and icon shift-click insert that link into the original chat input. No new API publication or expansion policy change is required.
- **UNKNOWN:** Native Forever branch selection, exact hyperlink color, optional fields and publication. `PetJournalInfoDocumentation.lua:61–73` declares the non-battle link API; this is not the selected branch of the simulator. The native branch remains an open question.

## Random summon commands

- **VERIFIED:** `Shared/SlashCommands.lua:1691–1711` passes false for `/randompet` and true for `/randomfavoritepet`. The pinned Forever API documentation search did not find `SummonRandomPet`; the previously registered function did nothing.
- **INFERRED:** The modeled API selects a random GUID among owned pets; for the favorites command, restrict that pool to owned favorites. An empty pool leaves the summoned state unchanged. Use the same selection design as the Retail `dot/ui-fix-38` lane, with the existing summon transition and journal notification.
- **UNKNOWN:** Native eligibility beyond ownership, randomness, event and repeat semantics, and native alias/API publication.

## Proof

- `forever_visible_ui_16::original_named_companion_slash_summons_two_pets`: tests the original Enter callback and journal caption for Mechanical Squirrel and Sprite Darter Hatchling.
- `forever_visible_ui_16::original_companion_row_and_icon_insert_distinct_links`: shifts the original row and icon for two owned companions; verifies the actual edit-box hyperlinks resolve to their species and display names.
- `forever_visible_ui_16::original_random_companion_slash_selects_owned_and_favorite_pets`: submits both original aliases with two singleton ownership fixtures and two different favorite inputs; verifies the selected GUID and caption.
