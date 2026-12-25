//! What a playing group does when animations join and leave its orders
//! (clean-room 267), and the order of an animation in Lua and XML (268).
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

/// `log` holds one line per script call. Each animation is 1 s long unless it
/// says otherwise. `state` gives the state, elapsed and progress.
const FIXTURE: &str = r##"
    owner = CreateFrame("Frame", nil, UIParent)
    owner:SetSize(10, 10)
    owner:SetPoint("CENTER")
    log = {}
    local function write(...) log[#log + 1] = string.format(...) end
    local function new_group(name)
        local result = owner:CreateAnimationGroup()
        result:SetScript("OnStop", function(_, requested)
            write("%s stops %s", name, tostring(requested))
        end)
        result:SetScript("OnFinished", function() write("%s done", name) end)
        return result
    end
    group, old = new_group("group"), new_group("old")
    function add(name, order, duration, parent, kind)
        local animation = (parent or group):CreateAnimation(kind or "Animation")
        animation:SetOrder(order)
        animation:SetDuration(duration or 1)
        animation:SetScript("OnPlay", function() write("%s plays", name) end)
        animation:SetScript("OnFinished", function() write("%s ends", name) end)
        animation:SetScript("OnStop", function(_, requested)
            write("%s stops %s", name, tostring(requested))
        end)
        return animation
    end
    function take()
        local lines = table.concat(log, "; ")
        log = {}
        return lines
    end
    function state(animation)
        for _, name in ipairs({"IsPlaying", "IsPaused", "IsStopped", "IsDone"}) do
            if animation[name](animation) then
                return string.format("%s %.2f %.2f", name, animation:GetElapsed(),
                    animation:GetProgress())
            end
        end
    end
"##;

/// Runs `setup` and drops what it logs.
fn fixture(setup: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FIXTURE).unwrap();
    env.exec(setup).unwrap();
    env.exec("take()").unwrap();
    env
}

fn run(env: &WowLuaEnv, code: &str) -> String {
    env.exec(code).unwrap();
    env.eval("return take()").unwrap()
}

fn tick(env: &WowLuaEnv, elapsed: f64) -> String {
    env.fire_on_update(elapsed).unwrap();
    env.eval("return take()").unwrap()
}

fn state(env: &WowLuaEnv, animation: &str) -> String {
    env.eval(&format!("return state({animation})")).unwrap()
}

/// A group that has played `orders` for 0.5 s.
fn half_played(orders: &str) -> WowLuaEnv {
    let env = fixture(&format!("{orders} group:Play()"));
    assert_eq!(tick(&env, 0.5), "");
    env
}

