const SET_OVERRIDES_LUA: &str = r#"
assert(type(ColorManager) == "table", "original ColorManager must load")
local qualities = { Enum.ItemQuality.Rare, Enum.ItemQuality.Epic }
local colors = { CreateColor(32 / 255, 64 / 255, 96 / 255), CreateColor(128 / 255, 160 / 255, 192 / 255) }
for index, quality in ipairs(qualities) do
    local override = ITEM_QUALITY_OVERRIDES[quality]
    assert(override ~= nil, "quality must map to a color override")
    C_ColorOverrides.SetColorOverride(override, colors[index])
end
"#;

// VERIFIED ordinary publication: Retail 70688 reciprocal multiply, Forever 70707 division.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const MERCHANT_COLOR_PROBE: &str = r#"
assert(type(MerchantFrame_GetProductInfo) == 'function')
local button = CreateFrame('Button')
button:SetID(1)
local cases = {
    {1, 0, 3, 6, 7, 'ff030607'},
    {4, 19168, 30, 53, 221, 'ff1e35dd'},
}
for _, case in ipairs(cases) do
    local quality, itemID, r, g, b, text = unpack(case)
    C_ColorOverrides.SetColorOverride(quality, CreateColor(r/255, g/255, b/255, 1))
    button.name, button.link = 'Currency', nil
    if itemID ~= 0 then
        local name, link, actualQuality = C_Item.GetItemInfo(itemID)
        assert(name and link and actualQuality == quality)
        button.link = link
    end
    local info = MerchantFrame_GetProductInfo(button)
    local red, green, blue, hex = C_Item.GetItemQualityColor(quality)
    assert(info.color[1] == red and info.color[2] == green and info.color[3] == blue)
    assert(red == expectedChannels[r] and green == expectedChannels[g] and blue == expectedChannels[b])
    assert(hex == text and select('#', C_Item.GetItemQualityColor(quality)) == 4)
end
C_ColorOverrides.SetColorOverride(7, CreateColor(3/255, 6/255, 7/255, 1))
for _, quality in ipairs({7, 8}) do
    local r, g, b, hex = C_Item.GetItemQualityColor(quality)
    assert(r == expectedChannels[3] and g == expectedChannels[6] and b == expectedChannels[7])
    assert(hex == 'ff030607')
end
local r, g, b, text = C_Item.GetItemQualityColor(9)
assert(r == 1 and g == 0 and b == 1 and text == 'ffff00ff')
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn merchant_quality_publication_70688_70707() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_UIPanels_Game"],
        &[],
        |env, _| {
            let channels = [3, 6, 7, 30, 53, 221];
            let values = if ACTIVE == ClientProfile::Retail {
                [0.011764707043766975, 0.02352941408753395, 0.027450982481241226,
                 0.11764706671237946, 0.20784315466880798, 0.8666667342185974]
            } else {
                [0.0117647061124444, 0.0235294122248888, 0.027450980618596077,
                 0.11764705926179886, 0.2078431397676468, 0.8666666746139526]
            };
            env.exec("expectedChannels = {}").unwrap();
            for (channel, expected) in channels.into_iter().zip(values) {
                env.exec(&format!("expectedChannels[{channel}] = {expected}")) .unwrap();
            }
            env.exec(MERCHANT_COLOR_PROBE).unwrap();
        },
    );
}

const ASSERT_PUBLISHED_COLORS_LUA: &str = r#"
local qualities = { Enum.ItemQuality.Rare, Enum.ItemQuality.Epic }
local colors = { CreateColor(32 / 255, 64 / 255, 96 / 255), CreateColor(128 / 255, 160 / 255, 192 / 255) }
for index, quality in ipairs(qualities) do
    local data = ITEM_QUALITY_COLORS[quality]
    assert(type(data) == "table", "original ColorManager must publish table data")
    assert(data.GetRGB == nil and data.GetRGBA == nil, "entry must remain plain data")
    local red, green, blue = data.color:GetRGB()
    local expected = colors[index]
    assert(math.abs(red - expected.r) < 0.000001)
    assert(math.abs(green - expected.g) < 0.000001)
    assert(math.abs(blue - expected.b) < 0.000001)
    assert(data.hex == expected:GenerateHexColorMarkup())
    assert(ColorManager.GetColorDataForItemQuality(quality) == data)
end
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_color_manager_publishes_plain_item_quality_data_for_overrides() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &[],
        &[],
        |env, _| {
            let (loaded, reason): (bool, Option<String>) = env
                .eval(r#"return C_AddOns.LoadAddOn("Blizzard_ArtifactUI")"#)
                .expect("Blizzard_ArtifactUI must load through C_AddOns");
            assert!(loaded, "Blizzard_ArtifactUI should load: {reason:?}");
            env.exec(SET_OVERRIDES_LUA)
                .expect("C_ColorOverrides must accept the two supplied colors");
            env.fire_event("ACCOUNT_CVARS_LOADED")
                .expect("ColorManager must refresh on ACCOUNT_CVARS_LOADED");
            env.exec(ASSERT_PUBLISHED_COLORS_LUA)
                .expect("original ColorManager must publish the supplied quality colors");
        },
    );
}
