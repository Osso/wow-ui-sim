//! Tests for frame level behavior: SetFrameLevel, SetFixedFrameLevel, SetParent interaction.

use sim_gui::iced_app::frame_collect::collect_hittable_frames;
use wow_ui_sim::lua_api::WowLuaEnv;

const FRAME_LEVEL_DELTA_SCENARIO: &str = r#"
local parent = CreateFrame("Frame", "FrameLevelDeltaParent", UIParent)
parent:SetFrameLevel(100)
local fixed = CreateFrame("Frame", "FrameLevelDeltaFixed", parent)
fixed:SetFrameLevel(150)
fixed:SetFixedFrameLevel(true)
local fixedChild = CreateFrame("Frame", "FrameLevelDeltaFixedChild", fixed)
local child = CreateFrame("Frame", "FrameLevelDeltaChild", parent)
local grandchild = CreateFrame("Frame", "FrameLevelDeltaGrandchild", child)
local other = CreateFrame("Frame", "FrameLevelDeltaOtherStrata", parent)
other:SetFrameStrata("HIGH")
local otherChild = CreateFrame("Frame", "FrameLevelDeltaOtherChild", other)
parent:SetFrameLevel(125)
assert(fixed:GetFrameLevel() == 150 and fixedChild:GetFrameLevel() == 151)
assert(child:GetFrameLevel() == 126 and grandchild:GetFrameLevel() == 127)
assert(other:GetFrameLevel() == 101 and otherChild:GetFrameLevel() == 102)
"#;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().unwrap()
}

#[test]
fn set_frame_level_shifts_same_strata_descendants_by_delta() {
    env().exec(FRAME_LEVEL_DELTA_SCENARIO).unwrap();
}

const FIXED_LEVEL_SCENARIO: &str = r#"
local parent = CreateFrame("Frame", nil, UIParent)
parent:SetFrameLevel(10)
local other = CreateFrame("Frame", nil, UIParent)
other:SetFrameLevel(70)
other:SetFrameStrata("HIGH")
local fixed = CreateFrame("Frame", nil, parent)
local child = CreateFrame("Frame", nil, fixed)
fixed:SetFrameLevel(30)
local function expect(level, childLevel, reason)
    local got = fixed:GetFrameLevel() .. "," .. child:GetFrameLevel()
    assert(got == level .. "," .. childLevel, reason .. ": " .. got)
end
fixed:SetFixedFrameLevel(true)
expect(30, 31, "the flag keeps the level")
parent:SetFrameLevel(20)
expect(30, 31, "a level change of the parent")
fixed:SetFrameLevel(50)
RaiseFrameLevel(fixed)
LowerFrameLevel(fixed)
LowerFrameLevel(fixed)
expect(30, 31, "a requested level")
fixed:SetParent(other)
expect(30, 31, "another parent")
assert(fixed:GetFrameStrata() == "HIGH" and child:GetFrameStrata() == "HIGH", "the strata is inherited")
fixed:SetParent(nil)
expect(30, 31, "no parent")
fixed:SetParent(parent)
fixed:SetFixedFrameLevel(false)
expect(30, 31, "a cleared flag keeps the level")
parent:SetFrameLevel(25)
expect(35, 36, "the next change starts from the current level")

fixed:SetFixedFrameLevel(true)
fixed:SetUsingParentLevel(true)
fixed:SetFixedFrameLevel(false)
expect(35, 36, "the flag of the parent level waits for the next update")
parent:SetFrameLevel(40)
expect(40, 41, "the level of the parent")
"#;

#[test]
fn a_fixed_frame_level_ends_the_level_update() {
    env().exec(FIXED_LEVEL_SCENARIO).unwrap();
}

const NEW_PARENT_SCENARIO: &str = r##"
local function levels(...)
    local out = {}
    for i = 1, select("#", ...) do out[i] = (select(i, ...)):GetFrameLevel() end
    return table.concat(out, ",")
end
local host = CreateFrame("Frame", nil, UIParent)
host:SetFrameLevel(20)
host:SetFrameStrata("HIGH")
local frame = CreateFrame("Frame", nil, UIParent)
frame:SetFrameLevel(9)
local child = CreateFrame("Frame", nil, frame)
child:SetFrameLevel(19)
local grandchild = CreateFrame("Frame", nil, child)
local other = CreateFrame("Frame", nil, frame)
other:SetFrameStrata("LOW")
other:SetFixedFrameStrata(true)
other:SetFrameLevel(19)
frame:SetParent(host)
assert(levels(frame, child, grandchild, other) == "21,31,32,19", levels(frame, child, grandchild, other))
assert(child:GetFrameStrata() == "HIGH" and other:GetFrameStrata() == "LOW")
frame:SetParent(nil)
assert(levels(frame, child, grandchild, other) == "0,10,11,19", levels(frame, child, grandchild, other))
assert(frame:GetFrameStrata() == "MEDIUM" and child:GetFrameStrata() == "MEDIUM", "no parent")
"##;

