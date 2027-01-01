#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common;
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn game_ui_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("initialize game UI environment");
    env.set_screen_size(1024.0, 768.0);
    common::load_game_startup_inventory(&env);
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

fn addon_createframe_probe() -> tempfile::TempDir {
    let addon = tempfile::tempdir().expect("create tainted addon fixture");
    std::fs::write(
        addon.path().join("CreateFrameDefaultsProbe.toc"),
        "## Title: CreateFrameDefaultsProbe\nProbe.lua\n",
    )
    .expect("write probe TOC");
    std::fs::write(
        addon.path().join("Probe.lua"),
        r#"
        EquipmentFlyout_Show(CharacterHandsSlot)
        local tooltip = CreateFrame("GameTooltip", nil, UIParent, "GameTooltipTemplate")
        local ordinary = CreateFrame("Frame", nil, UIParent)
        CreateFrameDefaultsProbe = { tooltip = tooltip, ordinary = ordinary }
        "#,
    )
    .expect("write tainted addon probe");
    addon
}

fn assert_item_button_and_tooltip_contract(env: &WowLuaEnv) {
    let result: (bool, bool, bool, bool, bool, String, String) = env
        .eval(
            r#"
            local probe = CreateFrameDefaultsProbe
            local expectedA = C_Item.GetItemIconByID(2933)
            local expectedB = C_Item.GetItemIconByID(15855)
            local count, seenA, seenB, parents = 0, false, false, true
            for _, button in ipairs(EquipmentFlyoutFrame.buttons) do
                if button:IsShown() then
                    count = count + 1
                    local texture = button.icon:GetTexture()
                    seenA = seenA or texture == expectedA
                    seenB = seenB or texture == expectedB
                    parents = parents and button.icon:GetParent() == button
                        and button.IconBorder:GetParent() == button
                end
            end
            return EquipmentFlyoutFrame:IsShown(), count >= 2,
                expectedA ~= expectedB, seenA and seenB, parents,
                probe.tooltip:GetFrameStrata(), probe.ordinary:GetFrameStrata()
            "#,
        )
        .expect("query original equipment flyout and constructor behavior");
    assert_eq!(
        result,
        (
            true,
            true,
            true,
            true,
            true,
            "TOOLTIP".into(),
            "MEDIUM".into()
        )
    );
}

fn assert_inventory_candidates_are_supplied(env: &WowLuaEnv) {
    let count: i32 = env
        .eval(
            r#"
            local candidates = {}
            GetInventoryItemsForSlot(10, candidates)
            local count = 0
            for _ in pairs(candidates) do count = count + 1 end
            return count
            "#,
        )
        .expect("query host-supplied candidates");
    assert_eq!(count, 2);
}

fn assert_map_canvas_contract(env: &WowLuaEnv) {
    let contract: (bool, bool) = env
        .eval(
            r#"
            local scroll = WorldMapFrame.ScrollContainer
            return scroll:GetParent() == WorldMapFrame,
                WorldMapFrame:GetCanvasContainer() == scroll
                    and WorldMapFrame:GetCanvas() == scroll.Child
            "#,
        )
        .expect("query XML-published MapCanvas child and methods");
    assert_eq!(contract, (true, true));
}

fn supply_createframe_inventory_candidates(env: &WowLuaEnv) {
    env.exec(
        r#"
        A_Admin.SetPlayerPresent(true)
        A_Admin.EquipItem(11, 2933)
        A_Admin.EquipItem(12, 15855)
        local linkA = select(2, C_Item.GetItemInfo(2933))
        local linkB = select(2, C_Item.GetItemInfo(15855))
        A_Admin.SetInventorySlotCandidates(10, false, {
            { equipmentSlot = 11, link = linkA },
            { equipmentSlot = 12, link = linkB },
        }, {
            slotNames = { HandsSlot = 10 },
            carriedEnabled = true,
            carriedCount = 2,
            interactionGuidNonzero = false,
            transmogReady = false,
        })
        "#,
    )
    .expect("supply two candidates to the original equipment flyout");
}

#[test]
fn original_consumers_get_constructor_defaults_and_xml_children() {
    let env = game_ui_env();
    supply_createframe_inventory_candidates(&env);
    assert_inventory_candidates_are_supplied(&env);
    let addon = addon_createframe_probe();
    load_addon(
        &env.loader_env(),
        &addon.path().join("CreateFrameDefaultsProbe.toc"),
    )
    .expect("load addon-tainted CreateFrame caller");
    assert_item_button_and_tooltip_contract(&env);
    assert_map_canvas_contract(&env);
}
