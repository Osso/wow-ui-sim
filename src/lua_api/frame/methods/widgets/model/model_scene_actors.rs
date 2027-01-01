use super::super::shared::opt_string;
use crate::lua_api::globals::create_frame::validate_optional_child_template;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_api::methods::frame_ref;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(super) use sim_base::lua_api::frame::methods::widgets::model::model_scene_actors::scene_get_view_insets;
pub(super) use sim_base::lua_api::frame::methods::widgets::model::model_scene_actors::scene_set_view_insets;
use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::actor_handlers_in_order;
use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::create_actor_frame;
use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::queue_unknown_actor_script;
use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::register_actor_in_scene;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::scene_clear_scene;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::scene_get_actor_at_index;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::scene_get_actor_by_tag;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::scene_get_allow_overlapped_models;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::scene_get_num_actors;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::scene_get_player_actor;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::scene_set_reset_callback;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::scene_take_actor;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::model_scene_actors::scene_transition_to_model_scene_id;

pub(super) fn scene_create_actor(state: &mut LuaState) -> LuaResult<u32> {
    crate::lua_api::warnings::begin_warning_operation_state(state)?;
    let result = scene_create_actor_inner(state);
    crate::lua_api::warnings::finish_warning_operation_state(state)?;
    result
}

fn scene_create_actor_inner(state: &mut LuaState) -> LuaResult<u32> {
    let scene_id = frame_id_from_stack(state, 1)?;
    let name = opt_string(state, 2);
    let template_name = Option::<String>::from_stack(state, 3)?;
    let actor_template = template_name
        .as_deref()
        .filter(|name| !name.trim().is_empty())
        .and_then(crate::xml::get_actor_template);
    let template_name = if actor_template.is_some() {
        None
    } else {
        validate_optional_child_template(state, template_name.as_deref())?
    };
    let tag = name.clone();
    let actor_id = create_actor_frame(state, scene_id, name)?;
    apply_actor_template_choice(state, actor_id, template_name, actor_template)?;
    register_actor_in_scene(state, scene_id, actor_id, tag)?;
    let actor = frame_ref(state, actor_id)?;
    state.push(actor);
    Ok(1)
}

fn apply_actor_template_choice(
    state: &mut LuaState,
    actor_id: u64,
    template_name: Option<&str>,
    actor_template: Option<crate::xml::ActorXml>,
) -> LuaResult<()> {
    if let Some(template) = actor_template {
        return apply_actor_template(state, actor_id, &template);
    }
    if let Some(template_name) = template_name {
        crate::lua_api::globals::create_frame::apply_runtime_template_chain(
            state,
            actor_id,
            Some(template_name),
            true,
        )?;
    }
    Ok(())
}

fn apply_actor_template(
    state: &mut LuaState,
    actor_id: u64,
    template: &crate::xml::ActorXml,
) -> LuaResult<()> {
    let source = crate::lua_api::globals::create_frame::declaration_source(
        state,
        template.declaration_taint.as_deref(),
        false,
    )?;
    crate::loader::stack_taint::with_source(state, source.as_deref(), |state| {
        crate::lua_api::globals::create_frame::apply_frame_mixins(
            state,
            actor_id,
            template.mixin.as_deref(),
        )?;
        let Some(scripts) = template.scripts.as_ref() else {
            return Ok(());
        };
        apply_actor_handlers(state, actor_id, scripts, &actor_handlers_in_order(scripts))
    })?;
    crate::lua_api::globals::create_frame::fire_template_on_load(state, actor_id)
}

fn apply_actor_handlers(
    state: &mut LuaState,
    actor_id: u64,
    scripts: &crate::xml::ScriptsXml,
    handlers: &[&'static str],
) -> LuaResult<()> {
    for handler in handlers {
        if crate::lua_api::globals::create_frame::is_actor_script_handler(handler) {
            let filtered = scripts.handler_scripts(handler);
            crate::lua_api::globals::create_frame::apply_actor_scripts(state, actor_id, &filtered)?;
        } else if crate::xml::has_script_type(handler) {
            queue_unknown_actor_script(state, handler, scripts.handler_count(handler));
        }
    }
    Ok(())
}
