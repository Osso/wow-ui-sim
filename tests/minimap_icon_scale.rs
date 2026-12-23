//! `Minimap:SetIconScale`. Contract: `docs/specs/minimap-icon-scale.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

/// Retail, PTR and Forever document the method; the other clients do not.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
mod documented {
    use super::*;

    fn stored_scale(env: &WowLuaEnv) -> f32 {
        let state = env.state().borrow();
        let id = state.widgets.get_id_by_name("ScaleProbe").expect("minimap");
        state.widgets.get(id).expect("frame").minimap_icon_scale
    }

    fn probe_env() -> WowLuaEnv {
        let env = WowLuaEnv::new().expect("create Lua environment");
        env.exec(r#"CreateFrame("Minimap", "ScaleProbe", UIParent)"#)
            .expect("create a minimap");
        env
    }

    #[test]
    fn stores_the_scale_without_a_clamp() {
        let env = probe_env();
        assert_eq!(stored_scale(&env), 1.0);
        for (argument, stored) in [("1.5", 1.5), ("'2'", 2.0), ("0", 0.0), ("-3", -3.0)] {
            env.exec(&format!("ScaleProbe:SetIconScale({argument})"))
                .expect(argument);
            assert_eq!(stored_scale(&env), stored, "{argument}");
        }
        env.exec("ScaleProbe:SetToDefaults()").expect("reset");
        assert_eq!(stored_scale(&env), 1.0);
    }

    #[test]
    fn refuses_values_that_are_not_finite_floats() {
        let env = probe_env();
        env.exec("ScaleProbe:SetIconScale(2)").expect("set");
        let arguments = ["nil", "'wide'", "true", "0/0", "1/0", "-1/0", "1e39"];
        // The first call has no argument at all.
        for argument in std::iter::once(String::new()).chain(arguments.map(|a| format!(", {a}"))) {
            env.exec(&format!(
                r#"local ok, message = pcall(ScaleProbe.SetIconScale, ScaleProbe{argument})
                assert(not ok and message:find("Usage: Minimap:SetIconScale(scale)", 1, true), message)"#
            ))
            .expect(&argument);
            assert_eq!(stored_scale(&env), 2.0, "{argument}");
        }
    }

    #[test]
    fn has_no_getter() {
        let env = probe_env();
        env.exec("assert(ScaleProbe.GetIconScale == nil)")
            .expect("no native getter");
    }
}

#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
#[test]
fn is_absent_where_the_client_does_not_document_it() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(r#"assert(CreateFrame("Minimap").SetIconScale == nil)"#)
        .expect("no SetIconScale");
}