/// Stock `UIWidgetBaseControlZoneTemplateMixin:OnLoad` sets such a level before the widget
/// manager gives the widget its container.
#[test]
fn a_new_parent_keeps_the_distance_of_the_descendants() {
    env().exec(NEW_PARENT_SCENARIO).unwrap();
}

const USING_PARENT_LEVEL_SCENARIO: &str = r##"
local function levels(...)
    local out = {}
    for i = 1, select("#", ...) do out[i] = (select(i, ...)):GetFrameLevel() end
    return table.concat(out, ",")
end
local first = CreateFrame("Frame", nil, UIParent)
first:SetFrameLevel(100)
local second = CreateFrame("Frame", nil, UIParent)
second:SetFrameLevel(300)
local child = CreateFrame("Frame", nil, first)
local grandchild = CreateFrame("Frame", nil, child)
child:SetUsingParentLevel(true)
assert(levels(child, grandchild) == "100,101", levels(child, grandchild))
child:SetFrameLevel(500)
RaiseFrameLevel(child)
assert(levels(child, grandchild) == "100,101", "a requested level has no effect")
first:SetFrameLevel(120)
assert(levels(child, grandchild) == "120,121", "the child follows the parent")
child:SetParent(second)
assert(levels(child, grandchild) == "300,301", "the level of the new parent")
child:SetUsingParentLevel(false)
assert(levels(child, grandchild) == "301,302", "parent level + 1")
child:SetFrameLevel(500)
assert(levels(child, grandchild) == "500,501", "a requested level works again")

local fixed = CreateFrame("Frame", nil, first)
fixed:SetFrameLevel(150)
fixed:SetFixedFrameLevel(true)
fixed:SetUsingParentLevel(true)
assert(fixed:IsUsingParentLevel() and fixed:HasFixedFrameLevel())
assert(fixed:GetFrameLevel() == 150, "a fixed level stays")

local alone = CreateFrame("Frame")
alone:SetFrameLevel(7)
alone:SetUsingParentLevel(true)
assert(alone:GetFrameLevel() == 7, "no parent, no level change")
"##;

#[test]
fn set_using_parent_level_gives_the_level_of_the_parent() {
    env().exec(USING_PARENT_LEVEL_SCENARIO).unwrap();
}

#[test]
fn test_raise_lower_do_not_change_lua_visible_raised_frame_level() {
    let env = env();
    let (
        before_low_level,
        before_high_level,
        before_low_raised,
        before_high_raised,
        after_raise_low_level,
        after_raise_high_level,
        after_raise_low_raised,
        after_raise_high_raised,
        after_lower_low_level,
        after_lower_high_level,
        after_lower_low_raised,
        after_lower_high_raised,
    ): (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) = env
        .eval(
            r#"
        local parent = CreateFrame("Frame", "RaiseLowerLuaVisibleParent", UIParent)
        parent:SetSize(100, 100)
        parent:Show()

        local low = CreateFrame("Frame", "RaiseLowerLuaVisibleLow", parent)
        low:SetFrameLevel(1)
        low:Show()

        local high = CreateFrame("Frame", "RaiseLowerLuaVisibleHigh", parent)
        high:SetFrameLevel(10)
        high:Show()

        local beforeLowLevel = low:GetFrameLevel()
        local beforeHighLevel = high:GetFrameLevel()
        local beforeLowRaised = low:GetRaisedFrameLevel()
        local beforeHighRaised = high:GetRaisedFrameLevel()

        low:Raise()

        local afterRaiseLowLevel = low:GetFrameLevel()
        local afterRaiseHighLevel = high:GetFrameLevel()
        local afterRaiseLowRaised = low:GetRaisedFrameLevel()
        local afterRaiseHighRaised = high:GetRaisedFrameLevel()

        high:Lower()

        return beforeLowLevel,
            beforeHighLevel,
            beforeLowRaised,
            beforeHighRaised,
            afterRaiseLowLevel,
            afterRaiseHighLevel,
            afterRaiseLowRaised,
            afterRaiseHighRaised,
            low:GetFrameLevel(),
            high:GetFrameLevel(),
            low:GetRaisedFrameLevel(),
            high:GetRaisedFrameLevel()
    "#,
        )
        .unwrap();

    assert_eq!((before_low_level, before_high_level), (1, 10));
    assert_eq!((before_low_raised, before_high_raised), (0, 0));
    assert_eq!((after_raise_low_level, after_raise_high_level), (1, 10));
    assert_eq!((after_raise_low_raised, after_raise_high_raised), (0, 0));
    assert_eq!((after_lower_low_level, after_lower_high_level), (1, 10));
    assert_eq!((after_lower_low_raised, after_lower_high_raised), (0, 0));
}

