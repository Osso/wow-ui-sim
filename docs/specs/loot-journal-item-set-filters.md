# Loot Journal item-set filters

`C_LootJournal.GetItemSets(classID, specID)` queries the [supplied catalog](../admin-api/loot-journal.md) on Retail and WoW Forever.

## What it must do

- [ ] **INFERRED:** Zero or nil disables each filter independently. Nonzero arguments select exact supplied class and specialization IDs. Preserve supplied order and include unclassified rows only when the active filters permit them.
- [ ] **INFERRED:** Selecting All Classes from either Paladin or Mage in the original Adventure Guide must display the full supplied catalog. Selecting Mage or Warrior must select the corresponding specialization and display only its matching rows. The Paladin item hover must retain the supplied item identity.

## Evidence

**VERIFIED (pinned UI):** Retail `Blizzard_EncounterJournal/Blizzard_EncounterJournal_Mainline.toc:4–8,14–19` selects the original item-set Lua/XML. Forever `Blizzard_EncounterJournal/Blizzard_EncounterJournal.toc:7,15–22` selects the Mainline family through `AllowLoadGameType mainline`. Both `Blizzard_ClassMenu/Blizzard_ClassMenu.lua:1–2,79–94` use zero for the unspecified class and spec; their Mainline `Blizzard_LootJournalItems.lua:20–22,87–97,128–153,253–274` pass the resulting pair to `GetItemSets`. Both `Blizzard_APIDocumentationGenerated/LootJournalDocumentation.lua:27–38` declare nilable numeric selectors.

**UNKNOWN (native):** Exact catalog membership, mixed zero/nil behavior, and return shape for every invalid selector. The independent wildcard rule is inferred from the consumer's sentinel and the existing nil-filter contract, not a native measurement.

## Implementation inventory

- `src/c_api/c_loot_journal.rs`: supplied item-set selection.

## Tests asserting this spec

- `tests/c_loot_journal_item_sets.rs`: original Paladin and Mage dropdown routes, class controls and Retail item hover.
- `tests/c_loot_journal_registration.rs`: exact catalog IDs for zero, nil and nonzero selectors.

## Out of scope

Native catalog population and other Adventure Guide filters.

**INFERRED R88h256:** In Retail Adventure Guide normal wearable armor loot rows, the material label projects the catalog armor subclass, separate from the inventory slot. VERIFIED catalog names: Clasp of Compliance (251102) is Cloth and Custodial Cuffs (251103) is Leather. UNKNOWN: live loot DTO material, eligibility/error flags, and which special slots publish a material. Preserve the existing loot slot filter.
