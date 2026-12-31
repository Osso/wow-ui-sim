//! docs/specs/collapses-layout.md

use wow_ui_sim::lua_api::WowLuaEnv;

/// `A` is 100x20 at (100, 100) from the bottom left. `B` is 50x20, 10 right of `A`. `C` is
/// 30x20, 5 right of `B`. All use the point LEFT.
const ROW: &str = r#"
    function Region(name, width, target, x, parent)
        local region = CreateFrame("Frame", nil, parent or UIParent)
        region:SetSize(width, 20)
        region:SetPoint("LEFT", target, "RIGHT", x, 0)
        _G[name] = region
        return region
    end
    function Left(region)
        return region:GetLeft() and math.floor(region:GetLeft() + 0.5)
    end
    A = CreateFrame("Frame", nil, UIParent)
    A:SetSize(100, 20)
    A:SetPoint("BOTTOMLEFT", UIParent, "BOTTOMLEFT", 100, 100)
    Region("B", 50, A, 10)
    Region("C", 30, B, 5)
"#;

fn run(script: &str) {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.exec(ROW).expect("make the row");
    env.exec(script).expect("run the case");
}

#[test]
fn a_hidden_collapsing_region_lends_its_anchor() {
    run(r#"
        assert(Left(C) == 265)
        B:Hide()
        assert(Left(C) == 265, "without the flag a hidden region keeps its place")
        B:SetCollapsesLayout(true)
        assert(Left(C) == 210, "the offset of B replaces the one of C: " .. Left(C))
        assert(Left(B) == 210 and B:GetWidth() == 50)
        B:Show()
        assert(Left(C) == 265)
        B:Hide()
        assert(Left(C) == 210)
        B:SetCollapsesLayout(false)
        assert(Left(C) == 265)
    "#);
}

#[test]
fn the_offset_uses_the_scale_of_the_moved_region() {
    run(r#"
        C:SetScale(2)
        B:SetCollapsesLayout(true)
        B:Hide()
        assert(Left(C) == 110, "220 on the screen: " .. Left(C))
    "#);
}

#[test]
fn a_chain_of_collapsed_regions_ends_at_the_first_visible_one() {
    run(r#"
        Region("D", 20, C, 7)
        B:SetCollapsesLayout(true)
        C:SetCollapsesLayout(true)
        C:Hide()
        assert(Left(D) == 265, Left(D))
        B:Hide()
        assert(Left(D) == 210, Left(D))
        C:Show()
        assert(Left(D) == 247, Left(D))
    "#);
}

#[test]
fn a_region_without_the_same_point_lends_nothing() {
    run(r#"
        B:ClearAllPoints()
        B:SetPoint("BOTTOMLEFT", A, "BOTTOMRIGHT", 10, 0)
        B:SetCollapsesLayout(true)
        B:Hide()
        assert(Left(C) == 265, Left(C))
    "#);
}

#[test]
fn each_point_resolves_alone() {
    run(r#"
        C:SetPoint("RIGHT", A, "RIGHT", 300, 0)
        B:SetCollapsesLayout(true)
        B:Hide()
        assert(Left(C) == 210 and math.floor(C:GetWidth() + 0.5) == 290, C:GetWidth())
    "#);
}

#[test]
fn a_hidden_ancestor_collapses_the_region() {
    run(r#"
        local parent = CreateFrame("Frame", nil, UIParent)
        B:SetParent(parent)
        B:SetCollapsesLayout(true)
        assert(Left(C) == 265)
        parent:Hide()
        assert(B:IsShown() and B:IsCollapsed())
        assert(Left(C) == 210, Left(C))
        B:SetParent(UIParent)
        assert(Left(C) == 265, Left(C))
        B:SetParent(parent)
        assert(Left(C) == 210, Left(C))
    "#);
}

#[test]
fn the_point_getters_return_the_lent_anchor_on_request() {
    run(r#"
        local function check(target, x, point, relativeTo, relativePoint, offset)
            assert(point == "LEFT" and relativePoint == "RIGHT")
            assert(relativeTo == target and offset == x, offset)
        end
        B:SetCollapsesLayout(true)
        check(B, 5, C:GetPoint(1, true))
        B:Hide()
        check(B, 5, C:GetPoint(1))
        check(B, 5, C:GetPoint(1, false))
        check(A, 10, C:GetPoint(1, true))
        check(B, 5, C:GetPointByName("LEFT"))
        check(A, 10, C:GetPointByName("LEFT", true))
    "#);
}

#[test]
fn a_size_change_from_a_collapse_runs_on_size_changed() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.exec(ROW).expect("make the row");
    env.exec(
        r#"
        C:SetPoint("RIGHT", A, "RIGHT", 300, 0)
        B:SetCollapsesLayout(true)
        assert(Left(C) == 265)
        Widths = {}
        C:SetScript("OnSizeChanged", function(_, width)
            table.insert(Widths, math.floor(width + 0.5))
        end)
        B:Hide()
        "#,
    )
    .expect("collapse B");
    env.fire_on_update(0.016).expect("one frame");
    env.exec(r#"assert(#Widths == 1 and Widths[1] == 290, table.concat(Widths, ","))"#)
        .expect("one size change");
}
