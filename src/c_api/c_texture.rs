//! C_Texture: atlas info and existence queries.

use crate::atlas::AtlasLookup;
use crate::lua_api::methods::{call_function_state, create_string, create_table, val_to_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

use super::helpers::set_global_val;

pub fn register_c_texture(state: &mut LuaState) -> LuaResult<()> {
    let c_texture = create_table(state);
    let Val::Table(c_texture_ref) = c_texture else {
        unreachable!("create_table must return a table");
    };
    register_atlas_queries(state, c_texture_ref)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(
            state,
            c_texture_ref,
            "SetTitleIconTexture",
            set_title_icon_texture,
        )?;
        register_title_icon_queries(state, c_texture_ref)?;
    }
    set_global_val(state, "C_Texture", c_texture);
    Ok(())
}

pub fn c_texture_get_atlas_exists(state: &mut LuaState) -> LuaResult<u32> {
    let atlas_name = val_to_string(state, stack_val(state, 1));
    state.push(Val::Bool(
        atlas_name
            .as_deref()
            .and_then(crate::atlas::get_atlas_info)
            .is_some(),
    ));
    Ok(1)
}

pub fn c_texture_get_atlas_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(atlas_name) = val_to_string(state, stack_val(state, 1)) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let Some(lookup) = crate::atlas::get_atlas_info(&atlas_name) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let info_ref = state.gc.alloc_table(Table::with_sizes(0, 10));
    let info = Val::Table(info_ref);
    let raw_size = build_raw_size(state, lookup.width() as f64, lookup.height() as f64);
    fill_atlas_info_table(state, info_ref, &atlas_name, &lookup);
    attach_raw_size(state, info_ref, raw_size);
    state.push(info);
    Ok(1)
}

fn build_raw_size(state: &mut LuaState, width: f64, height: f64) -> Val {
    let raw_size_ref = state.gc.alloc_table(Table::with_sizes(2, 0));
    let raw_size = Val::Table(raw_size_ref);
    if let Some(table) = state.gc.tables.get_mut(raw_size_ref) {
        let _ = table.raw_set(Val::Num(1.0), Val::Num(width), &state.gc.string_arena);
        let _ = table.raw_set(Val::Num(2.0), Val::Num(height), &state.gc.string_arena);
    }
    state.gc.barrier_back(raw_size_ref);
    raw_size
}

fn fill_atlas_info_table(
    state: &mut LuaState,
    info_ref: GcRef<Table>,
    atlas_name: &str,
    lookup: &AtlasLookup,
) {
    set_str_static(state, info_ref, "elementName", atlas_name);
    set_num_static(state, info_ref, "width", lookup.width() as f64);
    set_num_static(state, info_ref, "height", lookup.height() as f64);
    fill_atlas_tex_coords(state, info_ref, lookup);
    fill_atlas_tile_flags(state, info_ref, lookup);
    set_str_static(state, info_ref, "filename", lookup.info.file);
}

fn fill_atlas_tex_coords(state: &mut LuaState, info_ref: GcRef<Table>, lookup: &AtlasLookup) {
    let coords: [(&'static str, f32); 4] = [
        ("leftTexCoord", lookup.info.left_tex_coord),
        ("rightTexCoord", lookup.info.right_tex_coord),
        ("topTexCoord", lookup.info.top_tex_coord),
        ("bottomTexCoord", lookup.info.bottom_tex_coord),
    ];
    for (key, value) in coords {
        set_num_static(state, info_ref, key, value as f64);
    }
}

fn fill_atlas_tile_flags(state: &mut LuaState, info_ref: GcRef<Table>, lookup: &AtlasLookup) {
    set_bool_static(
        state,
        info_ref,
        "tilesHorizontally",
        lookup.info.tiles_horizontally,
    );
    set_bool_static(
        state,
        info_ref,
        "tilesVertically",
        lookup.info.tiles_vertically,
    );
}

fn attach_raw_size(state: &mut LuaState, info_ref: GcRef<Table>, raw_size: Val) {
    let raw_size_key = state.gc.intern_string_static(b"rawSize");
    if let Some(table) = state.gc.tables.get_mut(info_ref) {
        let _ = table.raw_set(Val::Str(raw_size_key), raw_size, &state.gc.string_arena);
    }
    state.gc.barrier_back(info_ref);
}

fn set_str_static(state: &mut LuaState, info_ref: GcRef<Table>, key: &'static str, value: &str) {
    let k = state.gc.intern_string_static(key.as_bytes());
    let v = create_string(state, value);
    if let Some(table) = state.gc.tables.get_mut(info_ref) {
        let _ = table.raw_set(Val::Str(k), v, &state.gc.string_arena);
    }
    state.gc.barrier_back(info_ref);
}

fn set_num_static(state: &mut LuaState, info_ref: GcRef<Table>, key: &'static str, value: f64) {
    let k = state.gc.intern_string_static(key.as_bytes());
    if let Some(table) = state.gc.tables.get_mut(info_ref) {
        let _ = table.raw_set(Val::Str(k), Val::Num(value), &state.gc.string_arena);
    }
    state.gc.barrier_back(info_ref);
}

fn set_bool_static(state: &mut LuaState, info_ref: GcRef<Table>, key: &'static str, value: bool) {
    let k = state.gc.intern_string_static(key.as_bytes());
    if let Some(table) = state.gc.tables.get_mut(info_ref) {
        let _ = table.raw_set(Val::Str(k), Val::Bool(value), &state.gc.string_arena);
    }
    state.gc.barrier_back(info_ref);
}

// INFERRED R88h76: use resident product icon atlases and preserve the consumer's
// texture dimensions. Retail TextureUtilsDocumentation.lua:136-146, Forever :134-144.
fn set_title_icon_texture(state: &mut LuaState) -> LuaResult<u32> {
    let texture = stack_val(state, 1);
    let title = String::from_stack(state, 2)?;
    let version = i32::from_stack(state, 3)?;
    if !(0..=2).contains(&version) {
        return Err(rilua::runtime_error("invalid TitleIconVersion"));
    }
    let sub_icon = Option::<String>::from_stack(state, 4)?;
    let atlas = match sub_icon {
        Some(sub_icon) => format!("Battlenet-ClientIcon-{title}-{sub_icon}"),
        None => format!("Battlenet-ClientIcon-{title}"),
    };
    let (method, value) = if crate::atlas::get_atlas_info(&atlas).is_some() {
        ("SetAtlas", create_string(state, &atlas))
    } else {
        ("SetTexture", Val::Nil)
    };
    let key = state.gc.intern_string(method.as_bytes());
    let setter = state.gettable(texture, Val::Str(key))?;
    call_function_state(state, setter, &[texture, value])?;
    Ok(0)
}

fn register_atlas_queries(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetAtlasInfo", c_texture_get_atlas_info)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAtlasExists",
        c_texture_get_atlas_exists,
    )?;
    // TextureUtilsDocumentation.lua:91-104 (Retail/Forever):
    // GetFilenameFromFileDataID(fileDataID) -> filename (string, Nilable=false).
    table_set_rust_fn_static(
        state,
        namespace,
        "GetFilenameFromFileDataID",
        get_filename_from_file_data_id,
    )
}

