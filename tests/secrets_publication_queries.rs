//! C_Secrets queries describe the simulator's existing secrecy policies.
#![cfg(all(feature = "retail-12-0-0", feature = "profile-retail"))]

use rilua::LuaApiMut;
use wow_ui_sim::lua_api::WowLuaEnv;

fn probe_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        function AddonProbe(body)
            local function run()
                body()
                assert(debug.getstacktaint() == 'SecretsProbe')
            end
            debug.setobjecttaint(run, 'SecretsProbe')
            assert(securecall(pcall, run))
        end
        "#,
    )
    .unwrap();
    env
}

#[test]
fn secrets_publication_cooldown_queries_agree_with_all_three_outputs() {
    let env = probe_env();
    env.state().borrow_mut().action_bars.insert(17, 19750);
    let restricted_epoch = cfg!(feature = "retail-12-0-5");
    for restricted in [false, true, false] {
        env.state().borrow_mut().cooldowns_restricted = restricted;
        let expected = restricted && restricted_epoch;
        env.exec(&format!(
            r#"
            local pairs = {{
                {{ function() return C_Secrets.ShouldSpellCooldownBeSecret(19750) end,
                   function() return C_Spell.GetSpellCooldown(19750).duration end }},
                {{ function() return C_Secrets.ShouldActionCooldownBeSecret(17) end,
                   function() return C_ActionBar.GetActionCooldown(17).duration end }},
                {{ function() return C_Secrets.ShouldSpellBookItemCooldownBeSecret(5, 0) end,
                   function() return C_SpellBook.GetSpellBookItemCooldown(5, 0).duration end }},
            }}
            AddonProbe(function()
                for _, pair in ipairs(pairs) do
                    local query = pair[1]()
                    assert(query == {expected})
                    assert(not issecretvalue(query))
                    assert(issecretvalue(pair[2]()) == query)
                end
            end)
            assert(not C_Secrets.ShouldSpellBookItemCooldownBeSecret(99999, 0))
            assert(not C_Secrets.ShouldSpellBookItemCooldownBeSecret(5, 1))
            assert(C_Secrets.GetSpellCooldownSecrecy(19750) == Enum.SecrecyLevel.ContextuallySecret)
            "#,
        ))
        .unwrap();
    }
}

#[test]
#[cfg(feature = "retail-12-1-0")]
fn secrets_publication_aura_queries_agree_with_access_and_spell_exemptions() {
    let env = probe_env();
    {
        let mut state = env.state().borrow_mut();
        let mut aura = state.player.buffs[0].clone();
        aura.aura_instance_id = 71;
        aura.spell_id = 9072;
        aura.is_helpful = true;
        let mut public = aura.clone();
        public.aura_instance_id = 72;
        public.spell_id = 1126;
        state.player.buffs = vec![aura, public];
    }
    for restricted in [false, true, false] {
        env.state().borrow_mut().restricted_actions[0] = if restricted { 2 } else { 0 };
        env.exec(&format!(
            r#"
            local pairs = {{
                {{ function() return C_Secrets.ShouldUnitAuraIndexBeSecret('player', 1, 'HELPFUL') end,
                   function() return C_UnitAuras.GetAuraDataByIndex('player', 1, 'HELPFUL') end }},
                {{ function() return C_Secrets.ShouldUnitAuraInstanceBeSecret('player', 71) end,
                   function() return C_UnitAuras.GetAuraDataByAuraInstanceID('player', 71) end }},
                {{ function() return C_Secrets.ShouldUnitAuraSlotBeSecret('player', 71) end,
                   function() return C_UnitAuras.GetAuraDataBySlot('player', 71) end }},
            }}
            assert(C_Secrets.ShouldAurasBeSecret() == {restricted})
            for _, pair in ipairs(pairs) do
                assert(pair[1]() == {restricted})
                -- WM61 S3: field publication, not whole-table secrecy.
                -- Retail UnitAuraDocumentation.lua:190,208,227 declares the queries.
                local data = pair[2]()
                assert(not issecretvalue(data))
                assert(issecretvalue(data.spellId) == pair[1]())
            end
            AddonProbe(function()
                for _, pair in ipairs(pairs) do
                    assert(not issecretvalue(pair[1]()))
                    assert(pcall(pair[2]) == not pair[1]())
                end
                assert(C_Secrets.ShouldSpellAuraBeSecret(9072) == {restricted})
                assert(not C_Secrets.ShouldSpellAuraBeSecret(1126))
                local public = C_UnitAuras.GetPlayerAuraBySpellID(1126)
                assert(not issecretvalue(public))
                assert((C_UnitAuras.GetPlayerAuraBySpellID(9072) == nil) == {restricted})
            end)
            local aura = C_UnitAuras.GetPlayerAuraBySpellID(9072)
            assert(not issecretvalue(aura))
            assert(issecretvalue(aura.spellId) == {restricted})
            "#,
        )).unwrap();
    }
}

