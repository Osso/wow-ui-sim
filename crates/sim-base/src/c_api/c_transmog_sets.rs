pub mod catalog;
#[cfg(any(feature = "client-mists", feature = "client-retail"))]
pub use catalog::TransmogSetInfo;
#[cfg(any(feature = "client-mists", feature = "client-retail"))]
pub use catalog::TransmogSetItemInfo;
#[cfg(any(feature = "client-mists", feature = "client-retail"))]
pub use catalog::TransmogSetPrimaryAppearanceInfo;
pub use catalog::TransmogSets;

/// `invType` of a Lua appearance source row is `Enum.InventoryType` plus this offset, and
/// `C_Transmog.GetSlotForInventoryType` and `EJ_GetInvTypeSortOrder` subtract it. VERIFIED
/// (answers 462 and 463) on Retail, PTR, Forever and Mists; INFERRED for Era and Anniversary.
pub const ROW_INVENTORY_TYPE_OFFSET: i32 = 1;

/// The inventory slot, counted from 1, that shows an `Enum.InventoryType` in the wardrobe
/// (answer 462). Thrown (25) has no slot (INFERRED).
#[cfg(collections_api)]
pub fn inventory_slot_for_type(inventory_type: i32) -> Option<i32> {
    Some(match inventory_type {
        1 | 3..=10 | 19 => inventory_type,
        20 => 5,                      // Robe
        16 => 15,                     // Cloak
        13 | 15 | 17 | 21 | 26 => 16, // Main hand
        14 | 22 | 23 => 17,           // Off hand
        _ => return None,
    })
}
