//! The player arrows of the 3.3.5 maps: models that the client creates and owns. Model rendering is
//! not supported, so each arrow also shows the minimap arrow texture (INFERRED).
use crate::lua_api::globals::create_frame::create_frame_instance;
use crate::lua_api::globals::real::wrath_legacy_state::PlayerArrows;
use crate::lua_api::methods::borrow_state_mut;
use crate::widget::WidgetType;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::RustFn;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_system::lua_api::globals::real::wrath_map_arrows::LEVELS_ABOVE_MAP;
use sim_system::lua_api::globals::real::wrath_map_arrows::MINI_MAP;
use sim_system::lua_api::globals::real::wrath_map_arrows::Map;
use sim_system::lua_api::globals::real::wrath_map_arrows::SIDE;
use sim_system::lua_api::globals::real::wrath_map_arrows::WORLD_MAP;
use sim_system::lua_api::globals::real::wrath_map_arrows::add_texture;
use sim_system::lua_api::globals::real::wrath_map_arrows::arrows;
use sim_system::lua_api::globals::real::wrath_map_arrows::call;
use sim_system::lua_api::globals::real::wrath_map_arrows::position_arrows;
use sim_system::lua_api::globals::real::wrath_map_arrows::resolve_parent;
use sim_system::lua_api::globals::real::wrath_map_arrows::show_arrows;
use sim_system::lua_api::globals::real::wrath_map_arrows::turn_arrows;

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("CreateMiniWorldMapArrowFrame", |state| {
        create_arrows(state, &MINI_MAP)
    }),
    ("CreateWorldMapArrowFrame", |state| {
        create_arrows(state, &WORLD_MAP)
    }),
    ("PositionMiniWorldMapArrowFrame", |state| {
        position_arrows(state, &MINI_MAP)
    }),
    ("PositionWorldMapArrowFrame", |state| {
        position_arrows(state, &WORLD_MAP)
    }),
    ("ShowMiniWorldMapArrowFrame", |state| {
        show_arrows(state, &MINI_MAP)
    }),
    ("ShowWorldMapArrowFrame", |state| {
        show_arrows(state, &WORLD_MAP)
    }),
    ("UpdateWorldMapArrowFrames", turn_arrows),
];

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    FUNCTIONS
        .iter()
        .try_for_each(|&(name, function)| LuaApiMut::register_function(lua, name, function))
}

fn create_arrows(state: &mut LuaState, map: &Map) -> LuaResult<u32> {
    let parent = resolve_parent(state, map.creator)?;
    if arrows(state, map)?.is_some() {
        return Ok(0);
    }
    let arrow = create_arrow(state, parent, map.arrow)?;
    let effect = create_arrow(state, parent, map.effect)?;
    let texture = add_texture(state, arrow)?;
    let arrows = PlayerArrows {
        arrow,
        effect,
        texture,
    };
    borrow_state_mut(state)?
        .wrath_legacy
        .map_arrows
        .insert(map.arrow, arrows);
    Ok(0)
}

fn create_arrow(state: &mut LuaState, parent: u64, name: &str) -> LuaResult<u64> {
    let id = create_frame_instance(
        state,
        WidgetType::Model,
        "Model",
        Some(name.to_owned()),
        Some(parent),
        true,
        None,
    )?;
    let level = {
        let mut sim = borrow_state_mut(state)?;
        let level = sim.widgets.get(parent).map_or(0, |map| map.frame_level);
        let arrow = sim.widgets.get_mut(id).expect("new model frame");
        arrow.model_state_mut().model_path = Some("MinimapArrow.mdx".to_owned());
        level + LEVELS_ABOVE_MAP
    };
    call(state, id, "SetSize", &[Val::Num(SIDE), Val::Num(SIDE)])?;
    call(state, id, "SetFrameLevel", &[Val::Num(f64::from(level))])?;
    call(state, id, "Hide", &[])?;
    Ok(id)
}
