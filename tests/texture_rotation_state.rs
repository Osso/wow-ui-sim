//! SetRotation leaves the region rect and texture coordinates alone (issue #89, item 51).

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn rotation_keeps_rect_size_and_tex_coords() {
    let env = WowLuaEnv::new().unwrap();
    let (same, rotation): (bool, f64) = env
        .eval(
            r#"
            local tex = UIParent:CreateTexture()
            tex:SetSize(64, 16)
            tex:SetPoint("CENTER")
            tex:SetTexCoord(0.25, 0.75, 0, 1)
            local function geometry()
                local values = { tex:GetRect() }
                for _, value in ipairs({ tex:GetSize() }) do table.insert(values, value) end
                for _, value in ipairs({ tex:GetTexCoord() }) do table.insert(values, value) end
                return table.concat(values, ",")
            end
            local before = geometry()
            tex:SetRotation(1, { x = 0, y = 1 })
            return before == geometry(), tex:GetRotation()
            "#,
        )
        .unwrap();
    assert!(same);
    assert_eq!(rotation, 1.0);
}
