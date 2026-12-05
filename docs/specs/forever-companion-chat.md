# Forever companion chat commands

## Named summon

- **VERIFIED:** Forever 70707 `Blizzard_ChatFrameBase/Blizzard_ChatFrameBase.toc:18–19,32,39` selects `Shared/SlashCommands.lua:1674–1689`. The original edit box binds Enter in `Mainline/ChatFrameEditBox.xml:102`.
- **VERIFIED:** `FindPetIDByName` is called at line 1682; no declaration was found in the pinned `Blizzard_APIDocumentationGenerated`.
- **INFERRED:** Reuse the Retail lookup contract: compare complete case-insensitive species/custom names, prefer an owned record, otherwise return the catalog species without an owned GUID. The slash consumer forwards the owned GUID to the existing summon transition. The transition dispatches `COMPANION_UPDATE` and updates the original journal caption.
- **UNKNOWN:** Native Forever publication and name matching/return policy.

## Proof

- `forever_visible_ui_16::original_named_companion_slash_summons_two_pets`: tests the original Enter callback and journal caption for Mechanical Squirrel and Phoenix Hatchling.
