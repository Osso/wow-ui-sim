// keep-models-88: three temporary Lua surfaces replaced by Rust
// models — published only where the profile's own Blizzard cache
// declares the API.
//
// 1. Merchant filter globals — Rust trio (get/set/reset +
//    `GetMerchantItemID`) only on Retail/Ptr/Forever.
//    VERIFIED (Retail/Ptr/Forever caches): Mainline
//    `MerchantFrame.lua` calls `ResetSetMerchantFilter()` in
//    `MerchantFrame_OnShow`, `SetMerchantFilter(filter)`, reads
//    `GetMerchantFilter()`, and reads `GetMerchantItemID(index)`.
//    Mists/Era/Anniversary Vanilla/TBC frames call only
//    `GetMerchantItemID(index)` — published unfiltered there.
//    Wrath declares nothing and publishes nothing. Filtering must
//    not change `GetMerchantNumItems` where the trio is Lua-local.
// 2. `C_GossipInfo.GetPoiForUiMapID` / `GetPoiInfo` — Rust model
//    everywhere except Wrath. VERIFIED (Retail/Forever/Ptr/
//    Mists/Era/Anniversary caches): `GossipDataProvider.lua` calls
//    both; Wrath's cache has neither. `inBattleMap` is omitted
//    unless an admin argument supplies it.
// 3. `C_UnitAuras` group-buff settings — Rust model on Retail,
//    Ptr and Forever. VERIFIED (Retail/Ptr/Forever caches):
//    `AuraUtil.lua` reads both getters and listens for both
//    change events; CooldownViewer calls both setters. Mists,
//    Wrath, Era and Anniversary declare none of it (0 cache hits)
//    and register nothing. The Ptr layout delegates forward keyed
//    tables (`{[spellID] = true}`), which must round-trip.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

fn rust_filter_profiles() -> bool {
    cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))
}

/// Distinct filter values round-trip and the reset restores the
/// class-filter value 2 used by `MerchantFrame_OnShow`; a constant
/// or no-op producer fails the distinct-value assertions.
#[test]
fn merchant_filter_round_trips_distinct_values_and_reset_restores_class() {
    if !rust_filter_profiles() {
        // Lua-local pair on Mists/Wrath/Era/Anniversary: get/set
        // round-trip, but no reset global is published.
        let env = env();
        env.exec(
            r#"
            assert(GetMerchantFilter() == 0)
            SetMerchantFilter(3)
            assert(GetMerchantFilter() == 3)
            SetMerchantFilter(nil)
            assert(GetMerchantFilter() == 0)
            assert(ResetSetMerchantFilter == nil)
            "#,
        )
        .unwrap();
        return;
    }
    let env = env();
    env.exec(
        r#"
        assert(GetMerchantFilter() == 0)
        SetMerchantFilter(3)
        assert(GetMerchantFilter() == 3)
        SetMerchantFilter(7)
        assert(GetMerchantFilter() == 7)
        ResetSetMerchantFilter()
        assert(GetMerchantFilter() == 2)
        SetMerchantFilter(nil)
        assert(GetMerchantFilter() == 0)
        "#,
    )
    .unwrap();
}

/// On Rust-filter profiles the getters must be the Rust producer,
/// not the retired Lua fallback (embedded Lua reports source
/// `=(string)`). On Lua-local profiles the producer stays Lua.
#[test]
fn merchant_filter_getter_is_rust_producer() {
    let env = env();
    if rust_filter_profiles() {
        env.exec(
            r#"
            assert(debug.getinfo(GetMerchantFilter, "S").source ~= "=(string)",
                "GetMerchantFilter must be the Rust producer")
            assert(debug.getinfo(SetMerchantFilter, "S").source ~= "=(string)",
                "SetMerchantFilter must be the Rust producer")
            assert(debug.getinfo(ResetSetMerchantFilter, "S").source ~= "=(string)",
                "ResetSetMerchantFilter must be the Rust producer")
            "#,
        )
        .unwrap();
    } else {
        env.exec(
            r#"
            assert(ResetSetMerchantFilter == nil)
            assert(type(GetMerchantFilter) == "function")
            assert(type(SetMerchantFilter) == "function")
            "#,
        )
        .unwrap();
    }
}

/// Publication matrix: no `ResetSetMerchantFilter` off
/// Retail/Ptr/Forever; no `GetMerchantItemID` on Wrath.
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn merchant_filter_absent_on_mists_wrath_era_anniversary() {
    let env = env();
    env.exec(
        r#"
        assert(ResetSetMerchantFilter == nil)
        "#,
    )
    .unwrap();
    if cfg!(feature = "client-wrath") {
        env.exec("assert(GetMerchantItemID == nil)").unwrap();
    }
}

