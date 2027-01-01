# Owned item context

The item-context queries expose eligibility and presentation records associated with an owned item, not its template ID. The Scrapping Machine exposes the name of the machine in the supplied interaction. Native rules for these decisions remain UNKNOWN.

## What it must do

- [x] INFERRED: `CanScrapItem`, `CanViewItemPowers`, `IsItemCorrupted`, `IsItemCorruptionRelated`, and `IsItemCorruptionResistant` read independent supplied eligibility observations for the occupied location. Two copies of one template can disagree.
- [x] INFERRED: `DoesItemMatchBonusTreeReplacement`, `DoesItemMatchTargetEnchantingSpell`, and `DoesItemMatchTrackJump` publish the matching response only for the supplied pending spell and item identity. An item that fits the [waiting enchantment](spell-targeting-cursor.md) also matches it.
- [x] INFERRED: `GetItemConversionOutputIcon` returns the supplied output icon, or nil when no output is supplied.
- [x] INFERRED: `IsItemSpecificToPlayerClass` checks whether the resident ItemSparse allowable-class mask restricts the item to exactly the current player's class.
- [x] INFERRED: `GetScrappingMachineName` returns the supplied interaction name, including a change between scrapping machines.

VERIFIED: Retail `ItemDocumentation.lua:50,65,139,169,184,397,1423,1438,1453,1544` and `ScrappingMachineUIDocumentation.lua:50` declare these functions. Forever/PTR `ItemDocumentation.lua:50,65,161,191,206,419,1460,1475,1490,1581` and `ScrappingMachineUIDocumentation.lua:50` declare the same names.

## How it works

- [Item identity](owned-item-identity.md)
- [Item interaction](item-interaction-flags.md)
- [Item specialization catalog](item-spec-info.md)

## Implementation inventory

- `src/c_api/item_overlay/owned_context.rs`: supplied item context and catalog class restriction.
- `src/c_api/c_scrapping_machine.rs`: machine name input and query.
- `src/c_api/target_spell.rs`: identity of the pending targeting spell.

## Tests asserting this spec

- `tests/item_conduit_location.rs`: shared profile contract.
- `tests/retail_visible_ui_audit6.rs`: original ItemUtil, scrapping, conversion, paper doll and Great Vault consumers.

## Known gaps (current cycle)

- [ ] UNKNOWN: Native eligibility generation, relationship among corruption predicates and exact classification for multi-class masks.

## Out of scope

Server-side conversion and scrap transactions, spell execution, and generating class restrictions for items absent from the pinned catalog.