#[test]
#[cfg(feature = "retail-12-0-5")]
fn secrets_publication_identity_reads_live_classification_and_exemptions() {
    let env = probe_env();
    env.state().borrow_mut().party_group_active = true;
    let guid: String = env.eval("return UnitGUID('party1')").unwrap();
    for restricted in [false, true, false] {
        {
            let mut state = env.state().borrow_mut();
            state.restricted_actions[4] = 2;
            if restricted {
                state.identity_secret_guids.insert(guid.clone());
            } else {
                state.identity_secret_guids.remove(&guid);
            }
        }
        env.exec(&format!(
            r#"
            AddonProbe(function()
                local query = C_Secrets.ShouldUnitIdentityBeSecret('party1')
                assert(query == {restricted} and not issecretvalue(query))
                assert(issecretvalue(UnitGUID('party1')) == query)
                assert(issecretvalue(UnitFullName('party1')) == query)
                assert(not C_Secrets.ShouldUnitIdentityBeSecret('player'))
                assert(not C_Secrets.ShouldUnitIdentityBeSecret('absent'))
            end)
            "#,
        ))
        .unwrap();
    }
}

#[test]
#[cfg(feature = "retail-12-0-5")]
fn secrets_publication_identity_queries_follow_map_group_and_owned_guid_changes() {
    let env = probe_env();
    env.exec("A_Admin.SetTarget('Secret Visitor', 63, 1, true)")
        .unwrap();
    let visitor: String = env.eval("return UnitGUID('target')").unwrap();
    env.state().borrow_mut().party_group_active = true;
    let member: String = env.eval("return UnitGUID('party1')").unwrap();
    for (map, owned, group_alias, group, override_secret, expected) in [
        (false, false, false, false, false, false),
        (true, false, false, false, false, true),
        (true, true, false, false, false, false),
        (true, false, true, true, false, false),
        (true, false, true, false, false, true),
        (true, true, false, false, true, true),
        (false, false, false, false, false, false),
    ] {
        {
            let mut sim = env.state().borrow_mut();
            let guid = if group_alias { &member } else { &visitor };
            sim.current_target.as_mut().unwrap().guid = guid.clone();
            sim.party_group_active = group;
            sim.restricted_actions[4] = if map { 2 } else { 0 };
            sim.instance_identity.player_owned_guids.clear();
            sim.identity_secret_guids.clear();
            if owned {
                sim.instance_identity
                    .player_owned_guids
                    .insert(guid.clone());
            }
            if override_secret {
                sim.identity_secret_guids.insert(guid.clone());
            }
        }
        env.exec(&format!(
            "AddonProbe(function() local flag = C_Secrets.ShouldUnitIdentityBeSecret('target'); \
             assert(flag == {expected}); assert(issecretvalue(UnitGUID('target')) == flag); \
             assert(not issecretvalue(flag)) end)"
        ))
        .unwrap();
    }
    env.state().borrow_mut().current_target = None;
    env.exec("assert(not C_Secrets.ShouldUnitIdentityBeSecret('target')); assert(UnitGUID('target') == nil)")
        .unwrap();
}

