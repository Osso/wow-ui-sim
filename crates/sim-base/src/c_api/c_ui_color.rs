use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::table_set_static;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use std::collections::HashMap;
use std::sync::LazyLock;

#[cfg(not(feature = "client-wowforever"))]
use sim_data_profile::global_colors::GLOBAL_COLORS;

const COLOR_CHANNEL_RECIPROCAL: f32 = 1.0_f32 / 255.0_f32;
const COLOR_MIXIN_ERROR: &str = "unable to find mixin or metatable (ColorMixin)";

pub fn find_color_mixin(state: &mut LuaState) -> LuaResult<GcRef<Table>> {
    match crate::lua_api::global_colors::global_value(state, "ColorMixin") {
        Val::Table(mixin) => Ok(mixin),
        _ => Err(runtime_error(COLOR_MIXIN_ERROR)),
    }
}

/// A color object that a native function returns: the members of the stock `ColorMixin` and
/// the channels. VERIFIED (clean-room Q5): there is no native `CreateColor`. Wrath has no
/// `ColorMixin`: there the object has the channels only.
pub fn new_color(state: &mut LuaState, rgba: [f64; 4]) -> Val {
    new_color_from_values(state, rgba.map(Val::Num))
}

/// `new_color` for channels that can be secret values.
pub fn new_color_from_values(state: &mut LuaState, rgba: [Val; 4]) -> Val {
    let mixin = find_color_mixin(state).ok();
    color_with_members(state, mixin, rgba)
}

pub fn color_with_members(
    state: &mut LuaState,
    mixin: Option<GcRef<Table>>,
    rgba: [Val; 4],
) -> Val {
    let color_ref = state.gc.alloc_table(Table::new());
    let color = Val::Table(color_ref);
    let stack_top = state.top;
    state.push(color);
    if let Some(mixin) = mixin {
        copy_mixin_members(state, mixin, color_ref).expect("a new table takes the members");
    }
    for (name, channel) in ["r", "g", "b", "a"].into_iter().zip(rgba) {
        table_set_static(state, color, name, channel);
    }
    state.top = stack_top;
    color
}

pub fn copy_mixin_members(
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

pub fn channels_from_packed_color(packed_color: u32) -> [f64; 4] {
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
    include_str!("../../../../data/blizzard/db2/wowforever-1.60.1.70707/GlobalColor.tsv")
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
