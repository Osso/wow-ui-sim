use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(super) use sim_quests::c_api::ui_widget_manager::queries::build_widget_info;
use sim_quests::c_api::ui_widget_manager::queries::register_core_queries;
use sim_quests::c_api::ui_widget_manager::queries::register_widget_kinds_third;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = crate::c_api::ensure_namespace(state, "C_UIWidgetManager")?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        super::unit_context::register(state, namespace)?;
    }
    register_core_queries(state, namespace)?;
    register_widget_kinds_first(state)?;
    register_widget_kinds_second(state)?;
    register_widget_kinds_third(state)
}

fn register_widget_kinds_first(state: &mut LuaState) -> LuaResult<()> {
    super::bars::register(state)?;
    super::double_status_bar::register(state)?;
    super::double_state_icon::register(state)?;
    super::double_icon_and_text::register(state)?;
    super::icon_text_and_background::register(state)?;
    super::icon_text_and_currencies::register(state)?;
    super::horizontal_currencies::register(state)?;
    super::item_display::register(state)?;
    super::texture_and_text::register(state)?;
    super::texture_and_text_row::register(state)?;
    super::text_column_row::register(state)?;
    super::spacer::register(state)?;
    Ok(())
}

fn register_widget_kinds_second(state: &mut LuaState) -> LuaResult<()> {
    super::stacked_resource::register(state)?;
    super::scenario_currencies::register(state)?;
    super::zone_control::register(state)?;
    super::capture_zone::register(state)?;
    super::texture_with_animation::register(state)?;
    super::scenario_timer::register(state)?;
    super::unit_power_bar::register(state)?;
    super::fill_up_frames::register(state)?;
    super::map_pin_animation::register(state)?;
    super::tug_of_war::register(state)?;
    super::scenario_delves::register(state)?;
    super::discrete::register(state)?;
    Ok(())
}
