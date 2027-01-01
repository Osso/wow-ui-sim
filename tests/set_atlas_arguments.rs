use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn test_set_atlas_reports_application_success_to_texture_kit_consumers() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local texture = CreateFrame('Frame'):CreateTexture()
        local atlas = 'worldstate-capturebar-neutralglow-bastionarmor'
        assert(C_Texture.GetAtlasInfo(atlas), 'real capture-bar atlas prerequisite')
        -- Clean-room answer 453, part B: true, or no value.
        local function expectResult(applied, ...)
            assert(select('#', ...) == (applied and 1 or 0), 'unexpected number of results')
            assert(not applied or (...) == true, 'unexpected atlas application result')
        end
        expectResult(true, texture:SetAtlas(atlas, true))
        assert(texture:GetAtlas() == atlas, 'known atlas remains applied')
        for _, input in ipairs({'sim-missing-texture-kit-atlas', '', '   '}) do
            expectResult(false, texture:SetAtlas(input))
        end
        expectResult(true, texture:SetAtlas(atlas))
        assert(texture:GetAtlas() == atlas, 'restored atlas remains applied')
        for _, id in ipairs({0, 999999999}) do
            expectResult(false, texture:SetAtlas(id))
            assert(texture:GetAtlas() == atlas, 'numeric miss must preserve the applied atlas')
        end
        "##,
    )
    .unwrap();
}

#[test]
fn set_atlas_nil_clears_and_returns_no_values() {
    // clean-room 2026-12-20 item 22
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local texture = CreateFrame('Frame'):CreateTexture()
            local atlas = 'checkbox-minimal'
            assert(texture:SetAtlas(atlas, true), 'known atlas prerequisite')
            assert(texture:GetAtlas() == atlas and texture:GetTexture() ~= nil, 'atlas not applied')
            local count = select('#', texture:SetAtlas(nil))
            assert(texture:GetAtlas() == nil and texture:GetTexture() == nil, 'explicit nil did not clear')
            assert(count == 0, 'expected zero results, got ' .. count)
            assert(texture:SetAtlas(atlas) and texture:GetAtlas() == atlas, 'atlas cannot be restored')
            "#,
        )
        .unwrap();
}

/// The Wowless suite reads the file ID of an atlas.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn set_atlas_gives_the_file_id_of_its_file() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local texture = CreateFrame('Frame'):CreateTexture()
            assert(texture:SetAtlas('questdaily'))
            assert(texture:GetTexture() == 1121272, tostring(texture:GetTexture()))
            assert(texture:GetTextureFileID() == 1121272)
            "#,
        )
        .unwrap();
}

#[test]
fn test_set_atlas_argument_validation_matches_retail() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local texture = CreateFrame('Frame'):CreateTexture()
            local omittedOk, omittedError = pcall(texture.SetAtlas, texture)
            assert(not omittedOk and tostring(omittedError):find('Usage:', 1, true), tostring(omittedError))
            local falseOk, falseError = pcall(texture.SetAtlas, texture, false)
            assert(not falseOk and tostring(falseError):find('Usage:', 1, true), tostring(falseError))
            assert(pcall(texture.SetAtlas, texture, 0), 'numeric zero is accepted')
            -- Answer 421: the object, the method and no source position.
            local usage = 'SetAtlas(): Usage: ("atlasName"[, useAtlasSize, '
            assert(falseError:find('Texture:' .. usage, 1, true) == 1, falseError)
            local named = CreateFrame('Frame'):CreateTexture('NamedAtlas')
            local _, namedError = pcall(named.SetAtlas, named, {})
            assert(namedError:find('NamedAtlas:' .. usage, 1, true) == 1, namedError)
            forceinsecure()
            local _, taintedError = pcall(named.SetAtlas, named)
            assert(taintedError:find('\nLua Taint: ', 1, true), taintedError)
            "#,
        )
        .unwrap();
}

/// Checks the size and `rawSize` of `GetAtlasInfo`, and the size that
/// `SetAtlas` gives a texture.
const DEFINE_ATLAS_SIZE_CHECK: &str = r##"
    function CheckAtlasSize(hasRawSize, name, width, height, rawWidth, rawHeight)
        local info = C_Texture.GetAtlasInfo(name)
        assert(info.width == width and info.height == height,
            name .. ' size ' .. info.width .. 'x' .. info.height)
        if hasRawSize then
            assert(info.rawSize.x == rawWidth and info.rawSize.y == rawHeight, name)
        else
            assert(info.rawSize == nil, name)
        end
        local texture = CreateFrame('Frame'):CreateTexture()
        texture:SetAtlas(name, true)
        assert(texture:GetWidth() == width and texture:GetHeight() == height, name)
    end
"##;

#[test]
fn atlas_sizes_keep_fractions_and_raw_size_is_the_member_rectangle() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(DEFINE_ATLAS_SIZE_CHECK).unwrap();
    // Forever selects another member for the talents flash.
    let flash_size = if cfg!(feature = "client-wowforever") {
        "32, 41"
    } else {
        "16, 20.5"
    };
    // Only the Mists export selects the 1x member of the header corner.
    let corner_raw_size = if cfg!(feature = "client-mists") {
        "64, 78"
    } else {
        "128, 156"
    };
    let has = wow_ui_sim::client_profile::ACTIVE.ships_api_documentation();
    env.exec(&format!(
        "CheckAtlasSize({has}, 'UI-HUD-MicroMenu-SpecTalents-Mouseover', {flash_size}, 64, 82)
         CheckAtlasSize({has}, 'UI-Frame-DiamondMetal-Header-CornerLeft', 32, 39, {corner_raw_size})
         CheckAtlasSize({has}, 'coin-copper', 20, 20, 20, 20)"
    ))
    .unwrap();
}
