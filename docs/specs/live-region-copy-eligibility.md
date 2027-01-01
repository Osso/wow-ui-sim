# Live-region copy eligibility

INFERRED: Retail and Forever character services expose independent, host-supplied eligibility for character copy, account-data copy, key-binding copy, and character-list discovery. The offline scenario retains the previous false defaults.

## What it must do

- [ ] Each of the three `C_CharacterServices.IsLiveRegion*CopyEnabled` queries must return its supplied boolean independently of other copy eligibility.
- [ ] The original character-select copy tool must show when any one of the four supplied permissions is true, and hide again when all are false.
- [ ] `A_Admin.SetLiveRegionCharacterListEnabled(enabled)` supplies the independent boolean read by `C_CharacterServices.IsLiveRegionCharacterListEnabled`.
- [ ] Mists, Era and Anniversary have the character list, character copy and account copy queries, with the same inputs; their stock `CopyCharacterButton` shows when one is true. They have no key-binding query (no stock caller). Wrath has none.

## Evidence

- VERIFIED: Retail `Blizzard_GlueXML/Blizzard_GlueXML_Mainline.toc:7,33–34` selects `Mainline/CharacterSelect.lua:2529–2532,2598–2601,2690–2695`.
- VERIFIED: Forever `Blizzard_GlueXML/Blizzard_GlueXML.toc:74–80` selects `Camelot/CharacterCopy.lua:73–76,137,227–232`; the common mainline character-select XML defines the original button.
- VERIFIED: The named queries have no matching declaration in either pinned `Blizzard_APIDocumentationGenerated` tree; the selected consumer branches on their truth values.

## Implementation inventory

- `src/c_api/c_character_services.rs` — host-supplied entitlement fields and Rust query producers.

## Tests asserting this spec

- `tests/glue_character_select.rs` — four independent original-copy-tool selectors, each supplied true and false.

## Out of scope

- UNKNOWN: Native eligibility rules and events; source-region retrieval and actual transfer operations remain outside this model.
