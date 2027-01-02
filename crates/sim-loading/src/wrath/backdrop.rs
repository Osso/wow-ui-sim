//! Wrath frame backdrops. Later clients moved them to `BackdropTemplate`.
//!
//! `SetBackdrop` and the XML `<Backdrop>` element write the same widget state.

use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;
use std::cell::RefCell;
use std::rc::Rc;

use crate::loader::xml_color::widget_color;
use crate::lua_api::SimState;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, frame_id_from_stack, table_get,
    table_set_static, val_to_string,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::widget::{Backdrop, Color};
use crate::xml::{BackdropXml, FrameXml};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

const WHITE: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
};
const INSET_KEYS: [&str; 4] = ["left", "right", "top", "bottom"];

pub fn register(state: &mut LuaState, mt: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, mt, "SetBackdrop", set_backdrop)?;
    table_set_rust_fn_static(state, mt, "GetBackdrop", get_backdrop)?;
    table_set_rust_fn_static(state, mt, "SetBackdropColor", set_backdrop_color)?;
    table_set_rust_fn_static(state, mt, "GetBackdropColor", get_backdrop_color)?;
    table_set_rust_fn_static(state, mt, "SetBackdropBorderColor", set_border_color)?;
    table_set_rust_fn_static(state, mt, "GetBackdropBorderColor", get_border_color)?;
    Ok(())
}

/// Apply the instance `<Backdrop>`, else the one of the nearest template.
pub fn apply_xml_backdrop(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let chain = (!inherits.is_empty()).then(|| crate::xml::get_template_chain(inherits));
    let element = frame.backdrop().cloned().or_else(|| {
        chain
            .as_ref()?
            .iter()
            .rev()
            .find_map(|entry| entry.frame.backdrop().cloned())
    });
    if let Some(element) = element
        && let Some(frame) = state.borrow_mut().widgets.get_mut_visual(frame_id)
    {
        frame.backdrop = backdrop_from_xml(&element);
    }
}

fn backdrop_from_xml(element: &BackdropXml) -> Backdrop {
    let value = |size: &Option<crate::xml::BackdropValueXml>| {
        size.as_ref()
            .and_then(|size| size.abs_value.as_ref()?.val)
            .unwrap_or(0.0)
    };
    let color =
        |color: &Option<crate::xml::ColorXml>| color.as_ref().map(|color| widget_color(color, 0.0));
    let insets = element
        .background_insets
        .as_ref()
        .map(|insets| [insets.left(), insets.right(), insets.top(), insets.bottom()]);
    Backdrop {
        enabled: true,
        bg_file: element.bg_file.clone(),
        edge_file: element.edge_file.clone(),
        bg_color: color(&element.color),
        border_color: color(&element.border_color),
        edge_size: value(&element.edge_size),
        tile: element.tile.unwrap_or(false),
        tile_size: value(&element.tile_size),
        insets: insets.unwrap_or_default(),
    }
}

/// `SetBackdrop(info)` replaces the frame's backdrop; `SetBackdrop(nil)` removes it.
fn set_backdrop(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let backdrop = match stack_val(state, 2) {
        Val::Nil => Backdrop::default(),
        info @ Val::Table(_) => read_backdrop(state, info),
        _ => {
            return Err(plain_usage_error(
                state,
                "Usage: SetBackdrop(backdropTable or nil)",
            ));
        }
    };
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut_visual(id) {
        frame.backdrop = backdrop;
    }
    Ok(0)
}

fn read_backdrop(state: &mut LuaState, info: Val) -> Backdrop {
    let insets = table_get(state, info, "insets");
    let insets = match insets {
        Val::Table(_) => INSET_KEYS.map(|key| read_number(state, insets, key)),
        _ => [0.0; 4],
    };
    Backdrop {
        enabled: true,
        bg_file: read_text(state, info, "bgFile"),
        edge_file: read_text(state, info, "edgeFile"),
        edge_size: read_number(state, info, "edgeSize"),
        tile: read_flag(state, info, "tile"),
        tile_size: read_number(state, info, "tileSize"),
        insets,
        ..Backdrop::default()
    }
}

fn read_text(state: &mut LuaState, info: Val, key: &str) -> Option<String> {
    let value = table_get(state, info, key);
    val_to_string(state, value)
}

fn read_number(state: &mut LuaState, info: Val, key: &str) -> f32 {
    match table_get(state, info, key) {
        Val::Num(number) => number as f32,
        _ => 0.0,
    }
}

/// `tile` is written as `true` or `1`.
fn read_flag(state: &mut LuaState, info: Val, key: &str) -> bool {
    matches!(table_get(state, info, key), Val::Bool(true)) || read_number(state, info, key) != 0.0
}

/// The backdrop of the frame at argument 1, if it has one.
fn current_backdrop(state: &mut LuaState) -> LuaResult<Option<Backdrop>> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    Ok(sim
        .widgets
        .get(id)
        .map(|frame| frame.backdrop.clone())
        .filter(|backdrop| backdrop.enabled))
}

fn get_backdrop(state: &mut LuaState) -> LuaResult<u32> {
    let Some(backdrop) = current_backdrop(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let info = create_table(state);
    state.push(info);
    for (key, file) in [
        ("bgFile", &backdrop.bg_file),
        ("edgeFile", &backdrop.edge_file),
    ] {
        if let Some(file) = file {
            let file = create_string(state, file);
            table_set_static(state, info, key, file);
        }
    }
    table_set_static(state, info, "tile", Val::Bool(backdrop.tile));
    let tile_size = Val::Num(backdrop.tile_size.into());
    table_set_static(state, info, "tileSize", tile_size);
    let edge_size = Val::Num(backdrop.edge_size.into());
    table_set_static(state, info, "edgeSize", edge_size);
    let insets = create_table(state);
    table_set_static(state, info, "insets", insets);
    for (key, inset) in INSET_KEYS.into_iter().zip(backdrop.insets) {
        table_set_static(state, insets, key, Val::Num(inset.into()));
    }
    Ok(1)
}

fn set_backdrop_color(state: &mut LuaState) -> LuaResult<u32> {
    write_color(state, |backdrop, color| backdrop.bg_color = Some(color))
}

fn set_border_color(state: &mut LuaState) -> LuaResult<u32> {
    write_color(state, |backdrop, color| backdrop.border_color = Some(color))
}

/// A frame without a backdrop has no color to set.
fn write_color(state: &mut LuaState, write: fn(&mut Backdrop, Color)) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut channels = [1.0_f32; 4];
    for (index, channel) in channels.iter_mut().enumerate() {
        if let Val::Num(value) = stack_val(state, index as i32 + 2) {
            *channel = value as f32;
        }
    }
    let [r, g, b, a] = channels;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id)
        && frame.backdrop.enabled
    {
        write(&mut frame.backdrop, Color { r, g, b, a });
    }
    Ok(0)
}

fn get_backdrop_color(state: &mut LuaState) -> LuaResult<u32> {
    let color = current_backdrop(state)?.map(|backdrop| backdrop.bg_color.unwrap_or(WHITE));
    Ok(push_color(state, color))
}

fn get_border_color(state: &mut LuaState) -> LuaResult<u32> {
    let color = current_backdrop(state)?.map(|backdrop| backdrop.border_color.unwrap_or(WHITE));
    Ok(push_color(state, color))
}

fn push_color(state: &mut LuaState, color: Option<Color>) -> u32 {
    let Some(color) = color else {
        return 0;
    };
    for channel in [color.r, color.g, color.b, color.a] {
        state.push(Val::Num(channel.into()));
    }
    4
}