/// Mists/Era/Anniversary Vanilla/TBC frames call
/// `GetMerchantItemID(index)`; the value is the raw supplied item,
/// unaffected by the Lua-local filter pair.
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn merchant_item_id_unfiltered_on_mists_era_anniversary() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetMerchantItems({ 6948, 1728 })
        SetMerchantFilter(7)
        assert(GetMerchantNumItems() == 2)
        assert(GetMerchantItemID(1) == 6948)
        assert(GetMerchantItemID(2) == 1728)
        assert(select('#', GetMerchantItemID(3)) == 0)
        "#,
    )
    .unwrap();
}

/// On filtering profiles the tooltip identity must agree with the
/// filtered list identity: after selecting the BoE filter only
/// 1728 is visible, so index 1 and the merchant tooltip at index
/// 1 both resolve to 1728 (not the raw first offer 6948).
#[test]
fn merchant_tooltip_agrees_with_filtered_identity() {
    if !rust_filter_profiles() {
        return;
    }
    let env = env();
    env.exec(
        r#"
        A_Admin.SetMerchantItems({ 6948, 1728 })
        SetMerchantFilter(7)
        assert(GetMerchantNumItems() == 1)
        assert(GetMerchantItemID(1) == 1728)
        local tooltip = C_TooltipInfo.GetMerchantItem(1)
        assert(tooltip ~= nil and tooltip.lines ~= nil)
        local found = false
        for _, line in ipairs(tooltip.lines) do
            if line.leftText and tostring(line.leftText):find("Teebu", 1, true) then
                found = true
            end
        end
        assert(found, "merchant tooltip at filtered index 1 must name item 1728")
        "#,
    )
    .unwrap();
}

/// A supplied POI is read back by map ID; an unsupplied map returns
/// one nil. Distinct maps reject constants.
#[test]
fn gossip_poi_lookup_returns_supplied_poi() {
    if cfg!(feature = "client-wrath") {
        // Wrath keeps the base Lua nil default: no getter supplies
        // a POI and no admin effect is registered.
        let env = env();
        env.exec(
            r#"
            assert(type(C_GossipInfo.GetPoiForUiMapID) == "function")
            assert(select('#', C_GossipInfo.GetPoiForUiMapID(84)) == 1)
            assert(C_GossipInfo.GetPoiForUiMapID(84) == nil)
            assert(C_GossipInfo.GetPoiInfo == nil)
            assert(A_Admin.SetGossipPoi == nil)
            "#,
        )
        .unwrap();
        return;
    }
    let env = env();
    env.exec(
        r#"
        A_Admin.SetGossipPoi(84, 7, "Test Poi", 0.25, 0.75, "TestAtlas", 3)
        assert(C_GossipInfo.GetPoiForUiMapID(84) == 7)
        assert(select('#', C_GossipInfo.GetPoiForUiMapID(999)) == 1)
        assert(C_GossipInfo.GetPoiForUiMapID(999) == nil)
        local info = C_GossipInfo.GetPoiInfo(84, 7)
        assert(info ~= nil and info.name == "Test Poi")
        assert(info.textureIndex == 3 and info.atlasName == "TestAtlas")
        assert(info.position.x == 0.25 and info.position.y == 0.75)
        assert(select('#', C_GossipInfo.GetPoiInfo(84, 8)) == 0)
        "#,
    )
    .unwrap();
}

/// The POI getters must be the Rust producer (not Wrath).
#[test]
fn gossip_poi_getters_are_rust_producers() {
    if cfg!(feature = "client-wrath") {
        return;
    }
    let env = env();
    env.exec(
        r#"
        assert(debug.getinfo(C_GossipInfo.GetPoiForUiMapID, "S").source ~= "=(string)",
            "GetPoiForUiMapID must be the Rust producer")
        assert(debug.getinfo(C_GossipInfo.GetPoiInfo, "S").source ~= "=(string)",
            "GetPoiInfo must be the Rust producer")
        "#,
    )
    .unwrap();
}

/// Wrath registers neither POI getter nor the admin effect.
#[cfg(feature = "client-wrath")]
#[test]
fn gossip_poi_absent_on_wrath() {
    let env = env();
    env.exec(
        r#"
        assert(C_GossipInfo.GetPoiInfo == nil)
        assert(A_Admin.SetGossipPoi == nil)
        assert(C_GossipInfo.GetPoiForUiMapID(84) == nil)
        "#,
    )
    .unwrap();
}

/// `inBattleMap` comes only from an admin argument; unsupplied
/// means the field is omitted, never a fabricated constant.
#[test]
fn gossip_poi_in_battle_map_only_when_supplied() {
    if cfg!(feature = "client-wrath") {
        return;
    }
    let env = env();
    env.exec(
        r#"
        A_Admin.SetGossipPoi(84, 7, "No Flag", 0.25, 0.75, "TestAtlas", 3)
        local info = C_GossipInfo.GetPoiInfo(84, 7)
        assert(info.inBattleMap == nil)
        A_Admin.SetGossipPoi(84, 7, "Flagged", 0.25, 0.75, "TestAtlas", 3, true)
        info = C_GossipInfo.GetPoiInfo(84, 7)
        assert(info.inBattleMap == true)
        "#,
    )
    .unwrap();
}