#[test]
fn test_raise_lower_do_not_cross_raw_frame_levels_for_hit_order() {
    let env = env();
    env.exec(
        r#"
        local low = CreateFrame("Frame", "RaiseLowerHitLow", UIParent)
        low:SetAllPoints(UIParent)
        low:SetFrameStrata("DIALOG")
        low:SetFrameLevel(1)
        low:EnableMouse(true)
        low:Show()

        local high = CreateFrame("Frame", "RaiseLowerHitHigh", UIParent)
        high:SetAllPoints(UIParent)
        high:SetFrameStrata("DIALOG")
        high:SetFrameLevel(10)
        high:EnableMouse(true)
        high:Show()
    "#,
    )
    .unwrap();

    assert_eq!(top_hittable_probe_frame(&env), "RaiseLowerHitHigh");

    env.exec("RaiseLowerHitLow:Raise()").unwrap();
    assert_eq!(top_hittable_probe_frame(&env), "RaiseLowerHitHigh");

    env.exec("RaiseLowerHitHigh:Lower()").unwrap();
    assert_eq!(top_hittable_probe_frame(&env), "RaiseLowerHitHigh");
}

fn top_hittable_probe_frame(env: &WowLuaEnv) -> String {
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let strata_buckets = state
        .get_strata_buckets()
        .expect("strata buckets should be available")
        .clone();
    let collected = collect_hittable_frames(&state.widgets, &strata_buckets);

    collected
        .hittable
        .iter()
        .rev()
        .find_map(|(id, _, _)| {
            let frame = state.widgets.get(*id)?;
            let name = frame.name.as_deref()?;
            name.starts_with("RaiseLowerHit").then(|| name.to_string())
        })
        .expect("probe frame should be hittable")
}

// ============================================================================
// SetFixedFrameLevel + SetParent interaction
// ============================================================================

#[test]
fn test_fixed_frame_level_preserved_on_reparent() {
    let env = env();
    // Fixed level should be preserved when reparenting
    let (f_level, g_level): (i32, i32) = env
        .eval(
            r#"
        local h = CreateFrame("Frame")
        local f = CreateFrame("Frame")
        local g = CreateFrame("Frame", nil, f)
        f:SetParent(nil)
        f:SetFrameLevel(42)
        f:SetFixedFrameLevel(true)
        f:SetParent(h)
        return f:GetFrameLevel(), g:GetFrameLevel()
    "#,
        )
        .unwrap();
    assert_eq!(
        f_level, 42,
        "Fixed frame level should be preserved on reparent"
    );
    assert_eq!(g_level, 43, "Child should inherit from fixed parent level");
}

#[test]
fn test_frame_level_same_parent_no_recalc() {
    let env = env();
    // After disabling fixed level, re-assigning same parent should NOT recalculate
    let (f_level, g_level): (i32, i32) = env
        .eval(
            r#"
        local h = CreateFrame("Frame")
        local f = CreateFrame("Frame")
        local g = CreateFrame("Frame", nil, f)
        f:SetParent(nil)
        f:SetFrameLevel(42)
        f:SetFixedFrameLevel(true)
        f:SetParent(h)
        f:SetFixedFrameLevel(false)
        f:SetParent(h)
        return f:GetFrameLevel(), g:GetFrameLevel()
    "#,
        )
        .unwrap();
    assert_eq!(
        f_level, 42,
        "Same-parent reparent should not recalculate level"
    );
    assert_eq!(
        g_level, 43,
        "Child should keep inherited level on same-parent reparent"
    );
}

#[test]
fn test_same_parent_set_parent_preserves_child_custom_frame_level() {
    let env = env();
    let child_level: i32 = env
        .eval(
            r#"
        local host = CreateFrame("Frame")
        local parent = CreateFrame("Frame")
        local child = CreateFrame("Frame", nil, parent)

        parent:SetParent(host)
        parent:SetFrameLevel(100)
        child:SetFrameLevel(7)

        parent:SetParent(host)
        return child:GetFrameLevel()
    "#,
        )
        .unwrap();
    assert_eq!(
        child_level, 7,
        "same-parent SetParent should not clobber explicitly assigned child frame levels",
    );
}

#[test]
fn test_frame_level_recalc_after_nil_reparent() {
    let env = env();
    // After going through nil parent, reparenting should recalculate
    let (f_level, g_level): (i32, i32) = env
        .eval(
            r#"
        local h = CreateFrame("Frame")
        local f = CreateFrame("Frame")
        local g = CreateFrame("Frame", nil, f)
        f:SetParent(nil)
        f:SetFrameLevel(42)
        f:SetFixedFrameLevel(true)
        f:SetParent(h)
        f:SetFixedFrameLevel(false)
        f:SetParent(nil)
        f:SetParent(h)
        return f:GetFrameLevel(), g:GetFrameLevel()
    "#,
        )
        .unwrap();
    assert_eq!(
        f_level, 1,
        "Level should recalculate after nil->parent transition"
    );
    assert_eq!(
        g_level, 2,
        "Child should recalculate after parent's nil->parent transition"
    );
}
