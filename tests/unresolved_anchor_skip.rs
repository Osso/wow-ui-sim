//! A point whose relative has no valid rect is skipped while another point resolves.
//!
//! The case is an XML FontString: it keeps its load-time point to the old parent after
//! `SetParent` and gets a second point to the new parent.

use wow_ui_sim::lua_api::WowLuaEnv;

const SETUP: &str = r#"
    local old = CreateFrame("Frame", nil, UIParent) -- no points, so no valid rect
    NewParent = CreateFrame("Frame", nil, UIParent)
    NewParent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -50)
    NewParent:SetSize(200, 100)

    Text = old:CreateFontString(nil, "ARTWORK", "GameFontNormal")
    Text:SetPoint("LEFT", old, "LEFT")
    Text:SetSize(80, 20)
    assert(Text:GetTop() == nil and Text:GetLeft() == nil, "no relative resolves")

    Text:SetParent(NewParent)
    Text:SetPoint("TOPLEFT", NewParent, "TOPLEFT", 5, -5)
    assert(Text:GetNumPoints() == 2)

    function Near(value, expected)
        return value ~= nil and math.abs(value - expected) < 0.01
    end
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec(SETUP).expect("build the re-parented FontString");
    env
}

#[test]
fn edges_come_from_the_point_with_a_valid_relative() {
    env()
        .exec(
            r#"
        assert(Near(Text:GetTop(), UIParent:GetTop() - 55), tostring(Text:GetTop()))
        assert(Near(Text:GetLeft(), 105), tostring(Text:GetLeft()))
        assert(Near(Text:GetHeight(), 20) and Text:IsRectValid())
    "#,
        )
        .unwrap();
}

#[test]
fn a_region_anchored_to_the_font_string_resolves() {
    env()
        .exec(
            r#"
        local below = NewParent:CreateTexture()
        below:SetPoint("TOPLEFT", Text, "BOTTOMLEFT")
        below:SetSize(10, 10)
        assert(Near(below:GetTop(), UIParent:GetTop() - 75), tostring(below:GetTop()))
        assert(Near(below:GetLeft(), 105), tostring(below:GetLeft()))
    "#,
        )
        .unwrap();
}

/// A target gets its first point at the place where its fallback rect already was.
/// `Follower` must use its point to that target from then on.
#[test]
fn a_target_that_becomes_valid_in_place_moves_its_dependents() {
    env()
        .exec(
            r#"
        local target = CreateFrame("Frame", nil, UIParent)
        target:SetSize(300, 100)
        local follower = CreateFrame("Frame", nil, UIParent)
        follower:SetHeight(20)
        follower:SetPoint("LEFT", NewParent, "LEFT")
        follower:SetPoint("RIGHT", target, "RIGHT")
        follower:SetWidth(50)
        assert(Near(follower:GetWidth(), 50), "only the valid point counts")
        local left = follower:GetLeft()

        target:SetPoint("TOPLEFT", UIParent, "TOPLEFT")
        -- This query settles the target alone, so only its mark reaches the follower.
        assert(Near(target:GetLeft(), 0) and target:IsRectValid())
        assert(Near(follower:GetLeft(), left), tostring(follower:GetLeft()))
        assert(Near(follower:GetRight(), target:GetRight()), tostring(follower:GetRight()))
    "#,
        )
        .unwrap();
}