#[test]
fn an_animation_that_moves_to_the_next_free_order_plays_on() {
    let env = half_played(r#"a = add("a", 1); c = add("c", 3)"#);
    assert_eq!(run(&env, "a:SetOrder(2)"), "");
    assert_eq!(state(&env, "a"), "IsPlaying 0.50 0.50");
    assert_eq!(tick(&env, 0.75), "a ends; c plays");
}

#[test]
fn an_order_is_skipped_when_the_order_before_it_disappears() {
    let env = half_played(r#"a = add("a", 1); b = add("b", 2); c = add("c", 3)"#);
    assert_eq!(run(&env, "a:SetOrder(3)"), "");
    assert_eq!(tick(&env, 0.25), "c plays", "a goes on without OnPlay");
    assert_eq!(state(&env, "a"), "IsPlaying 0.75 0.75");
    assert_eq!(state(&env, "b"), "IsStopped 0.00 0.00");
    assert_eq!(tick(&env, 1.0), "c ends; a ends; group done");
}

#[test]
fn the_other_animations_of_the_joined_order_do_not_start() {
    let env = half_played(r#"a = add("a", 1); b = add("b", 2)"#);
    assert_eq!(run(&env, "a:SetOrder(2)"), "");
    assert_eq!(tick(&env, 0.75), "a ends; group done");
    assert_eq!(state(&env, "b"), "IsStopped 0.00 0.00");
}

#[test]
fn the_last_order_never_plays_when_the_only_running_animation_leaves() {
    let env = half_played(r#"a = add("a", 1); b = add("b", 2)"#);
    assert_eq!(run(&env, "a:SetParent(old)"), "");
    assert_eq!(state(&env, "a"), "IsPlaying 0.50 0.50");
    assert_eq!(tick(&env, 0.25), "group done");
    assert_eq!(
        state(&env, "a"),
        "IsPlaying 0.50 0.50",
        "it does not move in a group that does not play"
    );
    assert_eq!(run(&env, "old:Play()"), "a plays");
    assert_eq!(state(&env, "a"), "IsPlaying 0.00 0.00");
}

#[test]
fn a_group_stops_when_its_highest_order_loses_its_last_animation() {
    let env = half_played(r#"a = add("a", 1)"#);
    assert_eq!(run(&env, "a:SetOrder(2)"), "group stops false");
    assert_eq!(state(&env, "a"), "IsPlaying 0.50 0.50");
    env.exec("assert(a:GetOrder() == 2 and not group:IsPlaying())")
        .unwrap();

    let env = fixture(r#"a = add("a", 1, 0.25); b = add("b", 2); group:Play()"#);
    assert_eq!(tick(&env, 0.5), "a ends; b plays");
    assert_eq!(
        run(&env, "group:Pause(); b:SetParent(old)"),
        "a stops false; group stops false",
        "also in a paused group"
    );
    assert_eq!(state(&env, "b"), "IsPaused 0.25 0.25");
}

#[test]
fn reverse_play_goes_on_below_an_order_that_disappears() {
    let env = fixture(r#"a = add("a", 1); b = add("b", 2); c = add("c", 3); group:Play(true)"#);
    assert_eq!(tick(&env, 1.5), "c ends; b plays");
    assert_eq!(run(&env, "b:SetOrder(4)"), "");
    assert_eq!(tick(&env, 0.25), "a plays");
    assert_eq!(state(&env, "a"), "IsPlaying 0.75 0.75");
    assert_eq!(
        run(&env, "group:Restart(true)"),
        "a stops true; c stops true; b stops true; group stops true; b plays"
    );
    assert_eq!(run(&env, "b:SetOrder(1)"), "group stops false");
}

#[test]
fn a_new_lower_order_takes_the_place_of_the_running_one_in_reverse() {
    let env = fixture(r#"b = add("b", 2); group:Play(true)"#);
    assert_eq!(run(&env, r#"x = add("x", 1)"#), "");
    assert_eq!(
        tick(&env, 0.25),
        "group done",
        "x is stopped and counts as done"
    );
    assert_eq!(state(&env, "b"), "IsPlaying 1.00 1.00");
}

#[test]
fn a_stopped_animation_that_joins_the_running_order_waits_for_the_next_loop() {
    let env =
        half_played(r#"a = add("a", 1); m = add("m", 1, 2, old); group:SetLooping("REPEAT")"#);
    assert_eq!(run(&env, "m:SetParent(group)"), "");
    assert_eq!(state(&env, "m"), "IsStopped 0.00 0.00");
    assert_eq!(tick(&env, 0.75), "a ends; a plays; m plays");
    assert_eq!(state(&env, "m"), "IsPlaying 0.25 0.12");
}

#[test]
fn a_playing_animation_that_joins_the_running_order_holds_it() {
    let env = half_played(r#"a = add("a", 1); m = add("m", 1, 2, old); old:Play()"#);
    assert_eq!(run(&env, "m:SetParent(group)"), "old stops false");
    assert_eq!(state(&env, "m"), "IsPlaying 0.50 0.25");
    assert_eq!(tick(&env, 0.5), "a ends");
    assert_eq!(tick(&env, 1.0), "m ends; group done");
}

#[test]
fn a_paused_animation_that_joins_the_running_order_blocks_it() {
    let env = half_played(r#"a = add("a", 1); m = add("m", 1, 2, old); old:Play()"#);
    assert_eq!(
        run(&env, "old:Pause(); m:SetParent(group)"),
        "old stops false"
    );
    assert_eq!(state(&env, "m"), "IsPaused 0.50 0.25");
    assert_eq!(tick(&env, 5.0), "a ends");
    assert_eq!(tick(&env, 5.0), "");
    assert_eq!(run(&env, "m:Stop()"), "m stops true");
    assert_eq!(tick(&env, 0.25), "group done");
}

#[test]
fn a_finished_animation_that_joins_plays_only_in_a_later_order() {
    let joins = |order: u32| {
        let env =
            half_played(r#"a = add("a", 1); m = add("m", 1, 0.5, old); old:Play(false, 0.5)"#);
        assert_eq!(state(&env, "m"), "IsDone 0.50 1.00");
        assert_eq!(run(&env, &format!("m:SetParent(group, {order})")), "");
        assert_eq!(state(&env, "m"), "IsDone 0.50 1.00");
        tick(&env, 0.75)
    };
    assert_eq!(joins(1), "a ends; group done");
    assert_eq!(joins(2), "a ends; m plays; m ends; group done");
}

/// It draws the end values, and its getters do not change. A texture holds alpha
/// as a byte (clean-room 157); 0.2 is a whole number of 255ths.
#[test]
fn an_animation_that_joins_a_passed_order_shows_its_end() {
    let env = fixture(
        r#"
        add("a", 1, 0.25); add("b", 2, 2)
        fade = add("fade", 1, 1, old, "Alpha")
        owner.Icon = owner:CreateTexture()
        fade:SetChildKey("Icon"); fade:SetFromAlpha(1); fade:SetToAlpha(0.2)
        group:Play()
        "#,
    );
    assert_eq!(tick(&env, 0.5), "a ends; b plays");
    env.exec("fade:SetParent(group)").unwrap();
    assert_eq!(tick(&env, 0.25), "");
    env.exec("assert(math.abs(owner.Icon:GetAlpha() - 0.2) < 0.0001)")
        .unwrap();
    assert_eq!(state(&env, "fade"), "IsStopped 0.00 0.00");
}

#[test]
fn a_new_duration_does_not_move_the_time_of_an_animation() {
    let env = fixture(r#"a = add("a", 1); b = add("b", 2); group:Play(true); a:SetDuration(3)"#);
    assert_eq!(state(&env, "a"), "IsStopped 1.00 1.00");
    assert_eq!(tick(&env, 1.25), "b ends; a plays");
    assert_eq!(state(&env, "a"), "IsPlaying 0.75 0.25");
    env.exec("a:SetDuration(0.5)").unwrap();
    assert_eq!(state(&env, "a"), "IsPlaying 0.75 0.25");
}

#[test]
fn remove_animations_stops_a_playing_group() {
    let env = fixture(r#"a = add("a", 1); b = add("b", 2); group:Play(true)"#);
    tick(&env, 0.25);
    assert_eq!(
        run(&env, "group:RemoveAnimations()"),
        "b stops false; group stops false"
    );
    assert_eq!(state(&env, "b"), "IsStopped 0.00 0.00");
    assert_eq!(
        state(&env, "a"),
        "IsStopped 1.00 1.00",
        "it was not reached"
    );
    env.exec(
        r##"
        assert(select("#", group:GetAnimations()) == 0)
        assert(a:GetParent() == nil and a:GetRegionParent() == nil and a:GetTarget() == nil)
        assert(b:GetOrder() == 2 and b:GetDuration() == 1)
        "##,
    )
    .unwrap();
    assert_eq!(tick(&env, 0.25), "");
}

#[test]
fn remove_animations_of_a_group_that_does_not_play_calls_nothing() {
    let env = fixture(r#"a = add("a", 1); group:Play(false, 1)"#);
    assert_eq!(run(&env, "group:RemoveAnimations()"), "");
    assert_eq!(state(&env, "a"), "IsDone 1.00 1.00");
    assert_eq!(run(&env, "a:SetParent(group); group:Play()"), "a plays");
    env.exec("assert(a:GetParent() == group and a:GetRegionParent() == owner)")
        .unwrap();
}

#[test]
fn the_order_starts_at_0_and_stays_within_0_and_99() {
    let env = fixture(r#"a = group:CreateAnimation("Alpha")"#);
    for (code, order) in [
        ("", 0),
        ("a:SetOrder(150)", 99),
        ("a:SetOrder(-3)", 0),
        ("a:SetParent(old, 150)", 99),
        ("a:SetParent(old, -3)", 0),
    ] {
        env.exec(code).unwrap();
        let actual: f64 = env.eval("return a:GetOrder()").unwrap();
        assert_eq!(actual, f64::from(order), "{code}");
    }
}

const ORDER_XML: &str = r#"<Ui>
    <Animation name="OrderTemplate" virtual="true" duration="1" order="3"/>
    <Frame name="OrderOwner" parent="UIParent"><Animations>
        <AnimationGroup parentKey="Group">
            <Animation parentKey="None" duration="1"/>
            <Animation parentKey="Empty" duration="1" order=""/>
            <Animation parentKey="Inherited" inherits="OrderTemplate"/>
            <Animation parentKey="InheritedEmpty" inherits="OrderTemplate" order=""/>
            <Animation parentKey="Own" inherits="OrderTemplate" order="0"/>
            <Animation parentKey="High" duration="1" order="100"/>
            <Animation parentKey="Low" duration="1" order="-1"/>
        </AnimationGroup>
    </Animations></Frame>
</Ui>"#;

/// VERIFIED (clean-room 268).
#[test]
fn an_xml_animation_without_an_order_keeps_that_of_its_template() {
    let env = fixture("");
    let addon = tempfile::tempdir().unwrap();
    let toc = addon.path().join("OrderFixture.toc");
    std::fs::write(&toc, "## Title: OrderFixture\nOrderFixture.xml\n").unwrap();
    std::fs::write(addon.path().join("OrderFixture.xml"), ORDER_XML).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    for (key, order) in [
        ("None", 0),
        ("Empty", 0),
        ("Inherited", 3),
        ("InheritedEmpty", 3),
        ("Own", 0),
        ("High", 99),
        ("Low", 0),
    ] {
        let code = format!("return OrderOwner.Group.{key}:GetOrder()");
        let actual: f64 = env.eval(&code).unwrap();
        assert_eq!(actual, f64::from(order), "{key}");
    }
}
