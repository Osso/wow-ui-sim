//! Color tables — make_rilua_color_table, named color globals, RAID_CLASS_COLORS,
//! C_ClassColor, and tooltip / item-quality / class-name / icon-list stubs.

use crate::client_profile::ACTIVE;
use rilua::LuaApiMut;
use rilua::LuaResult;
pub use sim_base::lua_api::globals::font_strings_collection::colors::debuff_type_color;
pub use sim_base::lua_api::globals::font_strings_collection::colors::make_rilua_color_table;
use sim_frames::lua_api::globals::font_strings_collection::colors::build_debuff_type_colors;
use sim_frames::lua_api::globals::font_strings_collection::colors::register_named_color_globals;
pub use sim_frames::lua_api::globals::font_strings_collection::colors::register_rilua_class_name_tables;
pub use sim_frames::lua_api::globals::font_strings_collection::colors::register_rilua_icon_list;
pub use sim_frames::lua_api::globals::font_strings_collection::colors::register_rilua_item_quality_colors;
pub use sim_frames::lua_api::globals::font_strings_collection::colors::register_rilua_tooltip_colors;

use super::set_global_val;

pub fn register_rilua_color_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Where the client has GlobalColor rows, its `Color.lua` creates the color globals.
    if !ACTIVE.publishes_global_color_rows() {
        register_rilua_tooltip_colors(lua)?;
        register_named_color_globals(lua.state_mut())?;
    }
    let raid_class_colors = crate::c_api::c_class_color::build_cache(lua.state_mut())?;
    set_global_val(lua.state_mut(), "RAID_CLASS_COLORS", raid_class_colors);
    let debuff_type_colors = build_debuff_type_colors(lua)?;
    set_global_val(lua.state_mut(), "DebuffTypeColor", debuff_type_colors);
    let c_class_color = crate::c_api::c_class_color::build_namespace(lua.state_mut())?;
    set_global_val(lua.state_mut(), "C_ClassColor", c_class_color);
    Ok(())
}

/// Register all color globals and color-related namespaces.
pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_rilua_item_quality_colors(lua)?;
    register_rilua_class_name_tables(lua)?;
    register_rilua_icon_list(lua)?;
    register_rilua_color_globals(lua)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn a_false_alpha_is_read_as_stored_and_set_as_one() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            local color = ITEM_QUALITY_COLORS[4].color
            color.a = false
            assert(select(4, color:GetRGBA()) == false)
            color:SetRGBA(0.8, 0.6, 0.4, false)
            local r, g, b, a = color:GetRGBA()
            assert(r == 0.8 and g == 0.6 and b == 0.4 and a == 1)
        "#,
        )
        .unwrap();
    }
}
