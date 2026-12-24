//! String targets of `SetPoint` and `SetAllPoints` ([spec](../docs/specs/string-anchor-targets.md)).

use wow_ui_sim::lua_api::WowLuaEnv;

/// `region` has an unnamed parent, whose parent is the named `StrPanel`.
const PANEL: &str = r#"
    panel = CreateFrame("Frame", "StrPanel", UIParent)
    holder = CreateFrame("Frame", nil, panel)
    region = CreateFrame("Frame", "StrRegion", holder)
    region:SetPoint("LEFT", UIParent, "RIGHT", 3, 4)

    function assertTarget(object, name, expected)
        object:ClearAllPoints()
        object:SetPoint("TOP", name, "BOTTOM", 1, 2)
        local point, target, relativePoint, x, y = object:GetPoint(1)
        assert(target == expected, "SetPoint " .. name)
        assert(point == "TOP" and relativePoint == "BOTTOM" and x == 1 and y == 2)

        object:SetAllPoints(name)
        assert(object:GetNumPoints() == 2)
        for index = 1, 2 do
            assert(select(2, object:GetPoint(index)) == expected, "SetAllPoints " .. name)
        end
    end
"#;

fn panel_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(PANEL).unwrap();
    env
}

#[test]
fn a_string_target_is_one_global_name() {
    panel_env()
        .exec(
            r#"
            local title = CreateFrame("Frame", "StrTitle", panel)
            local panelTitle = CreateFrame("Frame", "StrPanelTitle", panel)
            local dotted = CreateFrame("Frame", "StrPanel.Title", panel)
            panel.Title = CreateFrame("Frame", nil, panel)
            holder.Title = CreateFrame("Frame", nil, holder)

            assertTarget(region, "StrTitle", title)
            assertTarget(region, "$parent", panel)
            assertTarget(region, "$parentTitle", panelTitle)
            assertTarget(region, "$parent.Title", dotted)
            "#,
        )
        .unwrap();
}

#[test]
fn parent_prefix_accepts_ui_parent_and_ends_at_top() {
    panel_env()
        .exec(
            r#"
            local child = CreateFrame("Frame", nil, CreateFrame("Frame", nil, UIParent))
            assertTarget(child, "$parent", UIParent)

            local root = CreateFrame("Frame")
            root:SetParent(nil)
            local orphan = CreateFrame("Frame", nil, root)
            local topTitle = CreateFrame("Frame", "TopStrTitle", UIParent)
            assertTarget(orphan, "$parentStrTitle", topTitle)
            "#,
        )
        .unwrap();
}

#[test]
fn a_missing_name_is_an_error_that_changes_nothing() {
    panel_env()
        .exec(
            r#"
            panel.Title = CreateFrame("Frame", nil, panel)

            local function assertMissing(method, name, ...)
                local ok, message = pcall(region[method], region, ...)
                local expected = "StrRegion:" .. method
                    .. "(): Couldn't find region named '" .. name .. "'"
                assert(not ok, method .. " " .. name)
                assert(string.find(message, expected, 1, true), message)

                assert(region:GetNumPoints() == 1)
                local point, target, relativePoint, x, y = region:GetPoint(1)
                assert(point == "LEFT" and target == UIParent and relativePoint == "RIGHT")
                assert(x == 3 and y == 4)
            end

            for _, name in ipairs({ "StrTitle", "$parentTitle", "$parent.Title" }) do
                assertMissing("SetPoint", name, "TOP", name, "BOTTOM")
                assertMissing("SetAllPoints", name, name)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn a_region_that_appears_later_does_not_become_the_target() {
    panel_env()
        .exec(
            r#"
            region:ClearAllPoints()
            assert(not pcall(region.SetPoint, region, "TOP", "$parentTitle", "BOTTOM"))
            CreateFrame("Frame", "StrPanelTitle", panel)
            region:GetRect()
            assert(region:GetNumPoints() == 0)
            "#,
        )
        .unwrap();
}
