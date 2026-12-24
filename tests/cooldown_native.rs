//! Native show, hide and expiry rules of a Cooldown, verified for Mists and
//! Retail and inferred for PTR, Forever, Era and Anniversary. Wrath keeps its
//! exception: its Lua shows and hides the widget.
#![cfg(not(feature = "client-wrath"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_closure;
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

const SETUP: &str = r#"
    A_Admin.SetManualClock(100)
    log = {}
    function watch(cooldown)
        cooldown:SetScript("OnShow", function() table.insert(log, "show") end)
        cooldown:SetScript("OnHide", function() table.insert(log, "hide") end)
        cooldown:SetScript("OnCooldownDone", function() table.insert(log, "done") end)
        return cooldown
    end
    function events()
        local result = table.concat(log, " ")
        log = {}
        return result
    end
    function hidden_cooldown()
        local cooldown = CreateFrame("Cooldown", nil, UIParent)
        cooldown:Hide()
        return watch(cooldown)
    end
    function times(cooldown)
        local start, duration = cooldown:GetCooldownTimes()
        return start .. " " .. duration
    end
"#;

fn run(code: &str) {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(SETUP).unwrap();
    env.exec(code).unwrap();
}

#[test]
fn set_cooldown_shows_in_the_call_also_when_the_time_is_over() {
    run(r#"
        local cooldown = hidden_cooldown()
        cooldown:SetCooldown(50, 10)
        assert(cooldown:IsShown() and events() == "show")
        A_Admin.AdvanceTime(0.1)
        local seen = events()
        assert(not cooldown:IsShown() and seen == "done hide", seen)
    "#);
}

#[test]
fn a_start_of_zero_and_a_duration_setter_of_zero_do_nothing() {
    run(r#"
        local cooldown = hidden_cooldown()
        cooldown:SetCooldown(0, 10)
        cooldown:SetCooldownDuration(0)
        assert(not cooldown:IsShown() and events() == "")
        assert(times(cooldown) == "0 0", times(cooldown))
        cooldown:SetCooldown(100, 10)
        cooldown:SetCooldown(0, 5)
        cooldown:SetCooldownDuration(0)
        assert(times(cooldown) == "100000 10000", times(cooldown))
    "#);
}

#[cfg(feature = "client-retail")]
#[test]
fn a_secret_zero_that_sets_nothing_keeps_the_secret_mark() {
    run(r#"
        local zero = CreateFrame("Cooldown", nil, UIParent)
        local ignored = CreateFrame("Cooldown", nil, UIParent)
        zero:SetCooldownDuration(secretwrap(0))
        ignored:SetCooldown(secretwrap(0), 5)
        local function read()
            assert(not pcall(zero.GetCooldownTimes, zero), "duration 0")
            assert(not pcall(ignored.GetCooldownTimes, ignored), "start 0")
        end
        debug.setobjecttaint(read, "SecretZeroProbe")
        read()
    "#);
}

#[test]
fn zero_duration_hides_at_the_next_update_and_clear_hides_in_the_call() {
    run(r#"
        local cooldown = hidden_cooldown()
        cooldown:SetCooldown(100, 10)
        events()
        cooldown:SetCooldown(100, 0)
        assert(times(cooldown) == "0 0", times(cooldown))
        assert(cooldown:IsShown() and events() == "")
        A_Admin.AdvanceTime(0.1)
        local seen = events()
        assert(not cooldown:IsShown() and seen == "hide", seen)
        cooldown:SetCooldown(GetTime(), 10)
        events()
        cooldown:Clear()
        assert(not cooldown:IsShown() and events() == "hide")
        A_Admin.AdvanceTime(20)
        assert(events() == "")
    "#);
}

#[test]
fn a_done_handler_that_restarts_keeps_the_widget_shown() {
    run(r#"
        local cooldown = hidden_cooldown()
        local done = 0
        cooldown:SetScript("OnCooldownDone", function(self)
            done = done + 1
            if done == 1 then self:SetCooldown(GetTime(), 5) end
        end)
        cooldown:SetCooldown(GetTime(), 2)
        events()
        A_Admin.AdvanceTime(3)
        assert(done == 1 and cooldown:IsShown() and events() == "")
        A_Admin.AdvanceTime(6)
        assert(done == 2 and not cooldown:IsShown() and events() == "hide")
    "#);
}

#[test]
fn a_done_handler_that_sets_a_finished_cooldown_clears_the_widget() {
    run(r#"
        local cooldown = hidden_cooldown()
        local done = 0
        cooldown:SetScript("OnCooldownDone", function(self)
            done = done + 1
            self:SetCooldown(GetTime() - 20, 10)
        end)
        cooldown:SetCooldown(GetTime(), 2)
        events()
        A_Admin.AdvanceTime(3)
        local seen = events()
        assert(done == 1 and not cooldown:IsShown() and seen == "hide", seen)
        assert(times(cooldown) == "0 0", times(cooldown))
        A_Admin.AdvanceTime(3)
        assert(done == 1, done)
    "#);
}

/// Both cooldowns are due in one tick; the first handler restarts the other.
#[test]
fn a_done_handler_that_restarts_another_due_cooldown_keeps_the_new_one() {
    run(r#"
        local first, second = hidden_cooldown(), hidden_cooldown()
        local done = 0
        for cooldown, other in pairs({ [first] = second, [second] = first }) do
            cooldown:SetScript("OnCooldownDone", function()
                done = done + 1
                if done == 1 then other:SetCooldown(GetTime(), 5) end
            end)
            cooldown:SetCooldown(GetTime(), 2)
        end
        A_Admin.AdvanceTime(3)
        assert(done == 1 and first:IsShown() ~= second:IsShown(), done)
        local restarted = first:IsShown() and first or second
        assert(times(restarted) == "103000 5000", times(restarted))
        A_Admin.AdvanceTime(6)
        assert(done == 2 and not restarted:IsShown(), done)
    "#);
}

#[test]
fn a_cooldown_under_a_hidden_parent_does_not_expire() {
    run(r#"
        local parent = CreateFrame("Frame", nil, UIParent)
        local cooldown = watch(CreateFrame("Cooldown", nil, parent))
        cooldown:SetCooldown(GetTime(), 2)
        parent:Hide()
        events()
        A_Admin.AdvanceTime(3)
        assert(events() == "")
        parent:Show()
        events()
        A_Admin.AdvanceTime(0.1)
        local seen = events()
        assert(seen == "done hide", seen)
    "#);
}

/// Consumers: `CooldownFrame_Set` and `CooldownFrameTemplate` of
/// `Blizzard_FrameXMLUtil`, which the action buttons use.
#[test]
fn vendor_cooldown_frame_shows_and_hides_after_its_bling() {
    with_blizzard_addon_closure(&["Blizzard_FrameXMLUtil"], &[], |env, _| {
        env.exec(
            r#"
            A_Admin.SetManualClock(100)
            local button = CreateFrame("Button", nil, UIParent)
            local cooldown = CreateFrame("Cooldown", nil, button, "CooldownFrameTemplate")
            local done = 0
            cooldown:SetScript("OnCooldownDone", function() done = done + 1 end)
            assert(not cooldown:IsShown())
            CooldownFrame_Set(cooldown, GetTime(), 1.5, 1)
            assert(cooldown:IsShown())
            A_Admin.AdvanceTime(1.6)
            assert(done == 1 and cooldown:IsShown(), "shown while the bling runs")
            A_Admin.AdvanceTime(1.1)
            assert(done == 1 and not cooldown:IsShown(), "hidden after the bling")
            CooldownFrame_Set(cooldown, GetTime(), 30, 1)
            CooldownFrame_Set(cooldown, 0, 0, 0)
            assert(done == 1 and not cooldown:IsShown())
            "#,
        )
        .unwrap();
    });
}

/// The form of `ActionButtonTemplate.xml:111` next to a cooldown without the
/// attributes, both children of a template.
const ATTRIBUTE_XML: &str = r#"<Ui>
    <Button name="CooldownAttributeButtonTemplate" virtual="true">
        <Frames>
            <Cooldown parentKey="cooldown" inherits="CooldownFrameTemplate" drawBling="false"/>
            <Cooldown parentKey="plain" inherits="CooldownFrameTemplate"/>
            <Cooldown parentKey="charge" inherits="CooldownFrameTemplate" drawSwipe="false"
                drawEdge="true" reverse="true" hideCountdownNumbers="true"/>
        </Frames>
    </Button>
    <Button name="CooldownAttributeButton" inherits="CooldownAttributeButtonTemplate"
        parent="UIParent"/>
</Ui>"#;

fn load_attribute_fixture(env: &WowLuaEnv) -> tempfile::TempDir {
    let addon = tempfile::tempdir().unwrap();
    let toc = addon.path().join("CooldownAttributes.toc");
    std::fs::write(&toc, "## Title: CooldownAttributes\nbuttons.xml\n").unwrap();
    std::fs::write(addon.path().join("buttons.xml"), ATTRIBUTE_XML).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    addon
}

#[test]
fn xml_cooldown_attributes_apply_and_no_draw_bling_hides_at_expiry() {
    with_blizzard_addon_closure(&["Blizzard_FrameXMLUtil"], &[], |env, _| {
        let _addon = load_attribute_fixture(env);
        env.exec(
            r#"
            A_Admin.SetManualClock(100)
            local created = CreateFrame("Button", nil, UIParent, "CooldownAttributeButtonTemplate")
            for _, button in ipairs({CooldownAttributeButton, created}) do
                local silent, plain, charge = button.cooldown, button.plain, button.charge
                assert(silent:GetDrawBling() == false and plain:GetDrawBling() == true)
                assert(plain:GetDrawSwipe() and not plain:GetDrawEdge())
                assert(not plain:GetReverse() and not plain:GetHideCountdownNumbers())
                assert(not charge:GetDrawSwipe() and charge:GetDrawEdge())
                assert(charge:GetReverse() and charge:GetHideCountdownNumbers())
            end
            local silent, plain = created.cooldown, created.plain
            silent:SetCooldown(GetTime(), 1.5)
            plain:SetCooldown(GetTime(), 1.5)
            A_Admin.AdvanceTime(1.6)
            assert(not silent:IsShown(), "no bling and no delay")
            assert(plain:IsShown(), "shown while the bling runs")
            A_Admin.AdvanceTime(1.1)
            assert(not plain:IsShown())
            "#,
        )
        .unwrap();
    });
}
