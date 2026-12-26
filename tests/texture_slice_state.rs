//! Texture slice state across SetTexCoord and SetAtlas (issue #89, item 50).

use wow_ui_sim::lua_api::WowLuaEnv;

fn slice_state(script: &str) -> (f64, f64, f64, f64, f64) {
    let env = WowLuaEnv::new().unwrap();
    env.exec("Tex = UIParent:CreateTexture()").unwrap();
    env.exec(script).unwrap();
    env.eval(
        "local l, t, r, b = Tex:GetTextureSliceMargins() return l, t, r, b, Tex:GetTextureSliceMode()",
    )
    .unwrap()
}

const SLICED: &str = "Tex:SetTextureSliceMargins(1, 2, 3, 4) Tex:SetTextureSliceMode(1) ";

#[test]
fn tex_coord_keeps_margins_and_mode() {
    for coords in ["0, 1, 0, 1", "0, 0.5, 0, 1", "0, 0, 0, 1, 1, 0, 1, 1"] {
        let state = slice_state(&format!("{SLICED} Tex:SetTexCoord({coords})"));
        assert_eq!(state, (1.0, 2.0, 3.0, 4.0, 1.0), "{coords}");
    }
}

#[test]
fn successful_set_atlas_drops_the_slice_state_of_the_caller() {
    let state = slice_state(&format!(
        "{SLICED} Tex:SetAtlas('ui-hud-cooldownmanager-bar')"
    ));
    assert_eq!(state, (0.0, 0.0, 0.0, 0.0, 0.0));
}

#[test]
fn slice_getters_return_the_caller_values_on_a_sliced_atlas() {
    let atlas = "Tex:SetAtlas('ui-hud-cooldownmanager-bar') assert(Tex:GetAtlas()) ";
    let state = slice_state(&format!("{atlas} Tex:SetTextureSliceMode(1)"));
    assert_eq!(state, (0.0, 0.0, 0.0, 0.0, 1.0));
    let state = slice_state(&format!("{atlas} {SLICED} Tex:ClearTextureSlice()"));
    assert_eq!(state, (0.0, 0.0, 0.0, 0.0, 0.0));
}

#[test]
fn nil_set_atlas_keeps_slice_state() {
    let state = slice_state(&format!("{SLICED} Tex:SetAtlas(nil)"));
    assert_eq!(state, (1.0, 2.0, 3.0, 4.0, 1.0));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn tex_coord_out_of_range_fails_without_a_change() {
    let env = WowLuaEnv::new().unwrap();
    for bad in [
        "0, 10001, 0, 1",
        "0, 0, 0, 1, 1, 0, 1, -10001",
        "0, 1, 0, 0/0",
        "0, 1/0, 0, 1",
        "-1/0, 1, 0, 1",
        "0, 0, 0, 1, 1, 0, 1, 0/0",
        "0, 0, 0, 1, 1, 0, 1/0, 1",
        "-1/0, 0, 0, 1, 1, 0, 1, 1",
    ] {
        let (ok, message, same): (bool, String, bool) = env
            .eval(&format!(
                r#"
                local tex = UIParent:CreateTexture()
                tex:SetTexCoord(0.25, 0.75, 0, 1)
                local before = table.concat({{ tex:GetTexCoord() }}, ",")
                local ok, message = pcall(tex.SetTexCoord, tex, {bad})
                return ok, tostring(message), before == table.concat({{ tex:GetTexCoord() }}, ",")
                "#
            ))
            .unwrap();
        assert!(!ok && same, "{bad}");
        assert!(message.contains("TexCoord out of range"), "{message}");
    }
    env.exec("UIParent:CreateTexture():SetTexCoord(-10000, 10000, -10000, 10000)")
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn tex_coord_reads_arguments_that_are_not_numbers_as_zero() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local actual, expected = UIParent:CreateTexture(), UIParent:CreateTexture()
        local function same(message)
            assert(table.concat({ actual:GetTexCoord() }, ",")
                == table.concat({ expected:GetTexCoord() }, ","), message)
        end
        actual:SetTexCoord({}, 0.5, nil, 1)
        expected:SetTexCoord(0, 0.5, 0, 1)
        same("four")
        actual:SetTexCoord(nil, 0, 0, 1, 0.5, {}, 0.5, 1)
        expected:SetTexCoord(0, 0, 0, 1, 0.5, 0, 0.5, 1)
        same("eight")
        "#,
    )
    .unwrap();
}
