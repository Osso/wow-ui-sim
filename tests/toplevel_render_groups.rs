//! Model fixture for the documented native 12.1.0.69587 layering matrix (2026-09-08).
//! Case 1's HIGH child stays inside its LOW top-level group. Independent
//! HIGH, DIALOG, plain TOOLTIP and GameTooltip controls remain above MEDIUM.
//! Explicit visibility is a model fixture precondition, not a new native capture.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::widget::FrameStrata;

fn create_controls() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function frame(kind, name, parent, strata, index)
            local f = CreateFrame(kind, name, parent)
            f:SetFrameStrata(strata)
            f:SetSize(120, 80)
            f:SetPoint('BOTTOMLEFT', UIParent, 'BOTTOMLEFT',
                100 + ((index - 1) % 3) * 240, 500 - math.floor((index - 1) / 3) * 200)
            return f
        end
        local strata = { 'HIGH', 'HIGH', 'DIALOG', 'TOOLTIP', 'TOOLTIP' }
        NativeLayerCases = {}
        for i = 1, 5 do
            local parent = UIParent
            if i == 1 then
                parent = frame('Frame', 'NativeLayerLowParent', UIParent, 'LOW', i)
                parent:SetToplevel(true)
            end
            local red = frame(i == 5 and 'GameTooltip' or 'Frame', 'NativeLayerRed' .. i, parent, strata[i], i)
            local redTexture = red:CreateTexture('NativeLayerRedTexture' .. i, 'ARTWORK')
            redTexture:SetAllPoints()
            redTexture:SetColorTexture(1, 0, 0, 1)
            local blue = frame('Frame', 'NativeLayerBlue' .. i, UIParent, 'MEDIUM', i)
            blue:SetToplevel(true)
            local blueTexture = blue:CreateTexture('NativeLayerBlueTexture' .. i, 'ARTWORK')
            blueTexture:SetAllPoints()
            blueTexture:SetColorTexture(0, 0, 1, 1)
            if i == 5 then
                red:SetOwner(blue, 'ANCHOR_NONE')
                -- WM106 (Retail 12.1.5.70688): an owned tooltip with no rows and
                -- allow-empty off ends Show hidden. Opt this layering control into
                -- the native empty Show so the TOOLTIP-strata control is visible.
                -- The Classic tooltip has no such method; a line shows it there.
                if red.SetAllowShowWithNoLines then
                    red:SetAllowShowWithNoLines(true)
                else
                    red:AddLine(" ")
                end
                red:Show()
                assert(red:GetParent() == UIParent)
            end
            NativeLayerCases[i] = { red = red, blue = blue }
        end
        "#,
    )
    .unwrap();
    env
}

fn assert_control_order(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let buckets = state.get_strata_buckets().unwrap().clone();
    let order: Vec<u64> = buckets.iter().flatten().copied().collect();
    for case in 1..=5 {
        let red = state
            .widgets
            .get_id_by_name(&format!("NativeLayerRedTexture{case}"))
            .unwrap_or_else(|| panic!("native control case {case}: red texture not registered"));
        let blue = state
            .widgets
            .get_id_by_name(&format!("NativeLayerBlueTexture{case}"))
            .unwrap_or_else(|| panic!("native control case {case}: blue texture not registered"));
        assert!(
            state.widgets.is_ancestor_visible(red),
            "native control case {case}: red texture {red} must be visible before order lookup"
        );
        assert!(
            state.widgets.is_ancestor_visible(blue),
            "native control case {case}: blue texture {blue} must be visible before order lookup"
        );
        let red_index = order.iter().position(|&id| id == red).unwrap_or_else(|| {
            panic!("native control case {case}: visible red texture {red} absent from render order")
        });
        let blue_index = order.iter().position(|&id| id == blue).unwrap_or_else(|| {
            panic!(
                "native control case {case}: visible blue texture {blue} absent from render order"
            )
        });
        assert_eq!(
            red_index < blue_index,
            case == 1,
            "native control {case}: red={red_index}, blue={blue_index}"
        );
        let expected = if case == 1 {
            FrameStrata::Low
        } else {
            state
                .widgets
                .get(red)
                .unwrap()
                .parent_id
                .and_then(|id| state.widgets.get(id))
                .unwrap()
                .frame_strata
        };
        assert!(buckets[expected.as_index()].contains(&red));
        assert_eq!(order.iter().filter(|&&id| id == red).count(), 1);
    }
}

