//! Alternate-power bar catalog and assignments supplied by the simulated server.
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct PowerBars {
    bars: BTreeMap<u32, PowerBar>,
    units: BTreeMap<String, u32>,
    timer_bars: BTreeMap<String, BTreeMap<u32, u32>>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PowerBar {
    bar_type: u32,
    /// `MaxPower` of the bar. No query gives it; a cost in percent reads it.
    #[serde(default)]
    max_power: i32,
    min_power: f64,
    start_inset: f64,
    end_inset: f64,
    smooth: bool,
    hide_from_others: bool,
    show_on_raid: bool,
    opaque_spark: bool,
    opaque_flash: bool,
    anchor_top: bool,
    force_percentage: bool,
    spark_under_frame: bool,
    flash_at_min_power: bool,
    fractional_counter: bool,
    animate_numbers: bool,
    attach_tooltip_to_bar: bool,
    name: Option<String>,
    tooltip: Option<String>,
    cost: Option<String>,
    textures: BTreeMap<u32, BarTexture>,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BarTexture {
    file_id: u32,
    color: [f64; 4],
}

const QUERIES: &[(&str, RustFn)] = &[
    ("GetUnitPowerBarInfo", info_for_unit),
    ("GetUnitPowerBarInfoByID", info_by_id),
    ("GetUnitPowerBarStrings", strings_for_unit),
    ("GetUnitPowerBarStringsByID", strings_by_id),
    ("GetUnitPowerBarTextureInfo", texture_for_unit),
    ("GetUnitPowerBarTextureInfoByID", texture_by_id),
];

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    for &(name, handler) in QUERIES {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetUnitPowerBarCatalog", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let catalog: PowerBars = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid alternate power bar catalog: {error}")))?;
    let valid = catalog
        .units
        .values()
        .chain(catalog.timer_bars.values().flat_map(|rows| rows.values()))
        .all(|id| catalog.bars.contains_key(id));
    if !valid {
        return Err(runtime_error(
            "alternate power bar assignment references an unknown bar",
        ));
    }
    borrow_state_mut(state)?.unit_power_bars = catalog;
    Ok(0)
}

impl PowerBars {
    /// The maximum of the alternate power (type 10) of the player: 0 without a bar.
    pub(crate) fn player_maximum(&self) -> i32 {
        let bar = self.units.get("player").and_then(|id| self.bars.get(id));
        bar.map_or(0, |bar| bar.max_power)
    }
}

pub(crate) fn assigned_id(
    state: &LuaState,
    unit: &str,
    timer: Option<u32>,
) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    let catalog = &sim.unit_power_bars;
    let id = match timer {
        Some(index) => catalog
            .timer_bars
            .get(unit)
            .and_then(|rows| rows.get(&index)),
        None => catalog.units.get(unit),
    };
    Ok(id.copied())
}

fn unit_id(state: &LuaState, timer: Option<u32>) -> LuaResult<Option<u32>> {
    let unit = String::from_stack(state, 1)?;
    assigned_id(state, &unit.to_ascii_lowercase(), timer)
}

fn read_bar(state: &LuaState, id: Option<u32>) -> LuaResult<Option<PowerBar>> {
    let sim = borrow_state(state)?;
    Ok(id.and_then(|id| sim.unit_power_bars.bars.get(&id)).cloned())
}

fn info_for_unit(state: &mut LuaState) -> LuaResult<u32> {
    let id = unit_id(state, None)?;
    push_info(state, id)
}

fn info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    push_info(state, Some(id))
}

fn push_info(state: &mut LuaState, id: Option<u32>) -> LuaResult<u32> {
    let Some(bar) = read_bar(state, id)? else {
        return Ok(0);
    };
    let table = create_table(state);
    for (key, value) in numeric_fields(id.unwrap_or_default(), &bar) {
        table_set_static(state, table, key, Val::Num(value));
    }
    for (key, value) in boolean_fields(&bar) {
        table_set_static(state, table, key, Val::Bool(value));
    }
    state.push(table);
    Ok(1)
}

fn numeric_fields(id: u32, bar: &PowerBar) -> [(&'static str, f64); 5] {
    [
        ("ID", f64::from(id)),
        ("barType", f64::from(bar.bar_type)),
        ("minPower", bar.min_power),
        ("startInset", bar.start_inset),
        ("endInset", bar.end_inset),
    ]
}

fn boolean_fields(bar: &PowerBar) -> [(&'static str, bool); 12] {
    [
        ("smooth", bar.smooth),
        ("hideFromOthers", bar.hide_from_others),
        ("showOnRaid", bar.show_on_raid),
        ("opaqueSpark", bar.opaque_spark),
        ("opaqueFlash", bar.opaque_flash),
        ("anchorTop", bar.anchor_top),
        ("forcePercentage", bar.force_percentage),
        ("sparkUnderFrame", bar.spark_under_frame),
        ("flashAtMinPower", bar.flash_at_min_power),
        ("fractionalCounter", bar.fractional_counter),
        ("animateNumbers", bar.animate_numbers),
        ("attachTooltipToBar", bar.attach_tooltip_to_bar),
    ]
}

fn strings_for_unit(state: &mut LuaState) -> LuaResult<u32> {
    let id = unit_id(state, None)?;
    push_strings(state, id)
}

fn strings_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    push_strings(state, Some(id))
}

fn push_strings(state: &mut LuaState, id: Option<u32>) -> LuaResult<u32> {
    let values =
        read_bar(state, id)?.map_or([None, None, None], |bar| [bar.name, bar.tooltip, bar.cost]);
    for value in values {
        let value = value.map_or(Val::Nil, |text| create_string(state, &text));
        state.push(value);
    }
    Ok(3)
}

fn texture_for_unit(state: &mut LuaState) -> LuaResult<u32> {
    let timer = Option::<u32>::from_stack(state, 3)?;
    let id = unit_id(state, timer)?;
    push_texture(state, id)
}

fn texture_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    push_texture(state, Some(id))
}

fn push_texture(state: &mut LuaState, id: Option<u32>) -> LuaResult<u32> {
    let index = u32::from_stack(state, 2)?;
    let texture = read_bar(state, id)?.and_then(|row| row.textures.get(&index).copied());
    let Some(texture) = texture else {
        // Missing rows have no image. Do not synthesize a file ID or tint.
        return Ok(0);
    };
    state.push(Val::Num(f64::from(texture.file_id)));
    for value in texture.color {
        state.push(Val::Num(value));
    }
    Ok(5)
}