#[test]
fn secrets_publication_queries_match_the_outputs_that_restrictions_do_not_change() {
    let env = probe_env();
    env.exec("A_Admin.SetCasting(19750, 'Flash of Light', 'cast-icon', 20)")
        .unwrap();
    env.exec("assert(UnitCastingInfo('player') == 'Flash of Light')")
        .unwrap();
    // Restriction inputs do not change power, maximum health and own casts, and must not invent
    // missing comparison or active-totem secrecy policies.
    for restricted in [false, true, false] {
        {
            let mut state = env.state().borrow_mut();
            state.unit_stats_restricted = restricted;
            state.cooldowns_restricted = restricted;
            state.restricted_actions[0] = if restricted { 2 } else { 0 };
            state.player.in_combat = restricted;
        }
        env.exec(
            r#"
            assert(C_Secrets.HasSecretRestrictions())
            assert(not issecretvalue(C_Secrets.HasSecretRestrictions()))
            local pairs = {
                { function() return C_Secrets.ShouldUnitHealthMaxBeSecret('player') end,
                  function() return UnitHealthMax('player') end },
                { function() return C_Secrets.ShouldUnitPowerBeSecret('player', 0) end,
                  function() return UnitPower('player', 0) end, true },
                { function() return C_Secrets.ShouldUnitPowerBeSecret('player', 4) end,
                  function() return UnitPower('player', 4) end },
                { function() return C_Secrets.ShouldUnitPowerMaxBeSecret('player', 0) end,
                  function() return UnitPowerMax('player', 0) end },
                { function() return C_Secrets.ShouldUnitComparisonBeSecret('player', 'player') end,
                  function() return UnitIsUnit('player', 'player') end },
                { function() return C_Secrets.ShouldTotemSlotBeSecret(1) end,
                  function() return GetTotemInfo(1) end },
                { function() return C_Secrets.ShouldUnitSpellCastBeSecret('player', 19750) end,
                  function() return UnitCastingInfo('player') end },
            }
            AddonProbe(function()
                for index, pair in ipairs(pairs) do
                    local query, expected = pair[1](), pair[3] or false
                    assert(query == expected and not issecretvalue(query), index)
                    assert(issecretvalue((pair[2]())) == expected, index)
                end
                assert(not C_Secrets.ShouldTotemSpellBeSecret(19750))
            end)
            assert(C_Secrets.GetPowerTypeSecrecy(0) == Enum.SecrecyLevel.ContextuallySecret)
            assert(C_Secrets.GetPowerTypeSecrecy(4) == Enum.SecrecyLevel.NeverSecret)
            assert(C_Secrets.GetSpellCastSecrecy(19750) == Enum.SecrecyLevel.ContextuallySecret)
            "#,
        )
        .unwrap();
    }
}

#[test]
fn secrets_publication_selector_authentication_preserves_caller_taint() {
    let env = probe_env();
    {
        let loader = env.loader_env();
        let mut lua = loader.rilua_mut();
        let unit = rilua::table_security::wrap_host_secret_string(lua.state_mut(), "player");
        lua.set_global_val("SecretUnit", unit).unwrap();
        let number = rilua::table_security::wrap_host_secret_number(lua.state_mut(), 19750.0);
        lua.set_global_val("SecretNumber", number).unwrap();
    }
    env.exec(
        r#"
        local secretUnit = SecretUnit
        local secretNumber = SecretNumber
        local calls = {
            function() return C_Secrets.GetPowerTypeSecrecy(secretNumber) end,
            function() return C_Secrets.GetSpellCastSecrecy(secretNumber) end,
            function() return C_Secrets.GetSpellCooldownSecrecy(secretNumber) end,
            function() return C_Secrets.ShouldActionCooldownBeSecret(secretNumber) end,
            function() return C_Secrets.ShouldSpellAuraBeSecret(secretNumber) end,
            function() return C_Secrets.ShouldSpellBookItemCooldownBeSecret(5, secretNumber) end,
            function() return C_Secrets.ShouldSpellCooldownBeSecret(secretNumber) end,
            function() return C_Secrets.ShouldTotemSlotBeSecret(secretNumber) end,
            function() return C_Secrets.ShouldTotemSpellBeSecret(secretNumber) end,
            function() return C_Secrets.ShouldUnitAuraIndexBeSecret(secretUnit, 1) end,
            function() return C_Secrets.ShouldUnitAuraInstanceBeSecret(secretUnit, 71) end,
            function() return C_Secrets.ShouldUnitAuraSlotBeSecret(secretUnit, 71) end,
            function() return C_Secrets.ShouldUnitComparisonBeSecret('player', secretUnit) end,
            function() return C_Secrets.ShouldUnitHealthMaxBeSecret(secretUnit) end,
            function() return C_Secrets.ShouldUnitIdentityBeSecret(secretUnit) end,
            function() return C_Secrets.ShouldUnitPowerBeSecret('player', secretNumber) end,
            function() return C_Secrets.ShouldUnitPowerMaxBeSecret('player', secretNumber) end,
            function() return C_Secrets.ShouldUnitSpellCastBeSecret('player', secretNumber) end,
        }
        for index, call in ipairs(calls) do
            assert(pcall(call), 'secure selector ' .. index)
        end
        AddonProbe(function()
            for index, call in ipairs(calls) do
                assert(not pcall(call), 'tainted selector ' .. index)
            end
        end)
        "#,
    )
    .unwrap();
}
