#![cfg(feature = "client-retail")]

//! The `mouseover` unit is the unit of the unit frame under the pointer
//! (`docs/specs/mouseover-unit.md`). The frames are the frames of the vendor UI.

use wow_ui_sim::lua_api::WowLuaEnv;

const SETUP: &str = r#"
A_Admin.SetPartySize(2)
A_Admin.SetPartyMember(1, 'Thrynn', 1, 20)
A_Admin.SetPartyMember(2, 'Branna', 2, 20)
A_Admin.SetPartyMemberHealth(1, 1234, 5000)
PlayerHealthBar = PlayerFrame.PlayerFrameContent.PlayerFrameContentMain.HealthBarsContainer.HealthBar
PartyHealthBar = PartyFrame.MemberFrame1.HealthBarContainer.HealthBar
assert(PlayerFrame:IsVisible() and PartyFrame.MemberFrame1:IsVisible())
mouseoverEvents = {}
local watcher = CreateFrame('Frame')
watcher:RegisterEvent('UPDATE_MOUSEOVER_UNIT')
watcher:SetScript('OnEvent', function()
    table.insert(mouseoverEvents, UnitExists('mouseover') and UnitName('mouseover') or '-')
end)
function hover(frame)
    A_Admin.SetMouseOverFrame(frame)
end
"#;

fn run_script(env: &WowLuaEnv, script: &str) {
    env.exec(SETUP).expect("party and player unit frames");
    env.exec(script).expect("mouseover unit");
}

prefork_full_ui_case! {
fn pointer_over_the_player_and_a_party_frame_names_their_units(env: &WowLuaEnv) {
    run_script(env, r#"
        assert(not UnitExists('mouseover') and UnitGUID('mouseover') == nil)

        hover(PlayerFrame)
        assert(UnitExists('mouseover') and UnitName('mouseover') == UnitName('player'))
        assert(UnitGUID('mouseover') == UnitGUID('player'))

        -- A health bar takes the unit of its unit frame.
        hover(PartyHealthBar)
        assert(UnitName('mouseover') == 'Thrynn', tostring(UnitName('mouseover')))
        assert(UnitGUID('mouseover') == UnitGUID('party1'))
        assert(UnitIsUnit('mouseover', 'party1') and not UnitIsUnit('mouseover', 'party2'))
        assert(UnitHealth('mouseover') == 1234 and UnitHealthMax('mouseover') == 5000)
        assert(select(2, UnitClass('mouseover')) == 'WARRIOR' and UnitIsPlayer('mouseover'))
        assert(UnitInParty('mouseover'))

        hover(PlayerHealthBar)
        assert(UnitGUID('mouseover') == UnitGUID('player'))
    "#);
}
}

prefork_full_ui_case! {
fn the_event_is_sent_when_the_unit_under_the_pointer_changes(env: &WowLuaEnv) {
    run_script(env, r#"
        local plain = CreateFrame('Button', 'MouseoverPlainProbe', UIParent)
        plain:SetSize(10, 10)
        plain:SetPoint('CENTER')

        hover(PlayerFrame)
        hover(PlayerHealthBar) -- the same unit
        hover(PartyFrame.MemberFrame1)
        hover(plain)
        hover(nil)
        local seen = table.concat(mouseoverEvents, ',')
        assert(seen == UnitName('player') .. ',Thrynn,-', seen)
        assert(not UnitExists('mouseover') and UnitName('mouseover') == 'Unknown')
    "#);
}
}

prefork_full_ui_case! {
fn a_unit_frame_that_hides_under_the_pointer_has_no_mouseover_unit(env: &WowLuaEnv) {
    run_script(env, r#"
        hover(PartyHealthBar)
        PartyFrame.MemberFrame1:Hide()
        assert(not UnitExists('mouseover') and UnitGUID('mouseover') == nil)
        PartyFrame.MemberFrame1:Show()
        assert(UnitName('mouseover') == 'Thrynn')

        -- A change of the unit of the frame is seen with a pointer that does not move.
        PartyFrame.MemberFrame1:SetAttribute('unit', 'party2')
        assert(UnitName('mouseover') == 'Branna')
    "#);
}
}

prefork_full_ui_case! {
fn a_frame_with_a_derived_unit_resolves_through_that_unit(env: &WowLuaEnv) {
    run_script(env, r#"
        local frame = CreateFrame('Button', 'MouseoverDerivedProbe', UIParent, 'SecureUnitButtonTemplate')
        frame:SetSize(50, 50)
        frame:SetPoint('CENTER')
        SecureUnitButton_OnLoad(frame, 'targettarget')
        TargetUnit('party1')
        hover(frame)
        assert(not UnitExists('mouseover'))
        assert(SecureCmdOptionParse('[@mouseover,exists] yes; no') == 'no')
    "#);
    let guid: String = env.eval("return UnitGUID('party2')").unwrap();
    env.state()
        .borrow_mut()
        .unit_target_guids
        .insert("target".to_owned(), guid);
    env.exec(r#"
        assert(UnitExists('targettarget') and UnitExists('mouseover'))
        assert(UnitGUID('mouseover') == UnitGUID('party2'))
        assert(SecureCmdOptionParse('[@mouseover,exists] yes; no') == 'yes')
    "#)
    .expect("derived mouseover unit");
}
}

prefork_full_ui_case! {
fn a_mouseover_macro_casts_on_the_unit_under_the_pointer(env: &WowLuaEnv) {
    run_script(env, r#"
        local sent = {}
        local watcher = CreateFrame('Frame')
        watcher:RegisterEvent('UNIT_SPELLCAST_SENT')
        watcher:SetScript('OnEvent', function(_, _, unit, target)
            table.insert(sent, unit .. '>' .. tostring(target))
        end)
        local macro = '[@mouseover,exists] Flash of Light'

        A_Admin.SetPlayerPower(10000, 10000, 0)
        assert(SecureCmdOptionParse(macro) == nil)
        hover(PartyHealthBar)
        local spell, unit = SecureCmdOptionParse(macro)
        assert(spell == 'Flash of Light' and unit == 'mouseover', tostring(spell))
        CastSpellByName(spell, unit)
        hover(nil)
        assert(table.concat(sent, ',') == 'player>Thrynn', table.concat(sent, ','))
    "#);
}
}
