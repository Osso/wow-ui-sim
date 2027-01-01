//! `C_Item.GetItemQualityColor` reads the client GlobalColor rows, not the Lua colour globals
//! (clean-room answer 177). Wrath has no `ITEM_*_COLOR`
//! constant: no file of its FrameXML and AddOns names one (`classic_item_quality_color.rs`).
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// INFERRED (answer 177): a table, nil or a number in a colour global changes nothing.
#[test]
fn item_quality_color_ignores_changed_globals() {
    let env = WowLuaEnv::new().unwrap();
    install_row_channels(&env);
    env.exec(CHANGED_GLOBALS_PROBE).unwrap();
}

// The row channels: Forever divides by binary32 255, the other clients multiply
// by the binary32 reciprocal.
fn install_row_channels(env: &WowLuaEnv) {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    env.exec("qualityBytes = {}").unwrap();
    for byte in 0..=255 {
        let channel = if ACTIVE == ClientProfile::WowForever {
            f64::from(byte as f32 / 255.0)
        } else {
            f64::from(byte as f32 * (1.0_f32 / 255.0))
        };
        env.exec(&format!("qualityBytes[{byte}] = {channel}"))
            .unwrap();
    }
}

const CHANGED_GLOBALS_PROBE: &str = r#"
        local names = {'ITEM_POOR_COLOR', 'ITEM_STANDARD_COLOR', 'ITEM_GOOD_COLOR',
            'ITEM_SUPERIOR_COLOR', 'ITEM_EPIC_COLOR', 'ITEM_LEGENDARY_COLOR',
            'ITEM_ARTIFACT_COLOR', 'ITEM_SCALING_STAT_COLOR', 'ITEM_WOW_TOKEN_COLOR'}
        local rows = {[0] = '9d9d9d', 'ffffff', '1eff00', '0070dd', 'a335ee', 'ff8000',
            'e6cc80', '00ccff', '00ccff'}
        local function check(quality, why)
            local r, g, b, hex = C_Item.GetItemQualityColor(quality)
            local function channel(at)
                return qualityBytes[tonumber(rows[quality]:sub(at, at + 1), 16)]
            end
            assert(r == channel(1) and g == channel(3) and b == channel(5), why .. ' ' .. quality)
            assert(hex == 'ff' .. rows[quality], why .. ' ' .. hex)
        end
        for i, name in ipairs(names) do
            _G[name] = {r = 0, g = 0, b = 0, a = 1}
            check(i - 1, 'table')
        end
        ITEM_EPIC_COLOR = 7
        check(4, 'number')
        ITEM_EPIC_COLOR = nil
        check(4, 'nil')
        assert(_G.ITEM_EPIC_COLOR == nil, 'a cleared color stays nil')
        for _, quality in ipairs({-1, 9}) do
            local r, g, b, hex = C_Item.GetItemQualityColor(quality)
            assert(r == 1 and g == 0 and b == 1 and hex == 'ffff00ff', 'fallback ' .. quality)
        end
    "#;

/// The consumer gets the row, also when the addon replaced the global.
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

    env.exec("ITEM_STANDARD_COLOR = {r = 0, g = 0, b = 0, a = 1}")
        .unwrap();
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
            local expected = {r = 1, g = 1, b = 1}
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
        "MerchantFrame_GetProductInfo colour must match the ITEM_STANDARD_COLOR row: {}",
        mismatch.unwrap_or_default()
    );
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_ui_parent_builds_colors_from_the_client_rows() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_color_globals(&env);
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
    let root = crate::common::blizzard_ui_dir();
    crate::common::load_blizzard_addon_lua_files(
        &env,
        &root,
        "Blizzard_SharedXMLBase",
        &[
            "TableUtil.lua",
            "EnumUtil.lua",
            "FunctionUtil.lua",
            "MathUtil.lua",
            "CallbackRegistry.lua",
            "CvarUtil.lua",
        ],
    );
    let source =
        std::fs::read_to_string(root.join("Blizzard_UIParent/Mists/UIParent.lua")).unwrap();
    env.exec(&source)
        .expect("execute selected original Mists UIParent consumer");
    env.exec(
        r#"
        local rows = {[0] = '9d9d9d', 'ffffff', '1eff00', '0070dd', 'a335ee', 'ff8000',
            'e6cc80', '00ccff', '00ccff'}
        for quality = 0, 8 do
            local actual, row = ITEM_QUALITY_COLORS[quality], rows[quality]
            local function near(channel, at)
                return math.abs(channel - tonumber(row:sub(at, at + 1), 16) / 255) < 1e-6
            end
            assert(near(actual.r, 1) and near(actual.g, 3) and near(actual.b, 5), quality)
        end
    "#,
    )
    .expect("UIParent quality entries use the client rows");
}
