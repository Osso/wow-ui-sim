//! `C_UIColor.GetColors` backed by the generated GlobalColor DB2 rows of the client.

use crate::c_api::helpers::register_namespace_function_with_flags;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{table_set_num, table_set_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use std::collections::HashMap;
use std::sync::LazyLock;

use sim_data_profile::global_colors::GLOBAL_COLORS;
use sim_data_profile::global_colors_retail::GlobalColorRow;

const COLOR_CHANNEL_RECIPROCAL: f32 = 1.0_f32 / 255.0_f32;
const COLOR_MIXIN_ERROR: &str = "unable to find mixin or metatable (ColorMixin)";

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    #[cfg(feature = "client-wowforever")]
    if ACTIVE == ClientProfile::WowForever {
        return register_namespace_function_with_flags(
            lua.state_mut(),
            "C_UIColor",
            "GetColors",
            get_forever_colors,
            3,
        );
    }
    // UIColorDocumentation.lua declares GetColors identically on Retail, PTR, Mists, Era
    // and Anniversary. Wrath 3.3.5a has no such namespace.
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }

    if crate::client_profile::is_active_retail_12_1_5() {
        return crate::c_api::register_namespace_function_from_r88y(
            lua.state_mut(),
            "C_UIColor",
            "GetColors",
            get_colors,
        );
    }

    register_namespace_function_with_flags(lua.state_mut(), "C_UIColor", "GetColors", get_colors, 3)
}

fn get_colors(state: &mut LuaState) -> LuaResult<u32> {
    let rows = GLOBAL_COLORS;
    let output_ref = state.gc.alloc_table(Table::with_sizes(rows.len(), 0));
    let output = Val::Table(output_ref);
    let stack_top = state.top;
    state.push(output);

    if !rows.is_empty() {
        let mixin = find_color_mixin(state)?;
        for (index, row) in rows.iter().enumerate() {
            append_color_record(state, output_ref, index, mixin, row)?;
            state.top = stack_top + 1;
        }
    }

    state.top = stack_top;
    state.push(output);
    Ok(1)
}

pub(crate) fn find_color_mixin(state: &mut LuaState) -> LuaResult<GcRef<Table>> {
    match crate::lua_api::global_colors::global_value(state, "ColorMixin") {
        Val::Table(mixin) => Ok(mixin),
        _ => Err(runtime_error(COLOR_MIXIN_ERROR)),
    }
}

fn append_color_record(
    state: &mut LuaState,
    output: GcRef<Table>,
    index: usize,
    mixin: GcRef<Table>,
    row: &GlobalColorRow,
) -> LuaResult<()> {
    let color = build_color(state, mixin, row.packed_color)?;
    state.push(color);

    let record_ref = state.gc.alloc_table(Table::with_sizes(0, 2));
    let record = Val::Table(record_ref);
    state.push(record);
    let tag = Val::Str(state.gc.intern_string_static(row.base_tag.as_bytes()));
    table_set_static(state, record, "baseTag", tag);
    table_set_static(state, record, "color", color);
    table_set_num(state, output, (index + 1) as f64, record);
    Ok(())
}

fn build_color(state: &mut LuaState, mixin: GcRef<Table>, packed_color: u32) -> LuaResult<Val> {
    let color_ref = state.gc.alloc_table(Table::new());
    let color = Val::Table(color_ref);
    let stack_top = state.top;
    state.push(color);
    copy_mixin_members(state, mixin, color_ref)?;

    let [red, green, blue, alpha] = channels_from_packed_color(packed_color);
    table_set_static(state, color, "r", Val::Num(red));
    table_set_static(state, color, "g", Val::Num(green));
    table_set_static(state, color, "b", Val::Num(blue));
    table_set_static(state, color, "a", Val::Num(alpha));
    state.top = stack_top;
    Ok(color)
}

pub(crate) fn copy_mixin_members(
    state: &mut LuaState,
    mixin: GcRef<Table>,
    color: GcRef<Table>,
) -> LuaResult<()> {
    let mut key = Val::Nil;
    loop {
        let next = state
            .gc
            .tables
            .get(mixin)
            .ok_or_else(|| runtime_error("ColorMixin table has been collected"))?
            .next(key, &state.gc.string_arena)?;
        let Some((next_key, value)) = next else {
            return Ok(());
        };
        key = next_key;

        if let Some(table) = state.gc.tables.get_mut(color) {
            table.raw_set(next_key, value, &state.gc.string_arena)?;
        }
        state.gc.barrier_back(color);
    }
}

