#![cfg(feature = "client-retail")]

//! The `mouseover` unit is the unit of the protected frame under the pointer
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
watcher:RegisterEvent('WORLD_CURSOR_TOOLTIP_UPDATE')
watcher:SetScript('OnEvent', function(_, event, anchorType)
    local unit = UnitExists('mouseover') and UnitName('mouseover') or '-'
    if event == 'WORLD_CURSOR_TOOLTIP_UPDATE' then
        unit = 'world ' .. anchorType .. ' ' .. unit
    end
    table.insert(mouseoverEvents, unit)
end)
function hover(frame)
    A_Admin.SetMouseOverFrame(frame)
end
"#;

fn run_script(env: &WowLuaEnv, script: &str) {
    env.exec(SETUP).expect("party and player unit frames");
    env.exec(script).expect("mouseover unit");
}

fn tick(env: &WowLuaEnv) {
    env.fire_on_update(0.02).expect("tick");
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
        hover(PlayerFrame)
        hover(PlayerHealthBar) -- the same unit
        hover(PartyFrame.MemberFrame1)
        hover(nil) -- Retail sends no UPDATE_MOUSEOVER_UNIT here
        hover(nil)
        local seen = table.concat(mouseoverEvents, ',')
        local player = UnitName('player')
        assert(seen == player .. ',world 0 ' .. player .. ',Thrynn,world 0 Thrynn', seen)
        assert(not UnitExists('mouseover') and UnitName('mouseover') == 'Unknown')
    "#);
}
}