#[test]
fn native_controls_keep_unraised_and_raised_groups_in_owner_strata() {
    let env = create_controls();
    assert_control_order(&env);
    env.exec("for _, c in ipairs(NativeLayerCases) do c.blue:Hide(); c.blue:Show() end")
        .unwrap();
    assert_control_order(&env);
    env.exec("for _, c in ipairs(NativeLayerCases) do c.blue:Raise() end")
        .unwrap();
    assert_control_order(&env);
    env.exec(
        "assert(NativeLayerRed1:GetFrameStrata() == 'HIGH'); \
         assert(NativeLayerRed1:GetFrameLevel() == 2); \
         assert(NativeLayerBlue1:GetFrameStrata() == 'MEDIUM'); \
         assert(NativeLayerBlue1:GetFrameLevel() == 1)",
    )
    .unwrap();
}

#[test]
fn screen_roots_do_not_capture_independent_render_groups() {
    let env = create_controls();
    env.exec(
        "UIParent:SetToplevel(true); UIParent:Raise(); \
         WorldFrame:SetToplevel(true); WorldFrame:Raise()",
    )
    .unwrap();
    assert_control_order(&env);
    env.exec(
        "assert(NativeLayerRed2:GetRaisedFrameLevel() == 0); \
         assert(NativeLayerRed5:GetRaisedFrameLevel() == 0)",
    )
    .unwrap();
}

