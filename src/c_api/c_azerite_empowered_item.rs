//! `C_AzeriteEmpoweredItem` — surface read by `Blizzard_AzeriteRespecUI`
//! (respec flow) and `Blizzard_AzeriteUI` (panel flow). Backed by
//! `state.azerite_empowered`.
//!
//! Respec-flow methods:
//! - `CloseAzeriteEmpoweredItemRespec(itemLocation?)` — records the
//!   request. `UIPanelWindows.showFailedFunc` calls it. No client has an event for it.
//! - `GetAzeriteEmpoweredItemRespecCost() → number` — returns
//!   `state.azerite_empowered.respec_cost` (copper). Drives
//!   `AzeriteRespecMixin:RefreshCostFrame`.
//! - `IsAzeriteEmpoweredItem(itemLocation) → bool` — true when the
//!   resolved item id is in `state.azerite_empowered.empowered_items`.
//!   Accepts both the test-shape `{itemID = N}` and the canonical
//!   `ItemLocationMixin` shapes (`{bagID, slotIndex}` and
//!   `{equipmentSlotIndex}`).
//! - `ConfirmAzeriteEmpoweredItemRespec(itemLocation)` — records the
//!   location on `last_confirmed_respec` and clears the resolved
//!   item's `selections` entry, then fires
//!   `AZERITE_EMPOWERED_ITEM_SELECTION_UPDATED` with the same location.
//!   No-op when the location is nil or not a table (mirrors the addon's
//!   nil-cursor case).
//!
//! Panel-flow methods:
//! - `GetPowerText(itemLocation, powerID, level) → {name, description}|nil`
//!   — looks up `state.azerite_empowered.power_text` keyed by
//!   `(itemID, powerID, level)`. Returns nil when not seeded; the
//!   addon's tooltip path only reaches it after seeding.
//! - `IsHeartOfAzerothEquipped() → bool` — returns
//!   `state.azerite_empowered.heart_equipped`. Drives
//!   `AzeriteEmpoweredItemPowerMixin:Update`.
//! - `IsPowerAvailableForSpec(powerID, specID) → bool` — looks up
//!   `state.azerite_empowered.spec_available`; defaults to true so
//!   panels show powers as available unless seeded false.
//! - `SelectPower(itemLocation, powerID) → bool` — appends `powerID`
//!   to `state.azerite_empowered.selections[itemLocation]` and fires
//!   `AZERITE_EMPOWERED_ITEM_SELECTION_UPDATED`. Returns false when
//!   the location can't be resolved to an item id.

pub(crate) use sim_items::c_api::c_azerite_empowered_item::register_c_azerite_empowered_item_surface;
pub mod catalog;
