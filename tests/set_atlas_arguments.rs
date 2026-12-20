use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn test_set_atlas_reports_application_success_to_texture_kit_consumers() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local texture = CreateFrame('Frame'):CreateTexture()
        local atlas = 'worldstate-capturebar-neutralglow-bastionarmor'
        assert(C_Texture.GetAtlasInfo(atlas), 'real capture-bar atlas prerequisite')
        local function expectResult(expected, ...)
            assert(select('#', ...) == 1, 'expected exactly one application result')
            assert((...) == expected, 'unexpected atlas application result')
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
            "#,
        )
        .unwrap();
}
