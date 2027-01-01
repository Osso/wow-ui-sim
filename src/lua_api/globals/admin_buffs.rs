pub(super) use sim_system::lua_api::globals::admin_buffs::add_buff;
pub(super) use sim_system::lua_api::globals::admin_buffs::add_debuff;
pub(super) use sim_system::lua_api::globals::admin_buffs::clear_buffs;
pub(super) use sim_system::lua_api::globals::admin_buffs::remove_buff;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    const ADD_DEBUFF: &str = r#"A_Admin.ClearBuffs(); A_Admin.AddDebuff(589, "Shadow Word: Pain", "136207", 30, 1, "Magic")"#;

    #[test]
    fn add_debuff_populates_player_harmful_aura_queries() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(ADD_DEBUFF).unwrap();
        env.exec(
            r#"
            local aura = C_UnitAuras.GetAuraDataByIndex("player", 1, "HARMFUL")
            assert(aura.name == "Shadow Word: Pain" and aura.dispelName == "Magic")
            "#,
        )
        .unwrap();
    }

    /// Wrath `FrameXML/BuffFrame.lua:125` reads `name, rank, texture, count, debuffType, ...`;
    /// the other Classic clients have no `rank`.
    #[cfg(not(modern_retail_api))]
    #[test]
    fn add_debuff_populates_unit_debuff() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(ADD_DEBUFF).unwrap();
        let dispel_index = if cfg!(feature = "client-wrath") { 5 } else { 4 };
        env.exec(&format!(
            r#"
            local fields = {{UnitDebuff("player", 1)}}
            assert(fields[1] == "Shadow Word: Pain" and fields[{dispel_index}] == "Magic")
            "#
        ))
        .unwrap();
    }
}
