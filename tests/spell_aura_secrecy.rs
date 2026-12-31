#![cfg(feature = "aura-containers")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn spell_aura_secrecy_uses_native_attribute_flags_and_contextual_default() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Secrets.GetSpellAuraSecrecy(1283888) == Enum.SecrecyLevel.NeverSecret)
        assert(C_Secrets.GetSpellAuraSecrecy(1283894) == Enum.SecrecyLevel.AlwaysSecret)
        assert(C_Secrets.GetSpellAuraSecrecy(35395) == Enum.SecrecyLevel.ContextuallySecret)
        assert(Enum.SecrecyLevel.NeverSecret == 0)
        assert(Enum.SecrecyLevel.AlwaysSecret == 1)
        assert(Enum.SecrecyLevel.ContextuallySecret == 2)
        assert(Enum.SecrecyLevelMeta.MinValue == 0)
        assert(Enum.SecrecyLevelMeta.MaxValue == 2)
        assert(Enum.SecrecyLevelMeta.NumValues == 3)
        "#,
    )
    .expect("base aura secrecy follows the native spell attributes");
    env.exec_maybe_secure(
        "assert(C_Secrets.GetSpellAuraSecrecy(1283888) == Enum.SecrecyLevel.NeverSecret)",
        true,
    )
    .expect("namespace and enum are available to secure aura code");
}

#[test]
fn spell_aura_secrecy_reuses_existing_spell_identifier_resolution() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local info = C_Spell.GetSpellInfo("Flash of Light")
        assert(info and info.spellID, "fixture spell must resolve through C_Spell")
        assert(C_Secrets.GetSpellAuraSecrecy("Flash of Light") ==
            C_Secrets.GetSpellAuraSecrecy(info.spellID))
        assert(C_Secrets.GetSpellAuraSecrecy("fLaSh Of LiGhT") ==
            Enum.SecrecyLevel.ContextuallySecret)
        assert(C_Secrets.GetSpellAuraSecrecy("1283888") == Enum.SecrecyLevel.NeverSecret)
        "#,
    )
    .expect("spell names and numeric strings use the modeled resolver");
}

#[cfg(not(feature = "client-wowforever"))]
// WM61 S8 establishes AlwaysSecret precedence when both SpellMisc flags are set.
// Retail SecretPredicateAPIDocumentation.lua:45 declares GetSpellAuraSecrecy.
#[test]
fn spell_aura_secrecy_prefers_always_secret_for_both_native_flags() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Secrets.GetSpellAuraSecrecy(1317008) == Enum.SecrecyLevel.AlwaysSecret)
        assert(C_Secrets.GetSpellAuraSecrecy(1126) == Enum.SecrecyLevel.NeverSecret)
        "#,
    )
    .expect("AlwaysSecret takes precedence over NeverSecret");
}

#[test]
fn spell_aura_secrecy_drives_blizzard_identity_candidate_filtering() {
    crate::common::with_timeout(90, || {
        crate::common::blizzard_addon_harness::with_blizzard_addon_closure(
            &["Blizzard_AuraContainer"],
            &[],
            |env, _| {
                env.exec_maybe_secure(
                    r#"
                    local never = { spellId = 1283888, isHelpful = false, isHarmful = true }
                    local contextual = { spellId = 35395, isHelpful = false, isHarmful = true }
                    local always = { spellId = 1283894, isHelpful = false, isHarmful = true }
                    assert(AuraContainerUtil.CanApplyIdentityCandidateFilters("player", never))
                    assert(not AuraContainerUtil.CanApplyIdentityCandidateFilters("player", contextual))
                    assert(not AuraContainerUtil.CanApplyIdentityCandidateFilters("player", always))
                    "#,
                    true,
                )
                .expect("actual aura filter honors native never-secret exemptions");
            },
        );
    });
}

#[test]
fn spell_cast_secrecy_uses_the_cast_flags_of_the_client() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Secrets.GetSpellCastSecrecy(1283895) == Enum.SecrecyLevel.AlwaysSecret)
        assert(C_Secrets.GetSpellCastSecrecy(1283896) == Enum.SecrecyLevel.NeverSecret)
        assert(C_Secrets.GetSpellCastSecrecy(19750) == Enum.SecrecyLevel.ContextuallySecret)
        assert(C_Secrets.ShouldUnitSpellCastBeSecret('player', 1283895))
        assert(not C_Secrets.ShouldUnitSpellCastBeSecret('party1', 1283896))

        local function cast() return UnitCastingInfo('player') end
        debug.setobjecttaint(cast, 'CastProbe')
        A_Admin.SetCasting(1283895, 'Hidden', 'cast-icon', 20)
        assert(issecretvalue((securecall(cast))))
        A_Admin.SetCasting(19750, 'Flash of Light', 'cast-icon', 20)
        assert(securecall(cast) == 'Flash of Light')
        "#,
    )
    .expect("the cast flags decide before the unit");
}

/// The client flags 1283884 always and 1283885 never secret, in all three clients.
#[test]
fn the_cooldown_flags_go_before_the_cooldown_restriction() {
    let env = WowLuaEnv::new().unwrap();
    for restricted in [false, true] {
        env.state().borrow_mut().cooldowns_restricted = restricted;
        env.exec(&format!(
            r#"
            local restricted = {restricted}
            assert(C_Secrets.GetSpellCooldownSecrecy(1283884) == Enum.SecrecyLevel.AlwaysSecret)
            assert(C_Secrets.GetSpellCooldownSecrecy(1283885) == Enum.SecrecyLevel.NeverSecret)
            assert(C_Secrets.GetSpellCooldownSecrecy(19750) == Enum.SecrecyLevel.ContextuallySecret)
            for spell, secret in pairs({{ [1283884] = true, [1283885] = false, [19750] = restricted }}) do
                assert(C_Secrets.ShouldSpellCooldownBeSecret(spell) == secret, spell)
                assert(issecretvalue(C_Spell.GetSpellCooldown(spell).startTime) == secret, spell)
                assert(issecretvalue(C_Spell.GetSpellCastCount(spell)) == secret, spell)
            end
            "#
        ))
        .expect("the flag of the spell decides before the restriction");
    }
}
