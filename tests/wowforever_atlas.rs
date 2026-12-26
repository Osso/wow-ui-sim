//! Build 1.60.1.70707 atlas geometry from UiTextureAtlas/Member CSVs.
#![cfg(feature = "client-wowforever")]

#[test]
fn forever_metal_elements_have_logical_geometry_and_member_names_find_nothing() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local entries = {
            {"ui-frame-portraitmetal-cornertopleftsmall", "ui-frame-portraitmetal-cornertopleftsmall-c60-2x", 95, 95},
            {"ui-frame-metal-cornerbottomleft", "ui-frame-metal-cornerbottomleft-c60-2x", 95, 100},
            {"_ui-frame-metal-edgetop", "_ui-frame-metal-edgetop-c60-2x", 128, 95},
        }
        for _, entry in ipairs(entries) do
            local element, member, width, height = unpack(entry)
            local info = C_Texture.GetAtlasInfo(element)
            assert(info and info.width == width and info.height == height, element)
            assert(C_Texture.GetAtlasInfo(member) == nil, member)
            local texture = UIParent:CreateTexture(nil, "ARTWORK")
            texture:SetAtlas(element, true)
            assert(texture:GetWidth() == width and texture:GetHeight() == height, element .. " texture")
        end
    "#,
    )
    .unwrap();
}

#[test]
fn forever_minimap_cycle_resolves_element_geometry() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local info = C_Texture.GetAtlasInfo("UI-HUD-Minimap-Frame-Cycle")
        assert(info, "Forever cycle atlas missing")
        assert(info.width == 42 and info.height == 42)
        assert(math.abs(info.leftTexCoord - 256/512) < 0.000001)
        assert(math.abs(info.rightTexCoord - 298/512) < 0.000001)
        assert(math.abs(info.topTexCoord - 281/512) < 0.000001)
        assert(math.abs(info.bottomTexCoord - 323/512) < 0.000001)
    "#,
    )
    .unwrap();
    assert_eq!(
        wow_ui_sim::atlas::get_atlas_name_by_element_id(35224),
        Some("ui-hud-minimap-frame-cycle")
    );
}

/// Clean-room 229: the set 1 member of an element wins over the set 0 member.
#[test]
fn forever_elements_use_their_set_1_member() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local entries = {
            {"groupfinder-button-cover", 418, 67},
            {"groupfinder-background", 449, 448},
            {"groupfinder-icon-leader", 19, 15},
        }
        for _, entry in ipairs(entries) do
            local element, width, height = unpack(entry)
            local info = C_Texture.GetAtlasInfo(element)
            assert(info.width == width and info.height == height, element .. " " .. info.width)
        end
    "#,
    )
    .unwrap();
}
