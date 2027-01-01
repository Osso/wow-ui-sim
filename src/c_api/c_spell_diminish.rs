pub(crate) use sim_combat::c_api::c_spell_diminish::register_c_spell_diminish_surface;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn spell_diminish_categories_are_ipairs_safe() {
        let env = WowLuaEnv::new().expect("env");
        let (count, first_category, first_name, supported): (i32, i32, String, bool) = env
            .eval(
                r#"
                local categories = C_SpellDiminish.GetAllSpellDiminishCategories(Enum.SpellDiminishRuleset.PvP)
                return #categories,
                    categories[1].category,
                    categories[1].name,
                    C_SpellDiminish.IsSystemSupported()
                "#,
            )
            .expect("query spell diminish categories");

        assert_eq!(count, 8);
        assert_eq!(first_category, 0);
        assert_eq!(first_name, "Root");
        assert_eq!(supported, !cfg!(feature = "client-wowforever"));
    }
}
