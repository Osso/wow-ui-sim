#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn set_alpha_to_zero_preserves_strata_buckets() {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local texture = UIParent:CreateTexture("AlphaBucketTexture")
            texture:SetSize(10, 10)
            texture:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 0, 0)
            texture:SetTexture("Interface/Buttons/UI-Panel-Button-Up")
            "#,
        )
        .unwrap();

        build_strata_buckets(&env);
        env.exec(r#"AlphaBucketTexture:SetAlpha(0)"#).unwrap();

        assert!(
            env.state().borrow().strata_buckets.is_some(),
            "SetAlpha crossing to zero should not invalidate strata buckets",
        );
    }

    #[test]
    fn set_alpha_from_zero_preserves_strata_buckets() {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local texture = UIParent:CreateTexture("AlphaBucketRestoreTexture")
            texture:SetSize(10, 10)
            texture:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 0, 0)
            texture:SetTexture("Interface/Buttons/UI-Panel-Button-Up")
            texture:SetAlpha(0)
            "#,
        )
        .unwrap();

        build_strata_buckets(&env);
        env.exec(r#"AlphaBucketRestoreTexture:SetAlpha(1)"#)
            .unwrap();

        assert!(
            env.state().borrow().strata_buckets.is_some(),
            "SetAlpha crossing from zero should not invalidate strata buckets",
        );
    }

    #[test]
    fn set_alpha_from_boolean_uses_supplied_alpha_values() {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "AlphaBoolCustomFrame", UIParent)
            frame:SetAlphaFromBoolean(true, 0.5, 0.25)
            "#,
        )
        .unwrap();

        let true_alpha: f64 = env.eval("return AlphaBoolCustomFrame:GetAlpha()").unwrap();
        assert!(
            (true_alpha - 0.5).abs() < 0.001,
            "true branch should use alphaIfTrue"
        );

        env.exec(r#"AlphaBoolCustomFrame:SetAlphaFromBoolean(false, 0.5, 0.25)"#)
            .unwrap();
        let false_alpha: f64 = env.eval("return AlphaBoolCustomFrame:GetAlpha()").unwrap();
        assert!(
            (false_alpha - 0.25).abs() < 0.001,
            "false branch should use alphaIfFalse"
        );
    }

    fn build_strata_buckets(env: &WowLuaEnv) {
        let mut state = env.state().borrow_mut();
        let _ = state.get_strata_buckets();
        assert!(
            state.strata_buckets.is_some(),
            "test setup should build cached strata buckets",
        );
    }
}
