# Owned-item identity

A bag item and an equipped item can carry a supplied opaque identity; an item moved to the cursor carries the same identity. Bag pickup, bag placement, ordinary equipment pickup/equip and backpack placement retain it. A split-off stack is a distinct item and does not inherit the source identity. Replacing an item with a newly supplied item does not inherit the replaced identity.

The identity is simulator state, not a native GUID or a persistent server identity. The current item snapshot contains no owned-item GUIDs. Server equip results and identities across session or snapshot reload are outside this contract.

## Tooltip lookup by item ID

- **INFERRED (simulator contract):** `C_TooltipInfo.GetOwnedItemByID` uses a matching bag copy first, then an equipped copy. Retail uses the equipped-slot tooltip; other profiles use the base item tooltip for an equipped copy. With no matching copy, a known catalog ID returns its base tooltip, and an unknown ID returns an Item tooltip table with no lines. This lookup does not establish that a catalog-only item is owned.
- **VERIFIED (R88h280 Q2, Retail 70688):** The native builder searches player storage and builds a bare item request if the search produces no object. **UNKNOWN:** whether that storage search includes equipped slots or bank, mail, or merchant copies, and what the bare request publishes for an unknown ID.
- **VERIFIED (UF83 receipts):** `tests/ui_fix_83.rs` covers an equipped helm and weapon, a known item with no matching copy, and an unknown item ID. These tests do not establish bag-over-equipment precedence or native storage scope.
