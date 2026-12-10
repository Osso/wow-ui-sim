#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const OPEN_LINK: &str = r#"
    A_Admin.SetManualClock(100)
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    ToggleCollectionsJournal(2)
    A_Admin.AdvanceTime(.4)
    local function open(id)
        local text = GetBattlePetAbilityHyperlink(id, 1000, 250, 250)
        local payload = assert(text:match('|H([^|]+)|h'))
        local chat = ChatFrame1
        chat:AddMessage(text)
        chat:GetScript('OnHyperlinkClick')(chat, payload, text, 'LeftButton')
        A_Admin.AdvanceTime(.4)
        local tip = FloatingPetBattleAbilityTooltip
        assert(tip:IsVisible() and tip.Description:IsVisible())
        return tip
    end
"#;

fn check_proc_tooltip(env: &WowLuaEnv, id: u32, name: &str, clause: &str) {
    env.exec(&format!(
        r#"{OPEN_LINK}
        local tip = open({id})
        assert(tip.Name:GetText() == '{name}')
        local text = tip.Description:GetText()
        assert(not text:find('DATA ERROR', 1, true), text)
        assert(text:find('{clause}', 1, true), text)
    "#
    ))
    .unwrap();
}

// EMULATED amounts from authenticated matching-key rows and the original stock
// parser at supplied stats; R88h258 does not establish live 70783 text.
prefork_full_ui_case! {
fn call_lightning_link_displays_proc_bonus(env: &WowLuaEnv) {
    check_proc_tooltip(env, 204, "Call Lightning", "27 bonus Mechanical damage");
}
}

prefork_full_ui_case! {
fn leech_life_link_displays_proc_healing(env: &WowLuaEnv) {
    check_proc_tooltip(env, 383, "Leech Life", "restores 135 health");
}
}

fn check_family_hints(env: &WowLuaEnv, id: u32, name: &str) {
    env.exec(&format!(r#"{OPEN_LINK}
        local tip = open({id})
        assert(tip.Name:GetText() == '{name}')
        assert(not tip.StrongAgainstLabel:IsVisible() and not tip.WeakAgainstLabel:IsVisible(), 'heal family hints visible')
        assert(not tip.StrongAgainstIcon:IsVisible() and not tip.WeakAgainstIcon:IsVisible())
        tip:Hide()
        tip = open(384)
        assert(tip.Name:GetText() == 'Metal Fist')
        assert(tip.StrongAgainstLabel:IsVisible() and tip.WeakAgainstLabel:IsVisible(), 'attack family hints hidden')
    "#)).unwrap();
}

// INFERRED 70783 result from the verified 70688 mask-2 field and matching rows.
prefork_full_ui_case! {
fn healing_wave_link_suppresses_family_hints(env: &WowLuaEnv) {
    check_family_hints(env, 123, "Healing Wave");
}
}

prefork_full_ui_case! {
fn repair_link_suppresses_family_hints(env: &WowLuaEnv) {
    check_family_hints(env, 278, "Repair");
}
}
