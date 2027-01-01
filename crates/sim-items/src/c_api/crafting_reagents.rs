#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use sim_base::c_api::crafting_reagents::CrafterOrderRequest;
pub use sim_base::c_api::crafting_reagents::CraftingInputs;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use sim_base::c_api::crafting_reagents::CraftingOrder;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use sim_base::c_api::crafting_reagents::CraftingOrderDetails;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use sim_base::c_api::crafting_reagents::CraftingOrderReagentInfo;
pub use sim_base::c_api::crafting_reagents::CraftingReagent;
pub use sim_base::c_api::crafting_reagents::CraftingReagentInfo;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use sim_base::c_api::crafting_reagents::CustomerOrderRequest;
pub use sim_base::c_api::crafting_reagents::ItemSlotModification;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use sim_base::c_api::crafting_reagents::NewCraftingOrderInfo;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use sim_base::c_api::crafting_reagents::OrderReward;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use sim_base::c_api::crafting_reagents::OrderSort;
pub use sim_base::c_api::crafting_reagents::ReagentSlotInfo;
pub use sim_base::c_api::crafting_reagents::ReagentSlotSchematic;
pub use sim_base::c_api::crafting_reagents::RegularReagentInfo;
use std::collections::HashMap;

/// Validate a complete allocation before any inventory/order mutation.
/// INFERRED: required-slot quantities use the selected variant's configured
/// requirement; partial required allocations fail, and over-allocation is allowed.
pub(crate) fn validate_allocations(
    slots: &[ReagentSlotSchematic],
    allocations: &[CraftingReagentInfo],
) -> Result<(), String> {
    let mut quantities = HashMap::new();
    for allocation in allocations {
        let slot = slots
            .iter()
            .find(|slot| slot.data_slot_index == allocation.data_slot_index)
            .ok_or_else(|| "unknown crafting data slot".to_string())?;
        if !slot.reagents.contains(&allocation.reagent) || allocation.quantity <= 0 {
            return Err("invalid crafting reagent identity or quantity".into());
        }
        let quantity = quantities.entry(allocation.data_slot_index).or_insert(0i32);
        *quantity = quantity
            .checked_add(allocation.quantity)
            .ok_or("crafting quantity overflow")?;
    }
    for slot in slots.iter().filter(|slot| slot.required) {
        let expected: i32 = allocations
            .iter()
            .filter(|entry| entry.data_slot_index == slot.data_slot_index)
            .map(|entry| slot.quantity_for(entry.reagent))
            .max()
            .unwrap_or(slot.quantity_required);
        if quantities.get(&slot.data_slot_index).copied().unwrap_or(0) < expected {
            return Err("missing required crafting reagent quantity".into());
        }
    }
    Ok(())
}
