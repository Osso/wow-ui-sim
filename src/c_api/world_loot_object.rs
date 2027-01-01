//! Host-supplied world loot state; unobserved behavior is simulator policy.
use crate::lua_api::WowLuaEnv;
pub use sim_base::c_api::world_loot_object::WorldLootObject;
pub use sim_base::c_api::world_loot_object::WorldLootObjects;
pub(crate) use sim_items::c_api::world_loot_object::register;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_items::c_api::world_loot_object::register_global;

impl WowLuaEnv {
    /// Replace a GUID's record before notifying listeners synchronously.
    pub fn supply_world_loot_object(
        &self,
        guid: &str,
        object: WorldLootObject,
    ) -> crate::Result<()> {
        let equippable_changed;
        {
            let mut sim = self.state.borrow_mut();
            let previous = sim.world_loot_objects.objects.get(guid);
            let is_equippable = |value: &WorldLootObject| {
                value.unit_token == "player" && matches!(value.inventory_type, 31 | 32)
            };
            equippable_changed = previous != Some(&object)
                && (is_equippable(&object) || previous.is_some_and(is_equippable));
            sim.world_loot_objects
                .objects
                .retain(|key, value| key == guid || value.unit_token != object.unit_token);
            if object.under_cursor {
                for existing in sim.world_loot_objects.objects.values_mut() {
                    existing.under_cursor = false;
                }
            }
            sim.world_loot_objects
                .objects
                .insert(guid.to_owned(), object);
        }
        self.fire_event_with_args("WORLD_LOOT_OBJECT_INFO_UPDATED", &[self.lua_string(guid)])?;
        if equippable_changed {
            self.fire_event_with_args("PLAYER_EQUIPED_SPELLS_CHANGED", &[])?;
        }
        Ok(())
    }
}
