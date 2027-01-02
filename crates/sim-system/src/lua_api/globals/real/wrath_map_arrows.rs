use crate::lua_api::globals::real::wrath_legacy_state::PlayerArrows;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, extract_frame_id, frame_ref,
};
use crate::lua_bridge::stack_val;
use crate::widget::WidgetType;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

/// One map: its creator function and the names of the arrow and of the effect around it.
pub struct Map {
    pub creator: &'static str,
    pub arrow: &'static str,
    pub effect: &'static str,
}

pub const MINI_MAP: Map = Map {
    creator: "CreateMiniWorldMapArrowFrame",
    arrow: "PlayerMiniArrowFrame",
    effect: "PlayerMiniArrowEffectFrame",
};
pub const WORLD_MAP: Map = Map {
    creator: "CreateWorldMapArrowFrame",
    arrow: "PlayerArrowFrame",
    effect: "PlayerArrowEffectFrame",
};
const TEXTURE: &str = "Interface\\Minimap\\MinimapArrow";
/// INFERRED: side of the arrow, and its distance over the frame level of the map.
pub const SIDE: f64 = 32.0;
pub const LEVELS_ABOVE_MAP: i32 = 20;

pub fn arrows(state: &LuaState, map: &Map) -> LuaResult<Option<PlayerArrows>> {
    Ok(borrow_state(state)?
        .wrath_legacy
        .map_arrows
        .get(map.arrow)
        .copied())
}

/// `Position…ArrowFrame(point, relativeTo, relativePoint, x, y)`.
pub fn position_arrows(state: &mut LuaState, map: &Map) -> LuaResult<u32> {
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

pub fn show_arrows(state: &mut LuaState, map: &Map) -> LuaResult<u32> {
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
pub fn turn_arrows(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn call(state: &mut LuaState, id: u64, method: &str, arguments: &[Val]) -> LuaResult<Val> {
    let object = frame_ref(state, id)?;
    let key = Val::Str(state.gc.intern_string(method.as_bytes()));
    let function = state.gettable(object, key)?;
    call_function_state(state, function, &[&[object], arguments].concat())
}

pub fn add_texture(state: &mut LuaState, arrow: u64) -> LuaResult<u64> {
    let layer = create_string(state, "OVERLAY");
    let texture = call(state, arrow, "CreateTexture", &[Val::Nil, layer])?;
    let id = extract_frame_id(state, texture).expect("new texture");
    call(state, id, "SetAllPoints", &[])?;
    let file = create_string(state, TEXTURE);
    call(state, id, "SetTexture", &[file])?;
    Ok(id)
}

pub fn resolve_parent(state: &LuaState, creator: &str) -> LuaResult<u64> {
    let wrong_type = || runtime_error(format!("{creator}(): Wrong object type, expected frame"));
    let value = stack_val(state, 1);
    let Val::Table(reference) = value else {
        return Err(plain_usage_error(
            state,
            &format!("Usage: {creator}(parent)"),
        ));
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
