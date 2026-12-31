//! C_Texture: atlas info and existence queries.

use crate::atlas::AtlasLookup;
use crate::lua_api::methods::{
    call_function_state, create_string, create_table, create_table_with_capacity, table_set_num,
    val_to_string,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

use super::helpers::{copy_mixin, set_global_val};

pub fn register_c_texture(state: &mut LuaState) -> LuaResult<()> {
    let c_texture = create_table(state);
    let Val::Table(c_texture_ref) = c_texture else {
        unreachable!("create_table must return a table");
    };
    register_atlas_queries(state, c_texture_ref)?;
    if crate::client_profile::ACTIVE.ships_api_documentation() {
        table_set_rust_fn_static(
            state,
            c_texture_ref,
            "SetTitleIconTexture",
            set_title_icon_texture,
        )?;
        register_title_icon_queries(state, c_texture_ref)?;
        register_atlas_elements(state, c_texture_ref)?;
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        {
            table_set_rust_fn_static(state, c_texture_ref, "SetURLTexture", set_url_texture)?;
            table_set_rust_fn_static(
                state,
                c_texture_ref,
                "ClearTitleIconTexture",
                clear_title_icon_texture,
            )?;
        }
    }
    set_global_val(state, "C_Texture", c_texture);
    Ok(())
}

/// TextureUtilsDocumentation.lua, all clients with API documentation.
fn register_atlas_elements(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetAtlasElementID", get_atlas_element_id)?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(state, namespace, "GetAtlasID", get_atlas_id)?;
    table_set_rust_fn_static(state, namespace, "GetAtlasElements", get_atlas_elements)
}

/// INFERRED: an unknown atlas gives 0, for the documented return is never nil.
fn get_atlas_element_id(state: &mut LuaState) -> LuaResult<u32> {
    let atlas = String::from_stack(state, 1)?;
    let id = crate::atlas::find_atlas_element(&atlas).map_or(0, |(id, _)| id);
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

/// The `UiTextureAtlas` row that holds the element. INFERRED: 0 for an unknown name.
#[cfg(modern_retail_api)]
fn get_atlas_id(state: &mut LuaState) -> LuaResult<u32> {
    let atlas = String::from_stack(state, 1)?;
    let id = crate::atlas::find_atlas_element(&atlas)
        .and_then(|(element, _)| crate::atlas::atlas_id_of_element(element));
    state.push(Val::Num(f64::from(id.unwrap_or(0))));
    Ok(1)
}

/// INFERRED: the names are in the order of the element IDs.
fn get_atlas_elements(state: &mut LuaState) -> LuaResult<u32> {
    let mut elements: Vec<_> = crate::atlas::atlas_elements().collect();
    elements.sort_unstable();
    let names = state.gc.alloc_table(Table::new());
    for (index, (_, name)) in elements.into_iter().enumerate() {
        let name = create_string(state, name);
        table_set_num(state, names, (index + 1) as f64, name);
    }
    state.push(Val::Table(names));
    Ok(1)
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
    fill_atlas_info_table(state, info_ref, &atlas_name, &lookup);
    if crate::client_profile::ACTIVE.ships_api_documentation() {
        attach_raw_size(state, info_ref, lookup.info.raw_size);
    }
    state.push(info);
    Ok(1)
}

/// `rawSize` is the member rectangle in texels, a `vector2` in the API files of
/// the clients that have it.
fn attach_raw_size(state: &mut LuaState, info_ref: GcRef<Table>, (width, height): (u32, u32)) {
    // The two sizes and the methods of the mixin.
    let raw_size = create_table_with_capacity(state, 18);
    let Val::Table(raw_size_ref) = raw_size else {
        unreachable!("create_table must return a table");
    };
    set_num_static(state, raw_size_ref, "x", f64::from(width));
    set_num_static(state, raw_size_ref, "y", f64::from(height));
    copy_mixin(state, raw_size, "Vector2DMixin");
    let raw_size_key = state.gc.intern_string_static(b"rawSize");
    if let Some(table) = state.gc.tables.get_mut(info_ref) {
        let _ = table.raw_set(Val::Str(raw_size_key), raw_size, &state.gc.string_arena);
    }
    state.gc.barrier_back(info_ref);
}

fn fill_atlas_info_table(
    state: &mut LuaState,
    info_ref: GcRef<Table>,
    atlas_name: &str,
    lookup: &AtlasLookup,
) {
    set_str_static(state, info_ref, "elementName", atlas_name);
    set_num_static(state, info_ref, "width", f64::from(lookup.width()));
    set_num_static(state, info_ref, "height", f64::from(lookup.height()));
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
// texture dimensions. Retail TextureUtilsDocumentation.lua:136-146, Forever :134-144,
// Mists, Era and Anniversary :126.
/// VERIFIED (clean-room 508-B): a refused address does not change the texture and sends result 4
/// (NotAllowed) in the call. Simulator policy: no address is allowed, for nothing is downloaded.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_url_texture(state: &mut LuaState) -> LuaResult<u32> {
    use super::url_texture_inputs::UrlTextureResult;
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
    let texture = stack_val(state, 1);
    if !is_texture(state, texture)? {
        return Err(rilua::runtime_error(
            "bad argument #1 to 'SetURLTexture' (Usage: C_Texture.SetURLTexture(texture, url))",
        ));
    }
    String::from_stack(state, 2)?;
    let refused = Val::Num(f64::from(UrlTextureResult::NotAllowed as u8));
    dispatch_event_now(state, "URL_TEXTURE_REQUEST_RESULT", &[texture, refused])?;
    Ok(0)
}

/// Whether `value` is a Texture object.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn is_texture(state: &LuaState, value: Val) -> LuaResult<bool> {
    use crate::lua_api::methods::{borrow_state, extract_frame_id};
    let Some(id) = extract_frame_id(state, value) else {
        return Ok(false);
    };
    let sim = borrow_state(state)?;
    let kind = sim.widgets.get(id).map(|frame| frame.widget_type);
    Ok(kind == Some(crate::widget::WidgetType::Texture))
}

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
    call_texture_method(state, texture, method, value)
}

/// INFERRED: the opposite of `SetTitleIconTexture`; the texture then shows nothing.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn clear_title_icon_texture(state: &mut LuaState) -> LuaResult<u32> {
    let texture = stack_val(state, 1);
    call_texture_method(state, texture, "SetTexture", Val::Nil)
}

fn call_texture_method(
    state: &mut LuaState,
    texture: Val,
    method: &str,
    value: Val,
) -> LuaResult<u32> {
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
/// non-nilable, so nil is excluded by contract; whether native publishes
/// `""`, errors, or a fallback name is UNKNOWN (no decomp answer;
/// keepmodels85q3q4 answer:11-12 leaves every per-type outcome UNKNOWN).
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
    let filename = file_data_id_argument(state, stack_val(state, 1))
        .and_then(crate::limited_listfile::lookup_filename)
        .unwrap_or("");
    let value = create_string(state, filename);
    state.push(value);
    Ok(1)
}

fn file_data_id_argument(state: &LuaState, value: Val) -> Option<u32> {
    let value = rilua::table_security::unwrap_secret(state, value).ok()?;
    match value {
        Val::Num(number)
            if number.is_finite() && number >= 0.0 && number <= f64::from(u32::MAX) =>
        {
            Some(number.trunc() as u32)
        }
        _ => None,
    }
}

fn register_title_icon_queries(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // Retail TextureUtilsDocumentation.lua:106–130, 180–189, 227–235;
    // Forever :106–130, 177–186, 224–232; Mists, Era, Anniversary :100, 111.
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
