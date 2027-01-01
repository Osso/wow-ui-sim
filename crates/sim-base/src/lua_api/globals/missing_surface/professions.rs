#[cfg(trade_skill_ui_api)]
pub mod concentration;
use crate::lua_api::globals::profession_data;
use crate::lua_api::globals::profession_data::skill_lines::find_line;
use crate::lua_api::globals::profession_data::skill_lines::opened_child;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::table_get;
use crate::lua_api::script_helpers::{fire_named_event_state, protected_lua_pcall_state};
use crate::lua_api::state_types::crafting::{CraftingState, RecipeSource};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// The skill list changed, and with it the spells of the profession in the spell book (INFERRED).
pub fn publish_profession_change(state: &mut LuaState) {
    fire_named_event_state(state, "SKILL_LINES_CHANGED", &[]);
    fire_named_event_state(state, "SPELLS_CHANGED", &[]);
}

pub fn abandon_profession_impl(state: &mut LuaState, skill_line_id: i32) {
    let mut sim = match borrow_state_mut(state) {
        Ok(s) => s,
        Err(_) => return,
    };
    sim.crafting.unlearned_profession_ids.insert(skill_line_id);
    sim.usability_watch.mark_dirty();
    if sim.crafting.active_base_profession_id == Some(skill_line_id) {
        sim.crafting.active_base_profession_id = None;
        sim.crafting.data_source_change = None;
    }
    sim.crafting.saved_child_lines.remove(&skill_line_id);
    let selected = sim.crafting.selected_profession_id.and_then(find_line);
    if selected.is_some_and(|line| line.base.skill_line_id == skill_line_id) {
        sim.crafting.selected_profession_id = None;
    }
}

pub fn open_trade_skill_for_skill_line(
    state: &mut LuaState,
    skill_line_id: i32,
) -> LuaResult<bool> {
    borrow_state_mut(state)?.crafting.recipe_source = RecipeSource::Player;
    open_window(state, skill_line_id)
}

pub fn open_window(state: &mut LuaState, skill_line_id: i32) -> LuaResult<bool> {
    if let Some(opened) = open_classic_window(state, skill_line_id)? {
        return Ok(opened);
    }
    let Some(profession) = profession_data::get_profession(skill_line_id) else {
        return Ok(false);
    };
    if crate::client_profile::ACTIVE.uses_retail_model() {
        // VERIFIED (simulator): OpenTradeSkill and profession-spell redirection share this helper.
        // INFERRED: mapping this helper to the native initialization clear is a model assumption.
        borrow_state_mut(state)?.recipe_rank_tooltip_cache.clear();
    }

    start_session(&mut borrow_state_mut(state)?.crafting, profession);
    ensure_professions_frame_loaded(state);
    fire_named_event_state(state, "TRADE_SKILL_LIST_UPDATE", &[]);
    show_professions_frame(state);
    // INFERRED: the selected Camelot ProfessionsFrame.lua:212–218 uses this
    // event to switch from the profession book to the active crafting page.
    fire_named_event_state(state, "TRADE_SKILL_SHOW", &[]);
    fire_named_event_state(state, "TRADE_SKILL_NAME_UPDATE", &[]);
    Ok(true)
}

/// VERIFIED on Retail and Forever (clean-room answer 159, A.2): to open the active profession again
/// does not change the selected line, or the missing one.
fn start_session(crafting: &mut CraftingState, base: &'static profession_data::ProfessionInfo) {
    // This open publishes its own list update.
    let pending = crafting.data_source_change.take().is_some();
    let keeps_line = match crafting.selected_profession_id {
        // A pending change still has to choose the line.
        Some(0) => !pending,
        id => id
            .and_then(find_line)
            .is_some_and(|line| line.base.skill_line_id == base.skill_line_id),
    };
    if keeps_line && crafting.active_base_profession_id == Some(base.skill_line_id) {
        return;
    }
    // INFERRED: this open applies its data source change in the call.
    crafting.source_counter += 1;
    crafting.selected_profession_id = Some(opened_line(crafting, base));
    crafting.active_base_profession_id = Some(base.skill_line_id);
}