#[test]
fn enabling_toplevel_on_created_frames_does_not_allocate_raised_level() {
    let env = create_controls();
    env.exec(
        r#"
        for _, c in ipairs(NativeLayerCases) do
            assert(c.blue:IsToplevel() and c.blue:IsShown())
            assert(c.blue:GetRaisedFrameLevel() == 0)
            assert(c.red:GetRaisedFrameLevel() == 0)
        end
        assert(NativeLayerLowParent:GetRaisedFrameLevel() == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn native_show_and_raise_reach_same_strata_children_not_tooltip_owner() {
    let env = create_controls();
    env.exec(
        r#"
        local child = CreateFrame('Frame', 'NativeRaisedChild', NativeLayerBlue1)
        child:SetFrameLevel(100)
        child:SetFrameStrata('HIGH')
        local member = CreateFrame('Frame', nil, NativeLayerBlue1)
        local previous = 0
        for _, c in ipairs(NativeLayerCases) do
            c.blue:Hide()
            c.blue:Show()
            local level = c.blue:GetRaisedFrameLevel()
            assert(level > previous, 'shown top-level frames need ordered positive raised levels')
            previous = level
            assert(c.red:GetRaisedFrameLevel() == 0, 'unrelated and tooltip-owner controls stay unraised')
        end
        assert(member:GetRaisedFrameLevel() == NativeLayerBlue1:GetRaisedFrameLevel())
        assert(child:GetRaisedFrameLevel() == 0, 'a raise skips a child in another strata')
        for _, c in ipairs(NativeLayerCases) do
            c.blue:Raise()
            local level = c.blue:GetRaisedFrameLevel()
            assert(level > previous, 'explicit Raise must advance shown top-level order')
            previous = level
            assert(c.blue:GetFrameLevel() == 1 and c.blue:GetFrameStrata() == 'MEDIUM')
        end
        assert(member:GetRaisedFrameLevel() == NativeLayerBlue1:GetRaisedFrameLevel())
        assert(child:GetRaisedFrameLevel() == 0, 'a raise skips a child in another strata')
        assert(child:GetFrameLevel() == 100 and child:GetFrameStrata() == 'HIGH')
        NativeLayerRed2:Raise()
        NativeLayerRed2:Lower()
        assert(NativeLayerRed2:GetRaisedFrameLevel() == 0)
        assert(NativeLayerRed5:GetRaisedFrameLevel() == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn grouped_visibility_repairs_preserve_local_strata_and_complete_subtrees() {
    let env = create_controls();
    env.exec(
        r#"
        local low = CreateFrame('Frame', 'NativeLowGrandchild', NativeLayerRed1)
        low:SetFrameStrata('LOW')
        low:SetAllPoints()
        local marker = low:CreateTexture('NativeLowGrandchildTexture', 'ARTWORK')
        marker:SetAllPoints()
        marker:SetColorTexture(0, 1, 0, 1)
        "#,
    )
    .unwrap();
    for script in [
        "",
        "NativeLayerRed1:Hide()",
        "NativeLayerRed1:Show()",
        "NativeLayerRedTexture1:Hide()",
        "NativeLayerRedTexture1:Show()",
    ] {
        env.exec(script).unwrap();
        let mut state = env.state().borrow_mut();
        let buckets = state.get_strata_buckets().unwrap().clone();
        let red = state
            .widgets
            .get_id_by_name("NativeLayerRedTexture1")
            .unwrap();
        let low = state
            .widgets
            .get_id_by_name("NativeLowGrandchildTexture")
            .unwrap();
        for id in [red, low] {
            let visible = state.widgets.is_ancestor_visible(id);
            assert_eq!(
                buckets
                    .iter()
                    .flatten()
                    .filter(|&&entry| entry == id)
                    .count(),
                usize::from(visible)
            );
            assert_eq!(buckets[FrameStrata::Low.as_index()].contains(&id), visible);
        }
        let group = &buckets[FrameStrata::Low.as_index()];
        if let (Some(low), Some(high)) = (
            group.iter().position(|&id| id == low),
            group.iter().position(|&id| id == red),
        ) {
            assert!(
                low < high,
                "raw LOW must remain before raw HIGH within the group"
            );
        }
    }
}

/// The stock item link tooltip is toplevel, so its show raises it. Its background frame has its level
/// (`useParentLevel`) and stays below the rows, which the tooltip slot draws.
#[test]
fn a_raised_toplevel_tooltip_draws_its_background_below_its_rows() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local tip = CreateFrame("GameTooltip", "RaisedTip", UIParent)
        tip:SetToplevel(true)
        tip:SetFrameStrata("TOOLTIP")
        local slice = CreateFrame("Frame", nil, tip)
        tip.NineSlice = slice
        slice:SetFrameLevel(tip:GetFrameLevel())
        slice:SetAllPoints()
        slice:CreateTexture("RaisedTipCenter", "BACKGROUND"):SetAllPoints()
        slice:CreateTexture("RaisedTipBorder", "BORDER"):SetAllPoints()
        tip:SetOwner(UIParent, "ANCHOR_NONE")
        tip:SetPoint("CENTER")
        tip:AddLine("Row")
        tip:Show()
        assert(tip:IsVisible() and slice:GetFrameLevel() == tip:GetFrameLevel())
        assert(tip:GetRaisedFrameLevel() > 0, "the show raises the tooltip")
        "#,
    )
    .unwrap();

    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let bucket = state.get_strata_buckets().unwrap()[FrameStrata::Tooltip.as_index()].clone();
    let place = |name: &str| {
        let id = state.widgets.get_id_by_name(name).unwrap();
        bucket.iter().position(|&drawn| drawn == id).unwrap()
    };
    assert!(place("RaisedTipCenter") < place("RaisedTipBorder"));
    assert!(place("RaisedTipBorder") < place("RaisedTip"));
}

/// Only a tooltip draws text in its own slot. Another raised frame keeps its slot first, and its
/// FontString stays above the center of a NineSlice child with the same level.
#[test]
fn a_raised_toplevel_frame_draws_its_text_above_its_nine_slice_center() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local panel = CreateFrame("Frame", "RaisedPanel", UIParent)
        panel:SetToplevel(true)
        panel:SetSize(120, 80)
        panel:SetPoint("CENTER")
        local slice = CreateFrame("Frame", nil, panel)
        panel.NineSlice = slice
        slice:SetFrameLevel(panel:GetFrameLevel())
        slice:SetAllPoints()
        slice:CreateTexture("RaisedPanelCenter", "BACKGROUND"):SetAllPoints()
        local text = panel:CreateFontString("RaisedPanelText", "ARTWORK", "GameFontNormal")
        text:SetPoint("CENTER")
        text:SetText("Title")
        panel:Hide()
        panel:Show()
        assert(slice:GetFrameLevel() == panel:GetFrameLevel())
        assert(panel:GetRaisedFrameLevel() > 0, "the show raises the panel")
        "#,
    )
    .unwrap();

    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let bucket = state.get_strata_buckets().unwrap()[FrameStrata::Medium.as_index()].clone();
    let place = |name: &str| {
        let id = state.widgets.get_id_by_name(name).unwrap();
        bucket.iter().position(|&drawn| drawn == id).unwrap()
    };
    assert!(place("RaisedPanel") < place("RaisedPanelCenter"));
    assert!(place("RaisedPanelCenter") < place("RaisedPanelText"));
}

/// A FontString takes the layer of `SetDrawLayer`, not the sublevel. A Texture takes both.
#[test]
fn set_draw_layer_keeps_the_sublevel_of_a_font_string() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function check(region, sublevel)
            region:SetDrawLayer("OVERLAY", 5)
            local layer, actual = region:GetDrawLayer()
            assert(layer == "OVERLAY" and actual == sublevel,
                ("expected OVERLAY/%s, got %s/%s"):format(sublevel, layer, actual))
        end
        local panel = CreateFrame("Frame", nil, UIParent)
        check(panel:CreateFontString(nil, "ARTWORK", "GameFontNormal"), 0)
        check(panel:CreateTexture(nil, "ARTWORK"), 5)
        "#,
    )
    .unwrap();
}
