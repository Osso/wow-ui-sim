use super::use_requirement_lines::has_skill;
use crate::items;
use crate::lua_api::SimState;
use crate::lua_api::globals::missing_surface::traits::player_spec_id;
use crate::lua_api::methods::borrow_state;
use crate::spell_description_resolver::resolve_spell_description;
use crate::spell_descriptions::client_spell_description;
use crate::use_requirements;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_data_profile::item_set_table::{ItemSet, SetBonus, item_set};
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_set_lines::ShownSet;
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_set_lines::append_bonuses;
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_set_lines::append_pieces;
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_set_lines::append_title;
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_set_lines::shown_pieces;

/// The set, its pieces and its bonuses. An item without a set adds no row.
pub(super) fn append_item_set_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
) -> LuaResult<()> {
    let set_id = items::item_set(item_id);
    let Some(set) = item_set(set_id) else {
        return Ok(());
    };
    let shown = shown_set(&*borrow_state(state)?, set_id, &set);
    let worn = shown.pieces.iter().filter(|(_, is_worn)| *is_worn).count();
    append_title(state, tooltip, &shown, worn)?;
    append_pieces(state, tooltip, &shown);
    append_bonuses(state, tooltip, &shown, worn)
}

fn shown_set(sim: &SimState, set_id: u32, set: &ItemSet) -> ShownSet {
    let specialization = player_spec_id(sim).unwrap_or_default();
    let is_for_player = |bonus: &&SetBonus| {
        bonus.specialization == 0 || u32::from(bonus.specialization) == specialization
    };
    let own: Vec<_> = set.bonuses.iter().filter(is_for_player).collect();
    let lacks_specialization = own.is_empty() && !set.bonuses.is_empty();
    // Without this check a classic client would show the Retail text of a spell that it lacks.
    let has_text = |bonus: &&SetBonus| client_spell_description(bonus.spell).is_some();
    let bonuses = own
        .into_iter()
        .filter(has_text)
        .map(|bonus| (resolve_spell_description(sim, bonus.spell), bonus.pieces));
    ShownSet {
        name: set.name,
        is_legacy: set.is_legacy,
        skill: use_requirements::of_set(set_id).map(|skill| {
            let is_met = has_skill(sim, &skill);
            (skill, is_met)
        }),
        pieces: shown_pieces(sim, set_id, &set.pieces),
        bonuses: bonuses.collect(),
        lacks_specialization,
    }
}
