//! State-backed pet action-bar globals consumed by `Blizzard_ActionBar/Shared/PetActionBar.lua`.
//!
//! Modern profiles keep the live API shape below. Wrath projects the same
//! supplied records to its native seven-value name/subtext/texture tuple;
//! see `docs/specs/wrath-action-callback-queries.md`.
//!
//! Modern API shape:
//!
//! - `GetPetActionInfo(index)` → 9-tuple
//!   `(name, texture, isToken, isActive, autoCastAllowed, autoCastEnabled,
//!   spellID, _unused, passive)`. Empty slots return
//!   `(nil, nil, false, false, false, false, nil, false, false)` to match
//!   the bootstrap stub's previous shape. PTR and Forever return no values.
//! - `GetPetActionCooldown(index)` → `(start, duration, enable)` from
//!   `slot.cooldown`. Missing entries report `(0, 0, 1)`.
//! - `GetPetActionSlotUsable(index)` → true for bound pet action slots.
//! - `CastPetAction(index, target?)` → gives the command of an order or stance
//!   slot; toggles `is_active` on another slot. Both fire `PET_BAR_UPDATE`.
//!   Out-of-range / passive slots no-op.
//! - `TogglePetAutocast(index)` → flips `auto_cast_enabled` on the indexed
//!   slot if `auto_cast_allowed`; fires `PET_BAR_UPDATE`.
//! - `CancelPetPossess()` → clears the active flag on every slot, fires
//!   `PET_BAR_UPDATE`. Possession state itself is not modeled.
//! - `PetHasActionBar()` → true when any slot has `has_action = true`.
//! - `GetPetIcon()` → the current summoned pet portrait texture, or nil.
//! - `HasPetUI()` → `(hasPetUI, isHunterPet)` from the pet and its action slots.
//!
//! The `runtime_surface_bootstrap.lua` `if ... == nil` guards on
//! `GetPetActionInfo`, `GetPetActionCooldown` and `PetHasActionBar` are
//! now no-ops — registration here runs before the bootstrap script.

pub mod change;

/// Stable slot of the current pet: 1 on Mists, Era and Anniversary (`Classic/PetStable.xml:42`),
/// 0 on the other clients.
pub const CURRENT_PET_SLOT: u32 = if cfg!(classic_client_api) { 1 } else { 0 };