prefork_full_ui_case! {
fn only_a_protected_frame_has_a_mouseover_unit(env: &WowLuaEnv) {
    run_script(env, r#"
        local plain = CreateFrame('Button', 'MouseoverPlainProbe', UIParent)
        plain:SetSize(10, 10)
        plain:SetPoint('CENTER')
        plain:SetAttribute('unit', 'player')
        hover(plain)
        assert(not plain:IsProtected() and not UnitExists('mouseover'))

        -- No Button is needed.
        local secure = CreateFrame('Frame', 'MouseoverSecureProbe', UIParent, 'SecureFrameTemplate')
        secure:SetSize(50, 50)
        secure:SetPoint('CENTER')
        secure:SetAttribute('unit', 'party2')
        hover(secure)
        assert(secure:IsProtected() and UnitName('mouseover') == 'Branna')

        -- A secure child protects its parent only implicitly.
        local implicit = CreateFrame('Frame', 'MouseoverImplicitProbe', UIParent)
        implicit:SetSize(50, 50)
        implicit:SetPoint('CENTER')
        implicit:SetAttribute('unit', 'party1')
        CreateFrame('Frame', nil, implicit, 'SecureFrameTemplate')
        hover(implicit)
        assert(not select(2, implicit:IsProtected()) and not UnitExists('mouseover'))

        -- A child that takes the pointer does not give it to its parent.
        local child = CreateFrame('Button', 'MouseoverChildProbe', secure)
        child:SetAllPoints()
        hover(child)
        assert(not UnitExists('mouseover'))
    "#);
}
}

prefork_full_ui_case! {
fn the_vendor_function_names_the_unit_of_the_frame(env: &WowLuaEnv) {
    run_script(env, r#"
        probe = CreateFrame('Frame', 'MouseoverModifierProbe', UIParent, 'SecureFrameTemplate')
        probe:SetSize(50, 50)
        probe:SetPoint('CENTER')
        probe:SetAttribute('unit', 'party1')
        probe:SetAttribute('shift-unit', 'party2')
        hover(probe)
        assert(UnitName('mouseover') == 'Thrynn')
        A_Admin.SetShiftKeyDown(true)
    "#);
    tick(env);
    env.exec(
        r#"
        assert(UnitName('mouseover') == 'Branna', tostring(UnitName('mouseover')))
        assert(table.concat(mouseoverEvents, ',') == 'Thrynn,world 0 Thrynn,Branna')
        A_Admin.SetShiftKeyDown(false)
        probe:SetAttribute('unit', 'target')
        probe:SetAttribute('unitsuffix', 'target')
        TargetUnit('party1')
    "#,
    )
    .expect("modified unit attribute");
    let guid: String = env.eval("return UnitGUID('party2')").unwrap();
    env.state()
        .borrow_mut()
        .unit_target_guids
        .insert("target".to_owned(), guid);
    tick(env);
    env.exec("assert(UnitGUID('mouseover') == UnitGUID('party2'))")
        .expect("unitsuffix");
}
}

prefork_full_ui_case! {
fn a_change_under_a_resting_pointer_is_seen_at_the_next_tick(env: &WowLuaEnv) {
    run_script(env, r#"
        hover(PartyHealthBar)
        mouseoverEvents = {}
        PartyFrame.MemberFrame1:SetAttribute('unit', 'party2')
        -- Not in the attribute write.
        assert(UnitName('mouseover') == 'Thrynn' and #mouseoverEvents == 0)
    "#);
    tick(env);
    env.exec(
        r#"
        assert(UnitName('mouseover') == 'Branna')
        PartyFrame.MemberFrame1:Hide()
        assert(#GetMouseFoci() == 0)
    "#,
    )
    .expect("changed unit attribute");
    tick(env);
    env.exec(
        r#"
        assert(not UnitExists('mouseover') and UnitGUID('mouseover') == nil)
        PartyFrame.MemberFrame1:Show() -- no GUI: no hit test
    "#,
    )
    .expect("hidden frame");
    tick(env);
    env.exec(
        r#"
        assert(not UnitExists('mouseover'))
        local seen = table.concat(mouseoverEvents, ',')
        assert(seen == 'world 0 Thrynn,Branna,world 0 Branna', seen)
    "#,
    )
    .expect("shown frame");
}
}

prefork_full_ui_case! {
fn a_new_parent_under_a_resting_pointer_is_seen_at_the_next_tick(env: &WowLuaEnv) {
    run_script(env, r#"
        local function owner(token)
            local frame = CreateFrame('Frame', nil, UIParent, 'SecureFrameTemplate')
            frame:SetSize(50, 50)
            frame:SetPoint('CENTER')
            frame:SetAttribute('unit', token)
            return frame
        end
        local first = owner('party1')
        second = owner('party2')
        probe = CreateFrame('Frame', nil, first, 'SecureFrameParentPropagationTemplate')
        probe:SetAllPoints()
        hover(probe)
        assert(UnitName('mouseover') == 'Thrynn', tostring(UnitName('mouseover')))
        probe:SetParent(second)
    "#);
    tick(env);
    env.exec("assert(UnitName('mouseover') == 'Branna', tostring(UnitName('mouseover')))")
        .expect("unit of the new parent");
}
}

prefork_full_ui_case! {
fn the_vendor_unit_frames_are_explicitly_protected(env: &WowLuaEnv) {
    run_script(env, r#"
        local main = PlayerFrame.PlayerFrameContent.PlayerFrameContentMain
        local frames = {
            PlayerFrame, PlayerHealthBar, main.ManaBarArea.ManaBar, TargetFrame, PetFrame,
            PartyFrame.MemberFrame1, PartyHealthBar,
        }
        assert(#frames == 7)
        for index, frame in ipairs(frames) do
            assert(select(2, frame:IsProtected()), 'frame ' .. index)
        end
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
        assert(not UnitExists('mouseover') and #mouseoverEvents == 0)
        assert(SecureCmdOptionParse('[@mouseover,exists] yes; no') == 'no')
    "#);
    let guid: String = env.eval("return UnitGUID('party2')").unwrap();
    env.state()
        .borrow_mut()
        .unit_target_guids
        .insert("target".to_owned(), guid);
    tick(env);
    env.exec(r#"
        assert(UnitExists('targettarget') and UnitExists('mouseover'))
        assert(UnitGUID('mouseover') == UnitGUID('party2'))
        assert(SecureCmdOptionParse('[@mouseover,exists] yes; no') == 'yes')
        assert(#mouseoverEvents == 1)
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
