//! The default items of each class. See `docs/specs/client-item-tables.md`.
#![cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const SPECIALIZATIONS: bool = cfg!(feature = "retail-12-1-5");

fn run(script: &str) {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        r#"
        SPECIALIZATIONS = {SPECIALIZATIONS}
        function worn()
            return GetInventoryItemID("player", 16), GetInventoryItemID("player", 17), GetInventoryItemID("player", 18)
        end
        {script}
        "#
    ))
    .unwrap();
}

/// Class, level and proficiency of each item fit.
#[test]
fn each_class_wears_items_that_it_can_use() {
    run(r#"
        local checked = 0
        if SPECIALIZATIONS then A_Admin.SetPlayerLevel(90) end
        for class = 1, 13 do
            A_Admin.SetPlayerClass(class)
            if select(3, UnitClass("player")) == class then
                for spec = 1, SPECIALIZATIONS and GetNumSpecializations() or 1 do
                    if SPECIALIZATIONS then A_Admin.SetSpec(spec) end
                    for slot = 1, 18 do
                        local id = GetInventoryItemID("player", slot)
                        assert(not id or C_PlayerInfo.CanUseItem(id), class .. "/" .. spec .. ": " .. tostring(id))
                    end
                    checked = checked + 1
                end
            end
        end
        assert(checked >= 9, checked)
        "#);
}

#[test]
fn a_hunter_shoots_with_the_default_weapon() {
    run(r#"
        A_Admin.SetPlayerClass(3)
        local spell = SPECIALIZATIONS and 185358 or 3044 -- Arcane Shot
        local usable, noPower = C_Spell.IsSpellUsable(spell)
        assert(usable or noPower, "gray with " .. tostring(worn()))
        "#);
}

#[test]
fn a_change_of_the_class_publishes_the_new_items() {
    run(r#"
        local changed = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("PLAYER_EQUIPMENT_CHANGED")
        frame:SetScript("OnEvent", function(_, _, slot, isEmpty) changed[slot] = isEmpty end)
        local sword, shield = worn()
        A_Admin.SetPlayerClass(4)
        local dagger, second = worn()
        assert(dagger ~= sword and second ~= shield and second)
        assert(changed[16] == false and changed[17] == false)
        A_Admin.SetPlayerClass(8)
        local staff, none = worn()
        assert(staff ~= dagger and none == nil and changed[17] == true)
        A_Admin.SetPlayerClass(2)
        if SPECIALIZATIONS then A_Admin.SetSpec(2) end
        local first, last = worn()
        assert(first == sword and last == shield, "the Paladin again")
        "#);
}

#[test]
fn an_item_of_the_user_stays() {
    run(r#"
        local _, shield = worn()
        local chest = GetInventoryItemID("player", 5)
        local sword = SPECIALIZATIONS and 229168 or 2849
        A_Admin.EquipItem(16, sword)
        A_Admin.SetPlayerClass(8)
        local first, second = worn()
        assert(first == sword and second == shield, "the weapons")
        assert(GetInventoryItemID("player", 5) ~= chest, "the chest is a default one")
        A_Admin.UnequipItem(5)
        A_Admin.SetPlayerClass(3)
        assert(GetInventoryItemID("player", 5) == nil, "the empty slot")
        "#);
}
