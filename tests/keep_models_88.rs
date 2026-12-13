// keep-models-88 narrowed: Rust models stay only on the Retail and
// Forever profiles base already covered. Every other profile (Ptr,
// Mists, Wrath, Era, Anniversary) keeps base publication and behavior.
//
// 1. Merchant filter — Rust trio + `GetMerchantItemID` only on
//    Retail/Forever (base gate). Ptr keeps the Lua-local pair plus
//    the inferred reset; Mists/Wrath/Era/Anniversary keep the
//    Lua-local pair and publish no `GetMerchantItemID`.
// 2. Gossip POI — Rust getters and `A_Admin.SetGossipPoi` only on
//    Retail/Forever (base gate). Other profiles keep the base Lua
//    nil default. `inBattleMap` is always a boolean: base fabricated
//    `false` as the admin default (INFERRED); an explicit 8th admin
//    argument overrides it.
// 3. Group-buff settings — Rust model only on Retail/Forever (base
//    gate). Ptr keeps base Lua-local whole-table storage, so mixed
//    keyed and array tables round-trip unchanged.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

fn is_rust_profile() -> bool {
    cfg!(any(feature = "client-retail", feature = "client-wowforever"))
}

fn is_ptr() -> bool {
    cfg!(feature = "client-ptr")
}

/// Retail/Forever: distinct filter values round-trip and the reset
/// restores the class-filter value 2 used by `MerchantFrame_OnShow`.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn merchant_filter_round_trips_distinct_values_and_reset_restores_class() {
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

/// Ptr keeps base behavior: the Lua-local pair round-trips and the
/// inferred reset publishes (VERIFIED base `merchant_filter_state`).
#[cfg(feature = "client-ptr")]
#[test]
fn merchant_filter_ptr_keeps_base_lua_local_pair_and_reset() {
    let env = env();
    env.exec(
        r#"
        assert(GetMerchantFilter() == 0)
        SetMerchantFilter(3)
        assert(GetMerchantFilter() == 3)
        assert(type(ResetSetMerchantFilter) == "function")
        ResetSetMerchantFilter()
        assert(GetMerchantFilter() == 2)
        SetMerchantFilter(nil)
        assert(GetMerchantFilter() == 0)
        assert(GetMerchantItemID == nil)
        "#,
    )
    .unwrap();
}

/// Mists/Wrath/Era/Anniversary keep the Lua-local pair only: get/set
/// round-trip, no reset, no `GetMerchantItemID` (base publication).
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn merchant_filter_lua_local_pair_on_classic_profiles() {
    let env = env();
    env.exec(
        r#"
        assert(GetMerchantFilter() == 0)
        SetMerchantFilter(3)
        assert(GetMerchantFilter() == 3)
        SetMerchantFilter(nil)
        assert(GetMerchantFilter() == 0)
        assert(ResetSetMerchantFilter == nil)
        assert(GetMerchantItemID == nil)
        "#,
    )
    .unwrap();
}

/// Retail/Forever: the trio must be the Rust producer, not Lua.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn merchant_filter_getter_is_rust_producer() {
    let env = env();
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
}

/// Retail/Forever with an extended cost: after the BoE filter only
/// 1728 (raw slot 2) is visible, so list, item ID, affordability,
/// and the merchant-cost tooltip at visible index 1 all select raw
/// slot 2 — never the raw first offer 6948.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn merchant_filtered_index_agrees_for_extended_cost() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetMerchantItems({ 6948, 1728 })
        A_Admin.SetPlayerPresent(true)
        A_Admin.SetMoney(100000)
        A_Admin.SetMerchantOfferCost(1, 1, { { 6948, 1 } })
        A_Admin.SetMerchantOfferCost(2, 99999999, { { 159, 1 } })
        SetMerchantFilter(7)
        assert(GetMerchantNumItems() == 1)
        assert(GetMerchantItemID(1) == 1728)
        assert(CanAffordMerchantItem(1) == false, "visible row is the expensive offer")
        assert(select('#', C_TooltipInfo.GetMerchantCostItem(1, 1)) == 1)
        local cost = C_TooltipInfo.GetMerchantCostItem(1, 1)
        assert(cost.id == 159, "cost tooltip must name the visible offer cost")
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

/// Retail/Forever: a supplied POI reads back by map ID; an unsupplied
/// map returns one nil. Distinct values reject constants.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn gossip_poi_lookup_returns_supplied_poi() {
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

/// Retail/Forever: POI getters must be the Rust producer.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn gossip_poi_getters_are_rust_producers() {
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

/// Retail/Forever: `inBattleMap` is always a boolean. The 7-arg admin
/// call keeps the base default `false` (INFERRED documented default);
/// an explicit 8th argument overrides it.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn gossip_poi_in_battle_map_is_always_boolean() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetGossipPoi(84, 7, "Default", 0.25, 0.75, "TestAtlas", 3)
        local info = C_GossipInfo.GetPoiInfo(84, 7)
        assert(info.inBattleMap == false, "base admin default is false")
        A_Admin.SetGossipPoi(84, 7, "Flagged", 0.25, 0.75, "TestAtlas", 3, true)
        info = C_GossipInfo.GetPoiInfo(84, 7)
        assert(info.inBattleMap == true)
        "#,
    )
    .unwrap();
}

/// Non-Retail/Forever profiles keep the base Lua nil default: no Rust
/// POI getters and no admin effect.
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn gossip_poi_keeps_base_nil_default_off_retail_forever() {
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
}

/// Retail/Forever: distinct alert rows and hidden IDs round-trip
/// copy-in/copy-out; distinct inputs reject constant producers.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn group_buff_settings_round_trip_copies() {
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

/// Retail/Forever: the setters dispatch the change events the
/// selected AuraUtil consumer listens for.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn group_buff_setters_notify_listeners() {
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

/// Ptr keeps base whole-table Lua storage: mixed keyed and array
/// tables round-trip unchanged through the delegates and getters
/// (`test_patch_12_1_group_buff_bridges` shape).
#[cfg(feature = "client-ptr")]
#[test]
fn group_buff_ptr_round_trips_whole_tables() {
    let env = env();
    env.exec(
        r#"
        CooldownManagerLayout_SetGroupBuffVisualAlerts({ [789] = true })
        local alerts = CooldownManagerLayout_GetGroupBuffVisualAlerts()
        assert(alerts[789] == true, "keyed alert lost: " .. tostring(alerts[789]));
        CooldownManagerLayout_SetHiddenGroupBuffs({ [987] = true })
        assert(CooldownManagerLayout_GetHiddenGroupBuffs()[987] == true)
        local mixed = { [555] = true, { spellID = 1459, visualValue = 2 } }
        C_UnitAuras.SetGroupBuffVisualAlerts(mixed)
        local round = C_UnitAuras.GetGroupBuffVisualAlerts()
        assert(round == mixed and round[555] == true and round[1].spellID == 1459)
        "#,
    )
    .unwrap();
}

/// Mists/Wrath/Era/Anniversary register no group-buff functions and
/// dispatch no group-buff events (base behavior).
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

// Profile dispatch guards keep helpers referenced on every profile.
#[test]
fn keep_models_profile_guards() {
    let _ = is_rust_profile();
    let _ = is_ptr();
}
