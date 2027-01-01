//! rilua RustFn equivalents of button, anchor, hierarchy, and create methods.
//!
//! Submodules:
//! - `shared`      — opt_f32, opt_string, required_anchor_target_id, frame_global_or_ref, etc.
//! - `anchors`     — SetPoint, GetPoint, ClearAllPoints, line endpoints, etc.
//! - `buttons`     — button state, enable/disable, click, font objects, pushed text offset
//! - `textures`    — button texture setters/getters, atlas setters, clear methods
//! - `font_strings`— GetFontString, SetFontString, CreateFontString
//! - `animations`  — animation group/animation creation and control
//! - `hierarchy`   — parent/children/regions hierarchy, CreateTexture, CreateLine, masks

use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::register_anchors;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::register_animation_config;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::register_animation_flipbook;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::register_animation_group_control;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::register_animation_target;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::register_animation_timing;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::register_buttons;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::register_hierarchy_masks;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::register_hierarchy_parent_children;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::register_hierarchy_regions;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::register_textures;
mod anchors;
mod animations;
mod buttons;
mod font_strings;
mod hierarchy;
mod line_xml;
mod shared;
mod textures;

pub(crate) use anchors::set_all_points_for_xml;
pub(crate) use anchors::set_point_for_xml;
pub use buttons::refresh_button_font;
pub(crate) use buttons::{click_from_key_binding, find_bound_button};
pub(crate) use hierarchy::create_line;
pub(crate) use hierarchy::create_mask_texture;
pub(crate) use hierarchy::create_texture;
pub(crate) use hierarchy::create_vector_graphics;
pub(crate) use hierarchy::mask_texture_for_xml;
pub(crate) use line_xml::finish_line_end_for_xml;
pub(crate) use shared::publish_region_for_xml;
pub(crate) use textures::create_button_slot_texture;

pub(crate) use animations::advance_animation_groups;
pub(crate) use animations::advance_animation_groups_state;
pub(crate) use animations::create_animation_group;
pub(crate) use font_strings::create_font_string_for_xml;

use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

fn register_hierarchy(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    register_hierarchy_parent_children(state, table)?;
    register_hierarchy_regions(state, table)?;
    register_hierarchy_creation(state, table)?;
    register_hierarchy_masks(state, table)?;
    Ok(())
}

fn register_hierarchy_creation(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, "CreateTexture", hierarchy::create_texture)?;
    if crate::client_profile::HAS_VECTOR_GRAPHICS {
        table_set_rust_fn_static(
            state,
            table,
            "CreateVectorGraphics",
            hierarchy::create_vector_graphics,
        )?;
    }
    table_set_rust_fn_static(
        state,
        table,
        "CreateMaskTexture",
        hierarchy::create_mask_texture,
    )?;
    table_set_rust_fn_static(state, table, "CreateLine", hierarchy::create_line)?;
    table_set_rust_fn_static(
        state,
        table,
        "CreateFontString",
        font_strings::create_font_string,
    )?;
    Ok(())
}

fn register_animations(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    register_animation_creation(state, table)?;
    register_animation_group_control(state, table)?;
    register_animation_timing(state, table)?;
    register_animation_config(state, table)?;
    register_animation_target(state, table)?;
    register_animation_flipbook(state, table)?;
    Ok(())
}

fn register_animation_creation(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table,
        "GetAnimationGroups",
        animations::get_animation_groups,
    )?;
    table_set_rust_fn_static(state, table, "GetAnimations", animations::get_animations)?;
    table_set_rust_fn_static(
        state,
        table,
        "CreateAnimationGroup",
        animations::create_animation_group,
    )?;
    table_set_rust_fn_static(
        state,
        table,
        "CreateAnimation",
        animations::create_animation,
    )?;
    Ok(())
}

/// Register all button, anchor, hierarchy, and create methods on the given metatable.
pub fn register_all(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    register_buttons(state, table)?;
    register_textures(state, table)?;
    register_anchors(state, table)?;
    register_hierarchy(state, table)?;
    register_animations(state, table)?;
    Ok(())
}
