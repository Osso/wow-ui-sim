//! `C_ActionBar` slot mutation + profession-quality probes consumed by
//! Blizzard_ActionBar.
//!
//! - `ForceUpdateAction(slot)` fires `ACTIONBAR_SLOT_CHANGED`.
//! - `GetProfessionQualityInfo(slot)` reads `state.action_profession_quality`.

use wow_ui_sim::lua_api::{ProfessionQualityInfo, WowLuaEnv};

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("env")
}

/// The stock `ActionButton.lua` of Mists, Era and Anniversary names it, but the clients do not have
/// it (clean room 353). No stock Wrath file uses `C_ActionBar`.
#[cfg(not(modern_retail_api))]
#[test]
fn put_action_in_slot_is_absent_on_classic_clients() {
    assert!(
        env()
            .eval::<bool>("return C_ActionBar.PutActionInSlot == nil")
            .unwrap()
    );
}

#[test]
fn force_update_action_fires_event_for_slot() {
    let env = env();
    let (call_count, slot_arg): (i64, i64) = env
        .eval(
            r#"
            _G.__seen = {}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("ACTIONBAR_SLOT_CHANGED")
            frame:SetScript("OnEvent", function(_, _, slot)
                table.insert(_G.__seen, slot)
            end)
            C_ActionBar.ForceUpdateAction(7)
            return #_G.__seen, _G.__seen[1] or -1
            "#,
        )
        .unwrap();
    assert_eq!(call_count, 1);
    assert_eq!(slot_arg, 7);
}

#[test]
fn force_update_action_invalid_input_is_noop() {
    let env = env();
    let call_count: i64 = env
        .eval(
            r#"
            _G.__seen = {}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("ACTIONBAR_SLOT_CHANGED")
            frame:SetScript("OnEvent", function(_, _, slot)
                table.insert(_G.__seen, slot)
            end)
            C_ActionBar.ForceUpdateAction("bad")
            return #_G.__seen
            "#,
        )
        .unwrap();
    assert_eq!(call_count, 0);
}

#[test]
fn profession_quality_info_defaults_nil() {
    let env = env();
    let result: Option<bool> = env
        .eval(
            r#"
            local info = C_ActionBar.GetProfessionQualityInfo(1)
            if info == nil then return nil end
            return true
            "#,
        )
        .unwrap();
    assert!(
        result.is_none(),
        "missing slot should return nil so the overlay clears"
    );
}

#[test]
fn profession_quality_info_returns_state_table() {
    let env = env();
    env.state().borrow_mut().action_profession_quality.insert(
        1,
        ProfessionQualityInfo {
            inventory_quality: 3,
            icon_inventory: "Professions-Icon-Quality-Tier3-Inv".into(),
            icon_quality_container: "Professions-Icon-Quality-Tier3".into(),
        },
    );
    let (quality, inv, container): (i64, String, String) = env
        .eval(
            r#"
            local info = C_ActionBar.GetProfessionQualityInfo(1)
            return info.inventoryQuality, info.iconInventory, info.iconQualityContainer
            "#,
        )
        .unwrap();
    assert_eq!(quality, 3);
    assert_eq!(inv, "Professions-Icon-Quality-Tier3-Inv");
    assert_eq!(container, "Professions-Icon-Quality-Tier3");
}

#[cfg(any(modern_retail_api, classic_client_api))]
#[test]
fn profession_quality_reads_the_quality_of_the_same_record() {
    let env = env();
    env.state().borrow_mut().action_profession_quality.insert(
        1,
        ProfessionQualityInfo {
            inventory_quality: 3,
            icon_inventory: "inventory".into(),
            icon_quality_container: "container".into(),
        },
    );
    env.exec(
        "assert(C_ActionBar.GetProfessionQuality(1) == 3); \
         assert(C_ActionBar.GetProfessionQuality(2) == nil)",
    )
    .unwrap();
}

#[test]
fn profession_quality_info_invalid_input_returns_nil() {
    let env = env();
    let result: Option<bool> = env
        .eval(
            r#"
            local info = C_ActionBar.GetProfessionQualityInfo({})
            if info == nil then return nil end
            return true
            "#,
        )
        .unwrap();
    assert!(result.is_none());
}

#[test]
fn update_profession_quality_branches_on_state_presence() {
    // Mirrors ActionBarActionButtonMixin:UpdateProfessionQuality — show
    // the overlay when GetProfessionQualityInfo returns a table, clear
    // otherwise.
    let env = env();
    env.state().borrow_mut().action_profession_quality.insert(
        2,
        ProfessionQualityInfo {
            inventory_quality: 1,
            icon_inventory: "Atlas-Inv".into(),
            icon_quality_container: "Atlas-Container".into(),
        },
    );
    let (slot_with, slot_without): (bool, bool) = env
        .eval(
            r#"
            local function shouldShowOverlay(slot)
                local info = C_ActionBar.GetProfessionQualityInfo(slot)
                return info ~= nil
            end
            return shouldShowOverlay(2), shouldShowOverlay(99)
            "#,
        )
        .unwrap();
    assert!(slot_with, "slot with quality info should show overlay");
    assert!(
        !slot_without,
        "slot without quality info should clear overlay"
    );
}
