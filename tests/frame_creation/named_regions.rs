use wow_ui_sim::lua_api::WowLuaEnv;

/// `Create[kind](parent, name)` creates each region type.
fn env_with_region_factories() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        Create = {
            Texture = function(parent, name) return parent:CreateTexture(name) end,
            MaskTexture = function(parent, name) return parent:CreateMaskTexture(name) end,
            Line = function(parent, name) return parent:CreateLine(name) end,
            FontString = function(parent, name) return parent:CreateFontString(name) end,
        }
    "#,
    )
    .unwrap();
    env
}

#[test]
fn first_named_region_keeps_the_global_across_parents() {
    let env = env_with_region_factories();
    env.exec(
        r#"
        for kind, create in pairs(Create) do
            local name = "SharedRegion" .. kind
            local first = create(CreateFrame("Frame"), name)
            assert(_G[name] == first, kind .. " was not published")
            local second = create(CreateFrame("Frame"), name)
            assert(second ~= first and _G[name] == first, kind .. " replaced the first region")
            assert(second:GetName() == name, kind .. " lost its own name")
        end
    "#,
    )
    .unwrap();
    env.exec(
        r#"
        local probe = CreateFrame("Frame", nil, UIParent)
        probe:SetPoint("LEFT", "SharedRegionTexture", "RIGHT")
        local _, relativeTo = probe:GetPoint(1)
        assert(relativeTo == SharedRegionTexture, "a name must resolve to its owner")
    "#,
    )
    .unwrap();
}

#[test]
fn named_region_keeps_existing_non_frame_globals() {
    let env = env_with_region_factories();
    env.exec(
        r#"
        for kind, create in pairs(Create) do
            for label, value in pairs({Table = {}, Text = "text", False = false}) do
                local name = "Existing" .. label .. kind
                _G[name] = value
                local region = create(CreateFrame("Frame"), name)
                assert(_G[name] == value, name .. " was replaced")
                assert(region:GetName() == name)
            end
        end
    "#,
    )
    .unwrap();
}
