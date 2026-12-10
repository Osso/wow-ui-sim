//! Class color bytes projected from the pinned ChrClasses rows.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::font_strings_collection::colors::make_rilua_color_table;
use crate::lua_api::methods::{create_table, table_get, table_set, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn rows() -> impl Iterator<Item = (&'static str, [u8; 3])> {
    // INFERRED: other profiles retain the Retail-based scenario palette.
    let data = if ACTIVE == ClientProfile::WowForever {
        include_str!("../../data/db2/wowforever-1.60.1.70707/ClassColors.tsv")
    } else {
        include_str!("../../data/db2/retail-12.1.5.70783/ClassColors.tsv")
    };
    data.lines().skip(1).map(|row| {
        let mut fields = row.split('\t');
        let name = fields.next().expect("class filename");
        let rgb = std::array::from_fn(|_| {
            fields
                .next()
                .expect("color channel")
                .parse()
                .expect("class color byte")
        });
        (name, rgb)
    })
}

pub(crate) fn build_cache(state: &mut LuaState) -> LuaResult<Val> {
    let cache = create_table(state);
    for (name, rgb) in rows() {
        let color = build_color(state, rgb)?;
        table_set(state, cache, &name.to_ascii_uppercase(), color);
    }
    Ok(cache)
}

pub(crate) fn build_namespace(state: &mut LuaState) -> LuaResult<Val> {
    let namespace = create_table(state);
    let Val::Table(table) = namespace else {
        unreachable!()
    };
    table_set_rust_fn_static(state, table, "GetClassColor", get_class_color)?;
    Ok(namespace)
}

fn get_class_color(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = val_to_string(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    // INFERRED: case-insensitive lookup matches the stock ADVENTURER token.
    // The documented MayReturnNothing path is used for missing records.
    let Some((_, rgb)) = rows().find(|(key, _)| key.eq_ignore_ascii_case(&name)) else {
        return Ok(0);
    };
    let tint = stack_val(state, 2);
    let rgb = if matches!(tint, Val::Table(_)) {
        tint_rgb(state, rgb, tint)
    } else {
        rgb
    };
    let color = build_color(state, rgb)?;
    state.push(color);
    Ok(1)
}

fn build_color(state: &mut LuaState, rgb: [u8; 3]) -> LuaResult<Val> {
    let [red, green, blue] = if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
    {
        // INFERRED class-color publication from the verified packed RGB conversion.
        let [r, g, b] = rgb;
        let packed = u32::from_be_bytes([255, r, g, b]);
        let [r, g, b, _] = super::c_ui_color::channels_from_packed_color(packed);
        [r, g, b]
    } else {
        rgb.map(|byte| f64::from(byte) / 255.0)
    };
    make_rilua_color_table(state, red, green, blue, 1.0)
}

fn tint_rgb(state: &mut LuaState, rgb: [u8; 3], tint: Val) -> [u8; 3] {
    let mut channels = ["r", "g", "b"].into_iter();
    rgb.map(|base| {
        let key = channels.next().expect("three channels");
        // INFERRED: normalized tint inputs are rounded to their nearest byte.
        let tint_byte = match table_get(state, tint, key) {
            Val::Num(value) => (value * 255.0).round() as u8,
            _ => 0,
        };
        ((u16::from(base) * u16::from(tint_byte) + 255) / 256) as u8
    })
}