/// Distinct alert rows and hidden IDs round-trip copy-in/copy-out;
/// distinct inputs reject constant producers. Retail/Ptr/Forever
/// only (Mists/Wrath/Era/Anniversary declare none of it).
#[test]
fn group_buff_settings_round_trip_copies() {
    if !rust_filter_profiles() {
        return;
    }
    let env = env();
    env.exec(
        r#"
        assert(debug.getinfo(C_UnitAuras.GetGroupBuffVisualAlerts, "S").source ~= "=(string)",
            "GetGroupBuffVisualAlerts must be the Rust producer")
        local rows = {
            { spellID = 1459, visualValue = 2 },
            { spellID = 21562, visualValue = 4 },
        }
        C_UnitAuras.SetGroupBuffVisualAlerts(rows)
        rows[1].visualValue = 99
        local stored = C_UnitAuras.GetGroupBuffVisualAlerts()
        assert(#stored == 2 and stored[1].spellID == 1459 and stored[1].visualValue == 2)
        assert(stored[2].spellID == 21562 and stored[2].visualValue == 4)
        stored[1].visualValue = 77
        assert(C_UnitAuras.GetGroupBuffVisualAlerts()[1].visualValue == 2)
        C_UnitAuras.SetHiddenGroupBuffs({ 1459, 21562 })
        local ids = C_UnitAuras.GetHiddenGroupBuffs()
        assert(#ids == 2 and ids[1] == 1459 and ids[2] == 21562)
        ids[1] = 1
        assert(C_UnitAuras.GetHiddenGroupBuffs()[1] == 1459)
        "#,
    )
    .unwrap();
}

/// The setters dispatch the change events the selected AuraUtil
/// consumer listens for; listeners observe the supplied rows.
/// Retail/Ptr/Forever only.
#[test]
fn group_buff_setters_notify_listeners() {
    if !rust_filter_profiles() {
        return;
    }
    let env = env();
    env.exec(
        r#"
        local seenAlerts, seenHidden
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("GROUP_BUFF_VISUAL_ALERTS_CHANGED")
        listener:RegisterEvent("HIDDEN_GROUP_BUFFS_CHANGED")
        listener:SetScript("OnEvent", function(_, event, payload)
            if event == "GROUP_BUFF_VISUAL_ALERTS_CHANGED" then
                seenAlerts = payload
            else
                seenHidden = payload
            end
        end)
        C_UnitAuras.SetGroupBuffVisualAlerts({ { spellID = 1459, visualValue = 3 } })
        C_UnitAuras.SetHiddenGroupBuffs({ 1459 })
        assert(seenAlerts ~= nil and seenAlerts[1].spellID == 1459)
        assert(seenAlerts[1].visualValue == 3)
        assert(seenHidden ~= nil and seenHidden[1] == 1459)
        "#,
    )
    .unwrap();
}

/// The PTR CooldownManagerLayout delegates forward keyed tables;
/// keyed entries must round-trip through the Rust readers instead
/// of vanishing (regression: `test_patch_12_1_group_buff_bridges`).
#[cfg(feature = "client-ptr")]
#[test]
fn group_buff_keyed_tables_round_trip() {
    let env = env();
    env.exec(
        r#"
        CooldownManagerLayout_SetGroupBuffVisualAlerts({ [789] = true })
        local alerts = CooldownManagerLayout_GetGroupBuffVisualAlerts()
        assert(alerts[789] == true, "keyed alert lost: " .. tostring(alerts[789]));
        CooldownManagerLayout_SetHiddenGroupBuffs({ [987] = true })
        assert(CooldownManagerLayout_GetHiddenGroupBuffs()[987] == true)
        local layout = {}
        CooldownManagerLayout_SetGroupBuffVisualAlerts(layout, { [555] = true })
        assert(C_UnitAuras.GetGroupBuffVisualAlerts()[555] == true)
        CooldownManagerLayout_SetHiddenGroupBuffs(layout, { [444] = true })
        assert(C_UnitAuras.GetHiddenGroupBuffs()[444] == true)
        "#,
    )
    .unwrap();
}

/// Mists/Wrath/Era/Anniversary declare no group-buff API, event,
/// or consumer: nothing is registered.
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn group_buff_absent_on_mists_wrath_era_anniversary() {
    let env = env();
    env.exec(
        r#"
        assert(C_UnitAuras.GetGroupBuffVisualAlerts == nil)
        assert(C_UnitAuras.SetGroupBuffVisualAlerts == nil)
        assert(C_UnitAuras.GetHiddenGroupBuffs == nil)
        assert(C_UnitAuras.SetHiddenGroupBuffs == nil)
        "#,
    )
    .unwrap();
}
