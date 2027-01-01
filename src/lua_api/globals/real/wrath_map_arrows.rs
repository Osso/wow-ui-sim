//! The player arrows of the 3.3.5 maps: models that the client creates and owns. Model rendering is
//! not supported, so each arrow also shows the minimap arrow texture (INFERRED).
use crate::lua_api::globals::create_frame::create_frame_instance;
use crate::lua_api::globals::real::wrath_legacy_state::PlayerArrows;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, extract_frame_id, frame_ref,
};
use crate::lua_bridge::stack_val;
use crate::widget::WidgetType;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};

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

/// One map: its creator function and the names of the arrow and of the effect around it.
struct Map {
    creator: &'static str,
    arrow: &'static str,
    effect: &'static str,
}

const MINI_MAP: Map = Map {
    creator: "CreateMiniWorldMapArrowFrame",
    arrow: "PlayerMiniArrowFrame",
    effect: "PlayerMiniArrowEffectFrame",
};
const WORLD_MAP: Map = Map {
    creator: "CreateWorldMapArrowFrame",
    arrow: "PlayerArrowFrame",
    effect: "PlayerArrowEffectFrame",
};
const TEXTURE: &str = "Interface\\Minimap\\MinimapArrow";
/// INFERRED: side of the arrow, and its distance over the frame level of the map.
const SIDE: f64 = 32.0;
const LEVELS_ABOVE_MAP: i32 = 20;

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

fn arrows(state: &LuaState, map: &Map) -> LuaResult<Option<PlayerArrows>> {
    Ok(borrow_state(state)?
        .wrath_legacy
        .map_arrows
        .get(map.arrow)
        .copied())
}

/// `Position…ArrowFrame(point, relativeTo, relativePoint, x, y)`.
fn position_arrows(state: &mut LuaState, map: &Map) -> LuaResult<u32> {
    let place: Vec<Val> = (1..=5).map(|index| stack_val(state, index)).collect();
    let Some(arrows) = arrows(state, map)? else {
        return Ok(0);
    };
    for id in [arrows.arrow, arrows.effect] {
        call(state, id, "ClearAllPoints", &[])?;
        call(state, id, "SetPoint", &place)?;
    }
    Ok(0)
}

fn show_arrows(state: &mut LuaState, map: &Map) -> LuaResult<u32> {
    let method = if stack_val(state, 1).is_truthy() {
        "Show"
    } else {
        "Hide"
    };
    let Some(arrows) = arrows(state, map)? else {
        return Ok(0);
    };
    for id in [arrows.arrow, arrows.effect] {
        call(state, id, method, &[])?;
    }
    Ok(0)
}

/// The arrows point to the direction of the player.
fn turn_arrows(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let facing = sim.player.facing.unwrap_or(0.0) as f32;
    let arrows: Vec<PlayerArrows> = sim.wrath_legacy.map_arrows.values().copied().collect();
    for arrow in arrows {
        if let Some(texture) = sim.widgets.get_mut_visual(arrow.texture) {
            texture.rotation = facing;
        }
    }
    Ok(0)
}

fn call(state: &mut LuaState, id: u64, method: &str, arguments: &[Val]) -> LuaResult<Val> {
    let object = frame_ref(state, id)?;
    let key = Val::Str(state.gc.intern_string(method.as_bytes()));
    let function = state.gettable(object, key)?;
    call_function_state(state, function, &[&[object], arguments].concat())
}

fn add_texture(state: &mut LuaState, arrow: u64) -> LuaResult<u64> {
    let layer = create_string(state, "OVERLAY");
    let texture = call(state, arrow, "CreateTexture", &[Val::Nil, layer])?;
    let id = extract_frame_id(state, texture).expect("new texture");
    call(state, id, "SetAllPoints", &[])?;
    let file = create_string(state, TEXTURE);
    call(state, id, "SetTexture", &[file])?;
    Ok(id)
}

fn resolve_parent(state: &LuaState, creator: &str) -> LuaResult<u64> {
    let wrong_type = || runtime_error(format!("{creator}(): Wrong object type, expected frame"));
    let value = stack_val(state, 1);
    let Val::Table(reference) = value else {
        return Err(runtime_error(format!("Usage: {creator}(parent)")));
    };
    let identity = state.gc.tables.get(reference).map(|table| table.get_int(0));
    if matches!(identity, None | Some(Val::Nil)) {
        return Err(runtime_error(format!(
            "{creator}(): Couldn't find 'this' in parent object"
        )));
    }
    let id = extract_frame_id(state, value).ok_or_else(wrong_type)?;
    let sim = borrow_state(state)?;
    let frame = sim.widgets.get(id).ok_or_else(wrong_type)?;
    if matches!(
        frame.widget_type,
        WidgetType::Texture | WidgetType::FontString | WidgetType::Line
    ) {
        return Err(wrong_type());
    }
    Ok(id)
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
