use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn test_set_point_5arg_with_fixed_override() {
    let env = WowLuaEnv::new().unwrap();
    let (x, y): (f64, f64) = env
        .eval(
            r#"
            local parent = CreateFrame("Frame", "TestParent5Arg")
            parent:SetSize(800, 600)
            parent:SetPoint("CENTER")
            local child = CreateFrame("Frame", "TestChild5Arg", parent)
            child:SetSize(100, 50)

            -- Same fixed override
            child.SetPointBase = child.SetPoint
            child.SetPoint = function(self, point, relativeTo, relativePoint, offsetX, offsetY)
                if type(relativeTo) == "number" then
                    offsetX = relativeTo
                    offsetY = relativePoint
                    relativeTo = nil
                    relativePoint = nil
                end
                self:SetPointBase(point, relativeTo, relativePoint, offsetX, offsetY)
            end

            -- 5-arg form: SetPoint("TOPLEFT", parent, "TOPRIGHT", 5, -10)
            child:SetPoint("TOPLEFT", parent, "TOPRIGHT", 5, -10)
            local _, _, _, ox, oy = child:GetPoint(1)
            return ox, oy
        "#,
        )
        .unwrap();
    assert_eq!(
        (x, y),
        (5.0, -10.0),
        "5-arg SetPoint through fixed override preserves offsets"
    );
}

#[test]
fn set_parent_keeps_all_points_on_the_old_parent() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local parent = CreateFrame("Frame", nil, UIParent)
        parent:SetSize(200, 100)
        parent:SetPoint("CENTER")
        local other = CreateFrame("Frame", nil, UIParent)
        local child = CreateFrame("Frame", nil, parent)
        child:SetAllPoints()
        child:SetParent(other)
        assert(select(2, child:GetPoint(1)) == parent, "the first point keeps its target")
        assert(select(2, child:GetPoint(2)) == parent, "the second point keeps its target")
        "#,
    )
    .unwrap();
}