/// Reverse listfile lookup for a fileDataID.
/// Known IDs publish the bundled path as stored (INFERRED path form).
/// Unknown IDs publish the empty string: the declaration return is
/// non-nilable, so nil is excluded by contract; the native
/// unknown-ID payload stays UNKNOWN (keepmodels85q3q4 answer:11).
/// VERIFIED (answer:12): the argument is required (optional=0) with
/// an integer parse + usage string, and the parser-error check raises
/// a Lua error. Per-type outcomes for missing/nil/table raise here;
/// non-numeric/negative scalar handling stays UNKNOWN (answer:12).
fn get_filename_from_file_data_id(state: &mut LuaState) -> LuaResult<u32> {
    // PTR TextureUtilsDocumentation.lua:91-104 also declares
    // AllowedWhenUntainted; a denied read must raise, not publish "".
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        crate::c_api::tooltip_getter_args::allowed_when_untainted(
            state,
            1,
            "C_Texture.GetFilenameFromFileDataID",
        )?;
    }
    // VERIFIED (keepmodels85q3q4 answer:12): required-arg parse raises
    // on missing/nil/table. Runs after the secret gate so a denied
    // secret read still raises its secret error first.
    let file_data_id = require_file_data_id_argument(state, stack_val(state, 1))?;
    let filename = crate::limited_listfile::lookup_filename(file_data_id).unwrap_or("");
    let value = create_string(state, filename);
    state.push(value);
    Ok(1)
}

/// VERIFIED required-arg parse (keepmodels85q3q4 answer:12): a
/// missing, nil, or table argument raises the usage error. Secret
/// wrappers unwrap for the type test (the AllowedWhenUntainted read
/// above still gates tainted secret access).
fn require_file_data_id_argument(state: &LuaState, value: Val) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, value)
        .map_err(|_| rilua::runtime_error(USAGE_GET_FILENAME))?;
    match value {
        Val::Num(number)
            if number.is_finite() && number >= 0.0 && number <= f64::from(u32::MAX) =>
        {
            Ok(number.trunc() as u32)
        }
        Val::Num(_) => Ok(0),
        Val::Nil | Val::Table(_) => Err(rilua::runtime_error(USAGE_GET_FILENAME)),
        _ => Err(rilua::runtime_error(USAGE_GET_FILENAME)),
    }
}

const USAGE_GET_FILENAME: &str =
    "Usage: local filename = C_Texture.GetFilenameFromFileDataID(fileDataID)";

fn register_title_icon_queries(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // Retail TextureUtilsDocumentation.lua:106–130, 180–189, 227–235;
    // Forever :106–130, 177–186, 224–232.
    table_set_rust_fn_static(
        state,
        namespace,
        "IsTitleIconTextureReady",
        title_icon_ready,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetTitleIconTexture",
        get_title_icon_texture,
    )
}

fn title_icon_file(state: &LuaState) -> LuaResult<Option<u32>> {
    let title = String::from_stack(state, 1)?;
    let version = i32::from_stack(state, 2)?;
    if !(0..=2).contains(&version) {
        return Err(rilua::runtime_error("invalid TitleIconVersion"));
    }
    // INFERRED: available small standalone product icons, not atlas sheets.
    // IDs are from manifest_interface_data.rs (FriendsFrame/Battlenet-*icon).
    Ok(match (title.as_str(), version) {
        ("WoW", 0) => Some(374212),
        ("Hero", 0) => Some(1087463),
        ("D3", 0) => Some(536090),
        ("S2", 0) => Some(374211),
        ("WTCG", 0) => Some(852633),
        ("App", 0) => Some(796351),
        _ => None,
    })
}

fn title_icon_ready(state: &mut LuaState) -> LuaResult<u32> {
    let ready = title_icon_file(state)?.is_some();
    state.push(Val::Bool(ready));
    Ok(1)
}

fn get_title_icon_texture(state: &mut LuaState) -> LuaResult<u32> {
    let file = title_icon_file(state)?;
    let callback = stack_val(state, 3);
    call_function_state(
        state,
        callback,
        &[
            Val::Bool(file.is_some()),
            Val::Num(file.unwrap_or(0) as f64),
        ],
    )?;
    Ok(0)
}
