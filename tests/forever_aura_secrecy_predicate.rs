//! The secrecy predicates of Forever and the values that they describe.
#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Combat, encounter, challenge mode and a rated match hide the auras; `Map` does not.
#[test]
fn forever_auras_are_secret_while_one_of_four_restrictions_is_active() {
    let env = WowLuaEnv::new().unwrap();
    // The buffs at the start are a random choice, and some of them are never secret.
    env.exec(
        r#"
        A_Admin.ClearBuffs()
        A_Admin.AddBuff(19750, "Flash of Light", "135907", 60, 1)
        assert(C_Secrets.GetSpellAuraSecrecy(19750) == Enum.SecrecyLevel.ContextuallySecret)
        "#,
    )
    .unwrap();
    for (kind, level, secret) in [
        (0, 2, true),
        (1, 2, true),
        (2, 2, true),
        (3, 2, true),
        (0, 1, false),
        (4, 2, false),
    ] {
        env.state().borrow_mut().restricted_actions = Default::default();
        env.state().borrow_mut().restricted_actions[kind] = level;
        env.exec(&format!(
            r#"
            assert(C_Secrets.ShouldAurasBeSecret() == {secret})
            local data = C_UnitAuras.GetAuraDataByIndex('player', 1, 'HELPFUL')
            assert(data and not issecretvalue(data))
            assert(issecretvalue(data.name) == {secret})
            local function addon()
                return pcall(C_UnitAuras.GetAuraDataByIndex, 'player', 1, 'HELPFUL')
            end
            debug.setobjecttaint(addon, 'AuraPredicateProbe')
            assert(addon() == not {secret})
            "#
        ))
        .unwrap();
    }
}

/// The Forever documentation of the predicates and of these readers is the one of Retail.
#[test]
fn forever_cooldown_and_stat_predicates_agree_with_the_readers() {
    let env = WowLuaEnv::new().unwrap();
    for restricted in [false, true, false] {
        {
            let mut state = env.state().borrow_mut();
            state.cooldowns_restricted = restricted;
            state.unit_stats_restricted = restricted;
        }
        env.exec(&format!(
            r#"
            assert(C_Secrets.ShouldCooldownsBeSecret() == {restricted})
            assert(C_Secrets.ShouldSpellCooldownBeSecret(19750) == {restricted})
            assert(issecretvalue(C_Spell.GetSpellCooldown(19750).startTime) == {restricted})
            assert(C_Secrets.ShouldUnitStatsBeSecret() == {restricted})
            assert(issecretvalue((UnitStat("player", 1))) == {restricted})
            "#
        ))
        .unwrap();
    }
}
