//! `$parent` in object names, and string targets of anchors and line endpoints ([spec](../docs/specs/string-anchor-targets.md)).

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

#[test]
fn an_object_name_uses_the_nearest_named_ancestor() {
    panel_env()
        .exec(
            r#"
            local function assertNames(parent, prefix)
                local objects = {
                    Frame = CreateFrame("Frame", "$parentStrFrame", parent),
                    Texture = parent:CreateTexture("$PARENTStrTexture"),
                    FontString = parent:CreateFontString("$pArEnTStrFontString"),
                    Line = parent:CreateLine("$parentStrLine"),
                }
                for kind, object in pairs(objects) do
                    local name = prefix .. "Str" .. kind
                    assert(object:GetName() == name, tostring(object:GetName()))
                    assert(_G[name] == object, name)
                end
            end

            assertNames(holder, "StrPanel")
            assertNames(CreateFrame("Frame", nil, UIParent), "UIParent")
            assertNames(CreateFrame("Frame"), "Top")
            assert(CreateFrame("Frame", "$parentStrDirect", UIParent):GetName() == "UIParentStrDirect")
            assert(UIParent:CreateTexture("$parentStrArt"):GetName() == "UIParentStrArt")
            "#,
        )
        .unwrap();
}

/// `CreateFrame(type, name)` gives the frame `UIParent`, but the caller named no parent.
#[test]
fn a_default_parent_gives_no_name() {
    panel_env()
        .exec(
            r#"
            local root = CreateFrame("Frame", "$parentStrRoot")
            assert(root:GetName() == "TopStrRoot", root:GetName())
            assert(CreateFrame("Frame", "$parentStrNil", nil):GetName() == "TopStrNil")

            local unnamed = CreateFrame("Frame", nil)
            assert(CreateFrame("Frame", "$parentStrChild", unnamed):GetName() == "TopStrChild")

            local topTitle = CreateFrame("Frame", "TopStrTitle", UIParent)
            assertTarget(unnamed, "$parentStrTitle", topTitle)

            unnamed:SetParent(UIParent)
            assert(CreateFrame("Frame", "$parentStrChild", unnamed):GetName() == "UIParentStrChild")
            "#,
        )
        .unwrap();
}

#[test]
fn an_unnamed_receiver_is_shown_by_its_object_type() {
    panel_env()
        .exec(
            r#"
            local receivers = {
                CreateFrame("Frame", nil, panel),
                CreateFrame("Button", nil, panel),
                panel:CreateTexture(),
                panel:CreateFontString(),
            }
            for _, region in ipairs(receivers) do
                local ok, message = pcall(region.SetPoint, region, "TOP", "$PARENTMissing", "TOP")
                local expected = region:GetObjectType()
                    .. ":SetPoint(): Couldn't find region named '$PARENTMissing'"
                assert(not ok and string.find(message, expected, 1, true), message)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn a_line_endpoint_takes_a_global_name() {
    panel_env()
        .exec(
            r#"
            local title = CreateFrame("Frame", "StrPanelTitle", panel)
            local line = holder:CreateLine()
            for _, method in ipairs({ "StartPoint", "EndPoint" }) do
                local set, get = line["Set" .. method], line["Get" .. method]
                local function assertEndpoint(expected)
                    local point, target, x, y = get(line)
                    assert(point == "LEFT" and target == expected and x == 1 and y == 2, method)
                end

                set(line, "LEFT", "$Parent", 1, 2)
                assertEndpoint(panel)
                set(line, "LEFT", "$parentTitle", 1, 2)
                assertEndpoint(title)

                local ok, message = pcall(set, line, "RIGHT", "$parentMissing", 3, 4)
                local expected = "Line:Set" .. method
                    .. "()(): Couldn't find region named '$parentMissing'"
                assert(not ok and string.find(message, expected, 1, true), message)
                assertEndpoint(title)
            end
            "#,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn set_point_without_arguments_raises_the_usage_text() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local usage = ':SetPoint(): Usage: ("point" [, region or nil] [, "relativePoint"] [, offsetX, offsetY]'
        for label, region in pairs({
            Frame = CreateFrame("Frame"),
            UsageButton = CreateFrame("Button", "UsageButton"),
        }) do
            local ok, message = pcall(region.SetPoint, region)
            local expected = label .. usage
            assert(not ok and message:sub(-#expected) == expected, tostring(message))
            assert(region:GetNumPoints() == 0)
        end
        "#,
    )
    .unwrap();
}

#[test]
fn set_point_names_a_wrong_point_and_a_wrong_relative_point() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", nil, UIParent)
        local function fails(expected, ...)
            local ok, message = pcall(frame.SetPoint, frame, ...)
            assert(not ok and message:sub(-#expected) == expected, tostring(message))
            assert(frame:GetNumPoints() == 0)
        end
        fails("Frame:SetPoint(): Invalid region point nonsense", "nonsense")
        fails("Frame:SetPoint(): Unknown region point nonsense", "TOPLEFT", UIParent, "nonsense")
        "#,
    )
    .unwrap();
}
