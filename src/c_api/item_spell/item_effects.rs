pub(super) use sim_base::c_api::item_spell::item_effects::ItemEffect;
pub(crate) use sim_base::c_api::item_spell::item_effects::LEARN_TRIGGER;
pub(super) use sim_base::c_api::item_spell::item_effects::effects_of;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_base::c_api::item_spell::item_effects::selected_use_effect;
pub(crate) use sim_base::c_api::item_spell::item_effects::selected_use_spell;
pub(crate) use sim_items::c_api::item_spell::item_effects::get_item_spell;
pub(super) use sim_items::c_api::item_spell::item_effects::selected_item_spell;
