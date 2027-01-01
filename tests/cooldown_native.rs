//! Native show, hide and expiry rules of a Cooldown, verified for Mists and
//! Retail and inferred for PTR, Forever, Era and Anniversary. Wrath keeps its
//! exception: its Lua shows and hides the widget.
#![cfg(not(feature = "client-wrath"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_closure;
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::widget::{Color, CooldownLayer, CooldownSource};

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
        cooldown:SetCooldown(0.0005, 5)
        cooldown:SetCooldownDuration(0)
        assert(not cooldown:IsShown() and events() == "")
        assert(times(cooldown) == "0 0", times(cooldown))
        cooldown:SetCooldown(100, 10)
        cooldown:SetCooldown(0, 5)
        cooldown:SetCooldown(0.0005, 5)
        cooldown:SetCooldownDuration(0)
        assert(times(cooldown) == "100000 10000", times(cooldown))
        cooldown:SetCooldown(0.001, 200)
        assert(times(cooldown) == "1 200000", times(cooldown))
    "#);
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_secret_zero_that_sets_nothing_keeps_the_secret_mark() {
    run(r#"
        local zero = CreateFrame("Cooldown", nil, UIParent)
        local ignored = CreateFrame("Cooldown", nil, UIParent)
        zero:SetCooldownDuration(secretwrap(0))
        ignored:SetCooldown(secretwrap(0), 5)
        local function read()
            assert(issecretvalue((zero:GetCooldownTimes())), "duration 0")
            assert(issecretvalue((ignored:GetCooldownTimes())), "start 0")
        end
        debug.setobjecttaint(read, "SecretZeroProbe")
        read()
    "#);
}

#[test]
fn unix_cooldowns_run_and_end_by_server_time_in_whole_seconds() {
    run(r#"
        local now = math.floor(GetServerTime())
        local running, old, future = hidden_cooldown(), hidden_cooldown(), hidden_cooldown()
        running:SetCooldownUNIX(now - 100.5, 600.9)
        assert(times(running) == (now - 101) .. " 600", times(running))
        assert(running:GetCooldownDuration() == 600)
        future:SetCooldownUNIX(now + 3600, 10)
        events()
        old:SetCooldownUNIX(1700000000, 900)
        A_Admin.AdvanceTime(0.1)
        local seen = events()
        assert(seen == "show done hide", seen)
        assert(running:IsShown() and future:IsShown() and not old:IsShown())
        running:SetCooldownUNIX(0.5, 600)
        assert(times(running) == (now - 101) .. " 600", "start 0 does nothing")
        running:SetCooldownUNIX(now, 0.9)
        assert(times(running) == "0 0", times(running))
        A_Admin.AdvanceTime(0.1)
        assert(not running:IsShown() and events() == "hide")
    "#);
}

#[test]
fn unix_cooldowns_round_by_mod_rate_and_reject_values_out_of_range() {
    run(r#"
        local now = math.floor(GetServerTime())
        local cooldown = hidden_cooldown()
        cooldown:SetCooldownUNIX(now + 3600, 11, 2)
        assert(times(cooldown) == (now + 3600) .. " 12", times(cooldown))
        assert(cooldown:GetCooldownDuration() == 12)
        for _, bad in ipairs({-1, 4294967296, math.huge, 0 / 0}) do
            local ok, err = pcall(cooldown.SetCooldownUNIX, cooldown, bad, 10)
            assert(not ok and err:find("outside of expected range 0 to 4294967295"), tostring(err))
            assert(not pcall(cooldown.SetCooldownUNIX, cooldown, now, bad))
        end
        assert(times(cooldown) == (now + 3600) .. " 12", times(cooldown))
        cooldown:SetCooldownUNIX(4294967295, 10)
        assert(times(cooldown) == "4294967295 10", times(cooldown))
    "#);
}

/// The values are not stored: VERIFIED for Retail, PTR, Forever and Mists,
/// answer 221. The error is INFERRED. Start and duration of `SetCooldown` take a
/// finite number of any size (answer 350).
#[test]
fn numbers_that_are_not_finite_raise_and_keep_the_running_cooldown() {
    run(r#"
        local setters = {
            SetCooldown = { 100, 10, 1 },
            SetCooldownDuration = { 10, 1 },
            SetCooldownFromExpirationTime = { 110, 10, 1 },
        }
        for name, good in pairs(setters) do
            for position = 1, #good do
                local values = { 0 / 0, math.huge, -math.huge }
                if name ~= "SetCooldown" or position == 3 then
                    values[4], values[5] = 1e300, -1e300
                end
                for _, bad in ipairs(values) do
                    local case = name .. " argument " .. position .. ": " .. tostring(bad)
                    local cooldown = hidden_cooldown()
                    cooldown:SetCooldown(98, 7)
                    local before, shown = times(cooldown), cooldown:IsShown()
                    assert(before == "98000 7000", before)
                    local arguments = { unpack(good) }
                    arguments[position] = bad
                    assert(not pcall(cooldown[name], cooldown, unpack(arguments)), case)
                    assert(times(cooldown) == before, case .. " " .. times(cooldown))
                    assert(cooldown:IsShown() == shown, case)
                    cooldown[name](cooldown, unpack(good))
                    assert(times(cooldown) == "100000 10000", case .. " " .. times(cooldown))
                end
            end
        end
    "#);
}

/// VERIFIED for Retail, INFERRED for the other clients: answer 350.
#[test]
fn set_cooldown_keeps_the_low_32_bits_of_the_milliseconds() {
    run(r#"
        local cooldown = hidden_cooldown()
        cooldown:SetCooldown(4295067, 10)
        assert(times(cooldown) == "99704 10000", times(cooldown))
        cooldown:SetCooldown(100, 4294977)
        assert(times(cooldown) == "100000 9704", times(cooldown))
    "#);
}

#[test]
fn other_setters_and_clear_leave_unix_mode() {
    run(r#"
        local now = math.floor(GetServerTime())
        local cooldown = hidden_cooldown()
        local function after(set, expected)
            cooldown:SetCooldownUNIX(now, 600)
            assert(times(cooldown) == now .. " 600", times(cooldown))
            set()
            assert(times(cooldown) == expected, times(cooldown))
        end
        after(function() cooldown:SetCooldown(100, 10) end, "100000 10000")
        after(function() cooldown:SetCooldownFromExpirationTime(110, 10) end, "100000 10000")
        after(function() cooldown:SetCooldownDuration(5) end, "100000 5000")
        after(function() cooldown:Clear() end, "0 0")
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

/// VERIFIED for Mists, Retail, PTR and Forever (clean-room answer 221), INFERRED
/// for Era and Anniversary: the rate does not move the end, but a bling lasts
/// 1 second times the rate.
#[test]
fn a_mod_rate_keeps_the_end_of_the_cooldown_and_stretches_the_bling() {
    with_blizzard_addon_closure(&["Blizzard_FrameXMLUtil"], &[], |env, _| {
        env.exec(
            r#"
            A_Admin.SetManualClock(100)
            local cooldown = CreateFrame("Cooldown", nil, UIParent, "CooldownFrameTemplate")
            local done = 0
            cooldown:SetScript("OnCooldownDone", function() done = done + 1 end)
            cooldown:SetCooldown(GetTime(), 10, 2)
            A_Admin.AdvanceTime(9.75)
            assert(done == 0 and cooldown:IsShown(), "still runs just before 10 seconds")
            A_Admin.AdvanceTime(0.5)
            assert(done == 1 and cooldown:IsShown(), "done after 10 seconds, the bling runs")
            local start, duration = cooldown:GetCooldownTimes()
            assert(math.abs(start - 110250) < 1 and duration == 2000, start .. " " .. duration)
            assert(cooldown:GetCooldownDuration() == 2000)
            A_Admin.AdvanceTime(1.75)
            assert(cooldown:IsShown(), "the bling lasts 2 seconds")
            A_Admin.AdvanceTime(0.5)
            assert(done == 1 and not cooldown:IsShown(), "hidden after the bling")
            start, duration = cooldown:GetCooldownTimes()
            assert(start == 0 and duration == 0)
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
                drawEdge="true" reverse="true" hideCountdownNumbers="true"
                minimumCountdownDuration="0" rotation="180"/>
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
                assert(plain:GetDrawSwipe() and plain:GetDrawEdge())
                assert(not plain:GetReverse() and not plain:GetHideCountdownNumbers())
                assert(not charge:GetDrawSwipe() and charge:GetDrawEdge())
                assert(charge:GetReverse() and charge:GetHideCountdownNumbers())
                assert(plain:GetMinimumCountdownDuration() == 2000)
                assert(charge:GetMinimumCountdownDuration() == 0)
                assert(plain:GetRotation() == 0)
                assert(math.abs(charge:GetRotation() - math.pi) < 0.001)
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

/// The forms of the stock files: a color alone, a file alone, both, and the same in an instance
/// of a template (`Blizzard_CooldownViewer`, `Blizzard_GarrisonBuildingUI`).
const TEXTURE_XML: &str = r#"<Ui>
    <Cooldown name="CooldownTextureTemplate" virtual="true" drawEdge="true">
        <SwipeTexture file="Interface\Swipe\Template"><Color r="1" g="0" b="0" a="0.5"/></SwipeTexture>
        <EdgeTexture file="Interface\Edge\Template"/>
    </Cooldown>
    <Cooldown name="CooldownTextureInherited" inherits="CooldownTextureTemplate" parent="UIParent"/>
    <Cooldown name="CooldownTextureColor" inherits="CooldownTextureTemplate" parent="UIParent">
        <SwipeTexture><Color r="0" g="1" b="0" a="0.25"/></SwipeTexture>
        <EdgeTexture><Color r="0" g="0" b="1" a="1"/></EdgeTexture>
    </Cooldown>
    <Cooldown name="CooldownTextureFile" inherits="CooldownTextureTemplate" parent="UIParent">
        <SwipeTexture file="Interface\Swipe\Own"/>
    </Cooldown>
    <Cooldown name="CooldownTexturePlain" parent="UIParent">
        <EdgeTexture file="Interface\Edge\Plain"/>
    </Cooldown>
    <Cooldown name="CooldownTextureEmpty" inherits="CooldownTextureTemplate" parent="UIParent">
        <BlingTexture/>
    </Cooldown>
</Ui>"#;

fn load_texture_fixture(env: &WowLuaEnv) -> tempfile::TempDir {
    let addon = tempfile::tempdir().unwrap();
    let toc = addon.path().join("CooldownTextures.toc");
    std::fs::write(&toc, "## Title: CooldownTextures\ncooldowns.xml\n").unwrap();
    std::fs::write(addon.path().join("cooldowns.xml"), TEXTURE_XML).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    addon
}

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const MODERN: bool = cfg!(modern_retail_api);

fn layer(source: Option<CooldownSource>, [r, g, b, a]: [f32; 4]) -> CooldownLayer {
    let color = Color::new(r, g, b, a);
    CooldownLayer { source, color }
}

fn file(path: &str) -> Option<CooldownSource> {
    Some(CooldownSource::File(format!("Interface\\{path}")))
}

/// Swipe, edge and bling of a Cooldown.
fn layers(env: &WowLuaEnv, name: &str) -> [CooldownLayer; 3] {
    let sim = env.state().borrow();
    let id = sim.widgets.get_id_by_name(name).unwrap();
    let cooldown = sim.widgets.get(id).unwrap();
    [
        cooldown.cooldown_swipe.clone(),
        cooldown.cooldown_edge.clone(),
        cooldown.cooldown_bling.clone(),
    ]
}

/// The layer of a new Cooldown: no source, white on the modern clients, else transparent.
fn new_layer() -> CooldownLayer {
    layer(None, if MODERN { WHITE } else { [0.0; 4] })
}

/// Clean-room answer 519.
#[test]
fn xml_layer_elements_apply_from_the_template_to_the_instance() {
    let env = WowLuaEnv::new().unwrap();
    let _addon = load_texture_fixture(&env);
    env.exec(
        "CreateFrame('Cooldown', 'CooldownTextureCreated', UIParent, 'CooldownTextureTemplate')",
    )
    .unwrap();
    let swipe = layer(file("Swipe\\Template"), [1.0, 0.0, 0.0, 0.5]);
    let edge = layer(file("Edge\\Template"), WHITE);
    for name in ["CooldownTextureInherited", "CooldownTextureCreated"] {
        let expected = [swipe.clone(), edge.clone(), new_layer()];
        assert_eq!(layers(&env, name), expected, "{name}");
    }
    let solid = |color| layer(Some(CooldownSource::Color), color);
    let colors = [
        solid([0.0, 1.0, 0.0, 0.25]),
        solid([0.0, 0.0, 1.0, 1.0]),
        new_layer(),
    ];
    assert_eq!(layers(&env, "CooldownTextureColor"), colors);
    let kept = if MODERN { [1.0, 0.0, 0.0, 0.5] } else { WHITE };
    let own = layer(file("Swipe\\Own"), kept);
    assert_eq!(
        layers(&env, "CooldownTextureFile"),
        [own, edge.clone(), new_layer()]
    );
    let green = solid([0.0, 1.0, 0.0, 1.0]);
    let empty = if MODERN { new_layer() } else { green };
    assert_eq!(layers(&env, "CooldownTextureEmpty"), [swipe, edge, empty]);
}

#[test]
fn a_new_cooldown_has_no_layer_source_and_a_lua_file_keeps_the_color() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        "local cooldown = CreateFrame('Cooldown', 'CooldownLayerNew', UIParent)
        assert(cooldown:GetDrawSwipe() and cooldown:GetDrawEdge())",
    )
    .unwrap();
    let new = [new_layer(), new_layer(), new_layer()];
    assert_eq!(layers(&env, "CooldownLayerNew"), new);
    env.exec(
        r"CooldownLayerNew:SetSwipeColor(0, 1, 0, 0.5)
        CooldownLayerNew:SetSwipeTexture('Interface\\Swipe\\Lua')
        CooldownLayerNew:SetEdgeTexture('Interface\\Edge\\Lua', 1, 0, 0, 0.5)",
    )
    .unwrap();
    let swipe = layer(file("Swipe\\Lua"), [0.0, 1.0, 0.0, 0.5]);
    let edge = layer(file("Edge\\Lua"), [1.0, 0.0, 0.0, 0.5]);
    assert_eq!(layers(&env, "CooldownLayerNew"), [swipe, edge, new_layer()]);
}

#[test]
fn only_a_running_cooldown_with_an_edge_has_an_edge_region() {
    let env = WowLuaEnv::new().unwrap();
    let _addon = load_texture_fixture(&env);
    let has_region = |name: &str| {
        let sim = env.state().borrow();
        let id = sim.widgets.get_id_by_name(name).unwrap();
        sim.widgets
            .get(id)
            .unwrap()
            .cooldown_edge_region_id
            .is_some()
    };
    assert!(!has_region("CooldownTexturePlain"));
    env.exec(
        "A_Admin.SetManualClock(100)
        CooldownTexturePlain:SetCooldown(GetTime(), 10)
        CooldownTextureFile:SetDrawEdge(false)
        CooldownTextureFile:SetCooldown(GetTime(), 10)",
    )
    .unwrap();
    assert!(has_region("CooldownTexturePlain"));
    assert!(!has_region("CooldownTextureFile"));
}