/// The line that an open of `base` selects, 0 for none.
///
/// VERIFIED on Retail and Forever, INFERRED on PTR, for a recipe of another profession (clean-room
/// answer 232): without a candidate the child is 0, not the profession. INFERRED: the same for
/// `OpenTradeSkill`. The Classic clients have no child lines and keep the profession.
pub fn opened_line(
    crafting: &CraftingState,
    base: &'static profession_data::ProfessionInfo,
) -> i32 {
    let without_candidate = if crate::client_profile::ACTIVE.shares_retail_12_api() {
        0
    } else {
        base.skill_line_id
    };
    opened_child(crafting, base).map_or(without_candidate, |line| line.id)
}

/// Mists opens the TradeSkillFrame also for a profession without recipes here.
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
fn has_classic_window(skill_line_id: i32) -> bool {
    use crate::c_api::classic_professions::catalog;
    catalog::profession_name(skill_line_id as u32).is_some()
        || (cfg!(feature = "client-mists")
            && profession_data::get_profession(skill_line_id).is_some())
}

/// The Classic clients open their own windows for the modeled professions.
/// Returns `None` for other skill lines.
fn open_classic_window(state: &mut LuaState, skill_line_id: i32) -> LuaResult<Option<bool>> {
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    {
        use crate::lua_api::globals::real::classic_profession_values::open_window;
        if has_classic_window(skill_line_id) {
            {
                let mut sim = borrow_state_mut(state)?;
                sim.crafting.selected_profession_id = Some(skill_line_id);
                sim.crafting.active_base_profession_id = Some(skill_line_id);
            }
            open_window(state, skill_line_id as u32)?;
            return Ok(Some(true));
        }
    }
    let _ = (state, skill_line_id);
    Ok(None)
}

pub fn ensure_professions_frame_loaded(state: &mut LuaState) {
    if !matches!(
        LuaApiMut::get_global_val(state, "ProfessionsFrame"),
        Val::Nil
    ) {
        return;
    }
    call_global_function(state, "ProfessionsFrame_LoadUI", &[]);
}

pub fn show_professions_frame(state: &mut LuaState) {
    let frame = LuaApiMut::get_global_val(state, "ProfessionsFrame");
    if matches!(frame, Val::Nil) {
        return;
    }

    let show_ui_panel = LuaApiMut::get_global_val(state, "ShowUIPanel");
    if matches!(show_ui_panel, Val::Function(_)) {
        let _ = protected_lua_pcall_state(state, show_ui_panel, &[frame]);
        return;
    }

    let show_method = table_get(state, frame, "Show");
    if matches!(show_method, Val::Function(_)) {
        let _ = protected_lua_pcall_state(state, show_method, &[frame]);
    }
}

fn call_global_function(state: &mut LuaState, name: &str, args: &[Val]) {
    let function = LuaApiMut::get_global_val(state, name);
    if !matches!(function, Val::Function(_)) {
        return;
    }
    let _ = protected_lua_pcall_state(state, function, args);
}

pub fn is_profession_unlearned(state: &LuaState, skill_line_id: i32) -> bool {
    borrow_state(state)
        .map(|s| s.crafting.unlearned_profession_ids.contains(&skill_line_id))
        .unwrap_or(false)
}

/// `PROFESSIONS` indices of the two learned primaries; survivors fill from slot 1.
pub fn primary_profession_indices(state: &LuaState) -> [Option<usize>; 2] {
    let mut primaries = profession_data::PROFESSIONS
        .iter()
        .enumerate()
        .filter(|(_, profession)| !is_profession_unlearned(state, profession.skill_line_id))
        .map(|(index, _)| index);
    [primaries.next(), primaries.next()]
}

/// Skill lines of the first and second primary professions.
pub fn primary_profession_skill_lines(state: &LuaState) -> [Option<i32>; 2] {
    primary_profession_indices(state)
        .map(|index| index.map(|index| profession_data::PROFESSIONS[index].skill_line_id))
}
