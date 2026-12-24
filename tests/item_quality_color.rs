//! `C_Item.GetItemQualityColor` reads the named colour globals. Wrath has no `ITEM_*_COLOR`
//! constant: no file of its FrameXML and AddOns names one (`classic_item_quality_color.rs`).
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn item_quality_color_reads_current_globals() {
    let env = WowLuaEnv::new().unwrap();
    install_quality_channels(&env);
    env.exec(QUALITY_GLOBALS_PROBE).unwrap();
}

// Native ordinary RGB publication: Retail 70688, Forever 70707.
fn install_quality_channels(env: &WowLuaEnv) {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let modern = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    );
    env.exec("qualityBytes = {}").unwrap();
    for byte in 0..=255 {
        let channel = if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr) {
            f64::from(byte as f32 * (1.0_f32 / 255.0))
        } else {
            f64::from(byte as f32 / 255.0)
        };
        env.exec(&format!("qualityBytes[{byte}] = {channel}"))
            .unwrap();
    }
    let setup = if modern {
        "function QualityChannel(i) return qualityBytes[i*16] end; function QualityExpected(v) return qualityBytes[math.floor(v*255+0.5)] end"
    } else {
        "function QualityChannel(i) return i/16 end; function QualityExpected(v) return v end"
    };
    env.exec(setup).unwrap();
}

const QUALITY_GLOBALS_PROBE: &str = r#"
        local names = {'ITEM_POOR_COLOR', 'ITEM_STANDARD_COLOR', 'ITEM_GOOD_COLOR',
            'ITEM_SUPERIOR_COLOR', 'ITEM_EPIC_COLOR', 'ITEM_LEGENDARY_COLOR',
            'ITEM_ARTIFACT_COLOR', 'ITEM_SCALING_STAT_COLOR', 'ITEM_WOW_TOKEN_COLOR'}
        for i, name in ipairs(names) do
            _G[name] = CreateColor(QualityChannel(i), QualityChannel(i + 1), QualityChannel(i + 2), 1)
        end
        local getter = C_Item.GetItemQualityColor
        for i, name in ipairs(names) do
            local r, g, b, hex = getter(i - 1)
            local color = _G[name]
            assert(r == color.r and g == color.g and b == color.b, name)
            assert(type(hex) == 'string', name)
        end
        ITEM_EPIC_COLOR = CreateColor(QualityChannel(4), QualityChannel(8), QualityChannel(12), 1)
        local r, g, b = getter(4)
        assert(r == QualityChannel(4) and g == QualityChannel(8) and b == QualityChannel(12), 'updated epic')
        ITEM_EPIC_COLOR = nil
        r, g, b = getter(4)
        -- A client without a synthesized default has no value: the getter answers magenta.
        local cleared = _G.ITEM_EPIC_COLOR or { r = 1, g = 0, b = 1 }
        assert(r == QualityExpected(cleared.r) and g == QualityExpected(cleared.g) and b == QualityExpected(cleared.b),
            'cleared epic follows global indexing')
        for _, quality in ipairs({-1, 9}) do
            r, g, b = getter(quality)
            assert(r == 1 and g == 0 and b == 1, 'fallback ' .. quality)
        end
    "#;

/// The native function resolves the named colour globals (see
/// `native-evidence-70688/GetItemQualityColor.md` sections 3 and 7), so a
/// consumer must observe the same value as a Lua read of the global.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn merchant_product_info_reports_the_indexed_quality_color() {
    let env = WowLuaEnv::new().unwrap();
    // The consumer registers itself with the player interaction manager when
    // the file loads; that subsystem is outside this test's scope.
    env.exec("RegisterPlayerInteraction = function() end")
        .unwrap();

    let addons = wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(
        env!("WOW_UI_SIM_TEST_SOURCE_ROOT"),
    ));
    let consumer_path = addons.join("Blizzard_UIPanels_Game/Mainline/MerchantFrame.lua");
    let source = std::fs::read_to_string(&consumer_path)
        .unwrap_or_else(|error| panic!("read {}: {error}", consumer_path.display()));
    env.exec(&source)
        .expect("execute the original MerchantFrame_GetProductInfo consumer");

    let mismatch: Option<String> = env
        .eval(
            r#"
            local itemButton = {
                name = "Test Item",
                texture = 0,
                GetID = function() return 1 end,
            }
            local productInfo = MerchantFrame_GetProductInfo(itemButton)
            local actual = productInfo.color
            local expected = _G.ITEM_STANDARD_COLOR
            if actual[1] == expected.r and actual[2] == expected.g and actual[3] == expected.b then
                return nil
            end
            return string.format("expected (%.3f, %.3f, %.3f), got (%.3f, %.3f, %.3f)",
                expected.r, expected.g, expected.b, actual[1], actual[2], actual[3])
        "#,
        )
        .expect("merchant product colour must be readable");

    assert!(
        mismatch.is_none(),
        "MerchantFrame_GetProductInfo colour must match ITEM_STANDARD_COLOR: {}",
        mismatch.unwrap_or_default()
    );
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_ui_parent_builds_colors_from_current_globals() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local names = {'ITEM_POOR_COLOR', 'ITEM_STANDARD_COLOR', 'ITEM_GOOD_COLOR',
            'ITEM_SUPERIOR_COLOR', 'ITEM_EPIC_COLOR', 'ITEM_LEGENDARY_COLOR',
            'ITEM_ARTIFACT_COLOR', 'ITEM_SCALING_STAT_COLOR', 'ITEM_WOW_TOKEN_COLOR'}
        for i, name in ipairs(names) do
            _G[name] = CreateColor(i / 16, (i + 1) / 16, (i + 2) / 16, 1)
        end
        NUM_LE_ITEM_QUALITYS = 9
    "#,
    )
    .unwrap();
    let root = wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(
        env!("WOW_UI_SIM_TEST_SOURCE_ROOT"),
    ));
    let source =
        std::fs::read_to_string(root.join("Blizzard_UIParent/Mists/UIParent.lua")).unwrap();
    env.exec(&source)
        .expect("execute selected original Mists UIParent consumer");
    env.exec(r#"
        for i, name in ipairs({'ITEM_POOR_COLOR', 'ITEM_STANDARD_COLOR', 'ITEM_GOOD_COLOR',
            'ITEM_SUPERIOR_COLOR', 'ITEM_EPIC_COLOR', 'ITEM_LEGENDARY_COLOR',
            'ITEM_ARTIFACT_COLOR', 'ITEM_SCALING_STAT_COLOR', 'ITEM_WOW_TOKEN_COLOR'}) do
            local actual, expected = ITEM_QUALITY_COLORS[i - 1], _G[name]
            assert(actual.r == expected.r and actual.g == expected.g and actual.b == expected.b, name)
        end
    "#).expect("UIParent quality entries use named colors");
}
