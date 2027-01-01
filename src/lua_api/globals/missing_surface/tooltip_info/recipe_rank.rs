//! Shared composition for `GetRecipeRankInfo`.

use sim_items::lua_api::globals::missing_surface::tooltip_info::recipe_rank::PreparedRank;
use sim_items::lua_api::globals::missing_surface::tooltip_info::recipe_rank::PreparedRecipeRankInfo;
use sim_items::lua_api::globals::missing_surface::tooltip_info::recipe_rank::RECIPE_LABEL_SEPARATOR;
use sim_items::lua_api::globals::missing_surface::tooltip_info::recipe_rank::TOOLTIP_TYPE_RECIPE_RANK_INFO;
use sim_items::lua_api::globals::missing_surface::tooltip_info::recipe_rank::description_colors;
use sim_items::lua_api::globals::missing_surface::tooltip_info::recipe_rank::find_base_recipe;
use sim_items::lua_api::globals::missing_surface::tooltip_info::recipe_rank::prepare_tooltip_lines;
use sim_items::lua_api::globals::missing_surface::tooltip_info::recipe_rank::publish_tooltip_lines;
use std::collections::HashSet;

use crate::c_api::recipe_rank_tooltip::RecipeRankTooltipCache;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn build_recipe_rank_info(
    state: &mut LuaState,
    recipe_id: i32,
    rank: i32,
) -> LuaResult<Option<Val>> {
    let prepared = {
        let sim = borrow_state(state)?;
        prepare_recipe_rank_info(&sim, recipe_id)
    };
    let Some(prepared) = prepared else {
        return Ok(None);
    };
    // INFERRED: missing color globals make this simulator producer miss.
    let Some((normal_color, disabled_color)) = description_colors(state) else {
        return Ok(None);
    };
    let lines = prepare_tooltip_lines(state, prepared, rank, normal_color, disabled_color)?;
    let tooltip = super::compose_tooltip(
        state,
        TOOLTIP_TYPE_RECIPE_RANK_INFO,
        Some(f64::from(recipe_id)),
    );
    publish_tooltip_lines(state, tooltip, lines);
    Ok(Some(tooltip))
}

fn prepare_recipe_rank_info(sim: &SimState, recipe_id: i32) -> Option<PreparedRecipeRankInfo> {
    // INFERRED: this host model treats a missing parent record or base spell as producer failure.
    let (base_id, base_record) = find_base_recipe(&sim.recipe_rank_tooltip_cache, recipe_id)?;
    let base_name = crate::spell_lookup::get_spell_name(base_record.spell_id)?;
    let title = match base_record.label.as_deref() {
        Some(label) => format!("{label}{RECIPE_LABEL_SEPARATOR}{base_name}"),
        None => base_name.to_owned(),
    };
    let ranks = collect_rank_rows(sim, &sim.recipe_rank_tooltip_cache, base_id)?;
    Some(PreparedRecipeRankInfo { title, ranks })
}

fn collect_rank_rows(
    sim: &SimState,
    cache: &RecipeRankTooltipCache,
    base_id: i32,
) -> Option<Vec<PreparedRank>> {
    // INFERRED: cycles/missing successors stop traversal; ranks start at one, empty descriptions
    // are omitted, and an empty chain is a miss.
    let mut ranks = Vec::new();
    let mut current_id = base_id;
    let mut visited = HashSet::new();
    loop {
        if !visited.insert(current_id) {
            break;
        }
        let Some(record) = cache.get(current_id) else {
            break;
        };
        if !crate::spell_lookup::spell_exists(record.spell_id) {
            break;
        }
        let description =
            crate::spell_description_resolver::resolve_spell_description(sim, record.spell_id);
        let number = i32::try_from(ranks.len() + 1).ok()?;
        ranks.push(PreparedRank {
            number,
            description: (!description.is_empty()).then_some(description),
            next_rank_source: record.next_rank_source.clone(),
        });
        if record.next_recipe_id <= 0 {
            break;
        }
        current_id = record.next_recipe_id;
    }
    (!ranks.is_empty()).then_some(ranks)
}
