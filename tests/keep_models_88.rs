//! keep-models-88: three temporary Lua surfaces replaced by Rust models.
//!
//! 1. Merchant filter globals — Rust model on every profile.
//!    VERIFIED (Retail/Forever/PTR caches):
//!    `Blizzard_UIPanels_Game_Mainline.toc:33` (Retail) and
//!    `[Family]\MerchantFrame.lua [AllowLoadGameType mainline]`
//!    (Forever/PTR) select `Mainline/MerchantFrame.lua`; `:154`
//!    calls `ResetSetMerchantFilter()` in `MerchantFrame_OnShow`,
//!    `:33` calls `SetMerchantFilter(filter)`, `:40` reads
//!    `GetMerchantFilter()`. INFERRED: the same Rust state shape on
//!    Ptr/Mists/Wrath/Era/Anniversary; native initial value UNKNOWN.
//! 2. `C_GossipInfo.GetPoiForUiMapID` / `GetPoiInfo` — Rust model on
//!    every profile. VERIFIED (Retail/Forever/PTR/Mists/Era/
//!    Anniversary caches): `GossipDataProvider.lua:25` calls
//!    `GetPoiForUiMapID(mapID)` in `RefreshAllData` and `:28` calls
//!    `GetPoiInfo(mapID, gossipPoiID)`; the Mainline/Mists/Classic
//!    SharedMapDataProviders TOCs select `GossipDataProvider.xml:3`
//!    which loads that Lua. Wrath has no such provider in its cache.
//!    INFERRED: supplying a POI via `A_Admin.SetGossipPoi` and
//!    reading it back on every profile. Nil/false shapes preserved.
//! 3. `C_UnitAuras` group-buff settings — Rust model widened to Ptr
//!    and Mists (Retail/Forever already Rust; Wrath/Era/Anniversary
//!    never registered them and still do not). VERIFIED
//!    (Retail/Forever/PTR caches): `AuraUtil.lua:704` reads
//!    `GetGroupBuffVisualAlerts()` in
//!    `GroupBuffMixin:RefreshGroupBuffVisualAlerts`;
//!    `Blizzard_FrameXMLUtil.toc` selects `AuraUtil.lua` with
//!    `AllowLoad: Game` on every profile. INFERRED: the same
//!    copy-in/copy-out rows and change events on Ptr/Mists. Wrath's
//!    cache has no CooldownViewer group-buff consumer, and the old
//!    Lua fallback was gated on `retail-12-1-0`, so no profile loses
//!    a registration it previously had.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

/// Distinct filter values round-trip and the reset restores the
/// class-filter value 2 used by `MerchantFrame_OnShow`; a constant
/// or no-op producer fails the distinct-value assertions.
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

/// The getters must be the Rust producer, not the retired Lua
/// fallback (embedded Lua reports source `=(string)`).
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

/// A supplied POI is read back by map ID on every profile; an
/// unsupplied map returns one nil. Distinct maps reject constants.
#[test]
fn gossip_poi_lookup_returns_supplied_poi_on_every_profile() {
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

/// The POI getters must be the Rust producer on every profile.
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

/// Distinct alert rows and hidden IDs round-trip copy-in/copy-out;
/// distinct inputs reject constant producers. Ptr and Mists only
/// (Retail/Forever already use the Rust model; Wrath/Era/Anniversary
/// never registered these and stay unregistered).
#[test]
#[cfg(any(feature = "client-ptr", feature = "client-mists"))]
fn group_buff_settings_round_trip_copies_on_ptr_and_mists() {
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
/// Ptr and Mists only.
#[test]
#[cfg(any(feature = "client-ptr", feature = "client-mists"))]
fn group_buff_setters_notify_listeners_on_ptr_and_mists() {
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