pub(crate) fn channels_from_packed_color(packed_color: u32) -> [f64; 4] {
    // VERIFIED 70688 and 70707: Retail multiplies, Forever divides.
    let [alpha, red, green, blue] = packed_color.to_be_bytes();
    [red, green, blue, alpha].map(|byte| {
        let channel = f32::from(byte);
        f64::from(if ACTIVE == ClientProfile::WowForever {
            channel / 255.0_f32
        } else {
            channel * COLOR_CHANNEL_RECIPROCAL
        })
    })
}

/// The GlobalColor row of `tag`.
pub(crate) fn native_color(tag: &str) -> Option<[f64; 4]> {
    static ROWS: LazyLock<HashMap<String, [f64; 4]>> =
        LazyLock::new(|| default_colors().into_iter().collect());
    ROWS.get(tag).copied()
}

/// The row of `tag` in the color catalog that the client runs with.
#[cfg(not(feature = "client-wowforever"))]
pub(crate) fn client_row(_state: &LuaState, tag: &str) -> Option<[f64; 4]> {
    native_color(tag)
}

/// The row of `tag` in the color catalog that the client runs with. A supplied
/// catalog replaces the default rows.
#[cfg(feature = "client-wowforever")]
pub(crate) fn client_row(state: &LuaState, tag: &str) -> Option<[f64; 4]> {
    let sim = crate::lua_api::methods::borrow_state(state).ok()?;
    let rows = sim.supplied_ui_colors.as_ref()?;
    rows.iter()
        .find(|(name, _)| name == tag)
        .map(|(_, rgba)| *rgba)
}

/// The rows that the client's `Color.lua` publishes as globals.
#[cfg(not(feature = "client-wowforever"))]
pub(crate) fn default_colors() -> Vec<(String, [f64; 4])> {
    GLOBAL_COLORS
        .iter()
        .map(|row| {
            (
                row.base_tag.to_owned(),
                channels_from_packed_color(row.packed_color),
            )
        })
        .collect()
}

// VERIFIED R88h221: the rows are in ID order and some names occur twice.
// INFERRED from answer 171 (Retail, Mists): one row per name, the first one.
// VERIFIED 70707: use AARRGGBB channels with single-precision division.
#[cfg(feature = "client-wowforever")]
pub(crate) fn default_colors() -> Vec<(String, [f64; 4])> {
    let mut names = std::collections::HashSet::new();
    include_str!("../../data/db2/wowforever-1.60.1.70707/GlobalColor.tsv")
        .lines()
        .skip(1)
        .map(|row| {
            let mut fields = row.split('\t').skip(1);
            let tag = fields.next().expect("GlobalColor name");
            let packed = fields
                .next()
                .expect("GlobalColor word")
                .parse()
                .expect("valid GlobalColor word");
            (tag.to_owned(), channels_from_packed_color(packed))
        })
        .filter(|(tag, _)| names.insert(tag.clone()))
        .collect()
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn forever_packed_color_for_tag(tag: &str) -> Option<u32> {
    // VERIFIED (clean-room Q8): Forever quality defaults resolve through
    // Forever's own GlobalColor TSV by tag, not the Retail rows.
    include_str!("../../data/db2/wowforever-1.60.1.70707/GlobalColor.tsv")
        .lines()
        .skip(1)
        .find_map(|row| {
            let mut fields = row.split('\t').skip(1);
            let name = fields.next()?;
            let packed = fields.next()?;
            (name == tag).then(|| packed.parse::<u32>().ok())?
        })
}

#[cfg(feature = "client-wowforever")]
fn get_forever_colors(state: &mut LuaState) -> LuaResult<u32> {
    let rows = crate::lua_api::methods::borrow_state(state)?
        .supplied_ui_colors
        .clone()
        .unwrap_or_default();
    let output = state.gc.alloc_table(Table::with_sizes(rows.len(), 0));
    state.push(Val::Table(output));
    let top = state.top;
    for (index, (tag, rgba)) in rows.iter().enumerate() {
        append_forever_color(state, output, index, tag, *rgba)?;
        state.top = top;
    }
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn append_forever_color(
    state: &mut LuaState,
    output: GcRef<Table>,
    index: usize,
    tag: &str,
    rgba: [f64; 4],
) -> LuaResult<()> {
    let factory = crate::c_api::global_val(state, "CreateColor");
    let color = crate::lua_api::methods::call_function_state(state, factory, &rgba.map(Val::Num))?;
    state.push(color);
    let record = Val::Table(state.gc.alloc_table(Table::with_sizes(0, 2)));
    state.push(record);
    let tag = Val::Str(state.gc.intern_string(tag.as_bytes()));
    table_set_static(state, record, "baseTag", tag);
    table_set_static(state, record, "color", color);
    table_set_num(state, output, (index + 1) as f64, record);
    Ok(())
}
