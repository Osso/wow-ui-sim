//! Secret unit identities on Retail, PTR and Forever (clean-room answer 644).
#![cfg(unit_secrecy_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

fn create_identity_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create instanced identity environment");
    env.exec(
        r#"
        A_Admin.SetPlayerName('Instance Local Player')
        A_Admin.SetTarget('Instance Visitor', 63, 1, true)
        assert(UnitExists('target'))
        SavedVisitorGUID = UnitGUID('target')
        assert(SavedVisitorGUID ~= nil)
        "#,
    )
    .expect("create concrete player and target identities");
    env
}

fn assert_identity_outputs(env: &WowLuaEnv, token: &str, secret: bool) {
    let check = format!(
        r#"
        local token = '{token}'
        local expected = {secret}
        assert(UnitExists(token))
        local getters = {{UnitName, UnitNameUnmodified, UnitPVPName, UnitGUID}}
        local counts = {{2, 2, 1, 1}}
        for index, getter in ipairs(getters) do
            local value = getter(token)
            assert(value ~= nil, 'fixture getter must resolve a value')
            assert(select('#', getter(token)) == counts[index], 'return count')
            assert(issecretvalue(value) == expected, 'identity output classification')
        end
        local name, realm = UnitFullName(token)
        assert(select('#', UnitFullName(token)) == 2)
        assert(issecretvalue(name) == expected, 'full-name classification')
        -- Forever gives no second result for a foreign unit.
        assert(realm == nil or issecretvalue(realm) == expected, 'realm classification')
        "#,
    );
    env.exec(&check).expect("observe real name/GUID getters");
}

#[test]
fn instanced_identity_friendly_and_attackable_visitors_share_current_policy() {
    for is_enemy in [false, true] {
        let env = create_identity_env();
        {
            let mut state = env.state().borrow_mut();
            let target = state.current_target.as_mut().unwrap();
            target.is_enemy = is_enemy;
            target.reaction = if is_enemy { 1 } else { 5 };
        }
        env.exec(&format!(
            "assert(UnitCanAttack('player', 'target') == {is_enemy})"
        ))
        .expect("fixture exposes actual attackability contrast");
        assert_identity_outputs(&env, "target", false);
        env.state().borrow_mut().restricted_actions[4] = 2;
        assert_identity_outputs(&env, "target", true);
        assert_identity_outputs(&env, "player", false);
        env.exec("assert(not issecretvalue('Instance Visitor'))")
            .expect("secret getter output must not poison equal public literals");
    }
}

#[test]
fn instanced_identity_map_exit_changes_new_outputs_not_retained_values() {
    let env = create_identity_env();
    env.state().borrow_mut().restricted_actions[4] = 2;
    assert_identity_outputs(&env, "target", true);
    env.exec("RetainedVisitorName = UnitName('target'); RetainedVisitorGUID = UnitGUID('target')")
        .expect("retain genuinely restricted outputs");
    env.state().borrow_mut().restricted_actions[4] = 0;
    assert_identity_outputs(&env, "target", false);
    env.exec(
        r#"
        assert(UnitName('target') == 'Instance Visitor')
        assert(UnitGUID('target') == SavedVisitorGUID)
        assert(issecretvalue(RetainedVisitorName))
        assert(issecretvalue(RetainedVisitorGUID))
        "#,
    )
    .expect("new public results preserve payload without declassifying retained outputs");
}

#[test]
fn instanced_identity_group_exemption_follows_guid_alias_and_mind_control() {
    let env = create_identity_env();
    let member_guid: String = {
        let mut state = env.state().borrow_mut();
        assert!(
            !state.party_members.is_empty(),
            "fixture needs a real member"
        );
        state.party_members.truncate(1);
        state.party_group_active = true;
        state.party_members[0].name = "Instance Ally".to_string();
        // Existing party GUID provider; capture before enabling instance restriction.
        state.current_target.as_mut().unwrap().name = "Instance Ally".to_string();
        drop(state);
        env.eval("return UnitGUID('party1')")
            .expect("capture actual member GUID before querying restricted outputs")
    };
    {
        let mut state = env.state().borrow_mut();
        state.restricted_actions[4] = 2;
        state.current_target.as_mut().unwrap().guid = member_guid.clone();
        state.current_target.as_mut().unwrap().is_enemy = false;
        state.current_target.as_mut().unwrap().reaction = 5;
        state.current_focus = state.current_target.clone();
    }
    assert_identity_outputs(&env, "party1", false);
    assert_identity_outputs(&env, "target", false);
    assert_identity_outputs(&env, "focus", false);
    env.exec("assert(not UnitCanAttack('player', 'target'))")
        .expect("ally initially nonattackable");
    {
        let mut state = env.state().borrow_mut();
        state
            .instance_identity
            .mind_controlled_guids
            .insert(member_guid.clone());
        state.current_target.as_mut().unwrap().is_enemy = true;
    }
    env.exec("assert(UnitCanAttack('player', 'target'))")
        .expect("host control fixture changes attackability, not identity membership");
    assert_identity_outputs(&env, "party1", false);
    assert_identity_outputs(&env, "target", false);
    assert_identity_outputs(&env, "focus", false);
    env.state().borrow_mut().party_group_active = false;
    assert_identity_outputs(&env, "target", true);
}

#[test]
fn instanced_identity_control_alone_does_not_exempt_a_visitor() {
    let env = create_identity_env();
    let guid: String = env.eval("return SavedVisitorGUID").expect("visitor GUID");
    {
        let mut state = env.state().borrow_mut();
        state.restricted_actions[4] = 2;
        state.instance_identity.mind_controlled_guids.insert(guid);
        state.current_target.as_mut().unwrap().is_enemy = false;
        state.current_target.as_mut().unwrap().reaction = 5;
    }
    assert_identity_outputs(&env, "target", true);
}

#[test]
fn instanced_identity_explicit_secret_override_is_independent_of_map_exemption() {
    let env = create_identity_env();
    let guid: String = env.eval("return SavedVisitorGUID").expect("visitor GUID");
    env.state().borrow_mut().restricted_actions[4] = 2;
    env.state()
        .borrow_mut()
        .instance_identity
        .player_owned_guids
        .insert(guid.clone());
    assert_identity_outputs(&env, "target", false);
    env.state()
        .borrow_mut()
        .identity_secret_guids
        .insert(guid.clone());
    assert_identity_outputs(&env, "target", true);
    env.state().borrow_mut().identity_secret_guids.remove(&guid);
    assert_identity_outputs(&env, "target", false);
}

#[test]
fn instanced_identity_tainted_caller_observes_context_without_losing_taint() {
    let env = create_identity_env();
    env.state().borrow_mut().restricted_actions[4] = 2;
    env.exec(
        r#"
        assert(debug.getstacktaint() == nil)
        local function addonCaller()
            assert(debug.getstacktaint() == 'InstanceIdentityAddon')
            assert(issecretvalue(UnitName('target')))
            assert(issecretvalue(UnitGUID('target')))
            assert(not issecretvalue(UnitName('player')))
            assert(debug.getstacktaint() == 'InstanceIdentityAddon')
        end
        debug.setobjecttaint(addonCaller, 'InstanceIdentityAddon')
        assert(securecall(pcall, addonCaller))
        assert(debug.getstacktaint() == nil)
        "#,
    )
    .expect("getter producers preserve secure and tainted caller contexts");
}

#[test]
fn an_instance_makes_foreign_units_secret_until_the_player_leaves() {
    let env = create_identity_env();
    env.exec(
        r#"
        local target = {}
        local watcher = CreateFrame('Frame')
        watcher:RegisterEvent('ADDON_RESTRICTION_STATE_CHANGED')
        watcher:SetScript('OnEvent', function(_, _, kind, state)
            table.insert(target, kind .. ':' .. state .. ':' .. tostring(issecretvalue(UnitName('target'))))
        end)
        local function secret()
            local class, file, id = UnitClass('target')
            local results = {class, file, id, UnitClassBase('target'), (UnitName('target')), UnitGUID('target')}
            assert(#results == 6)
            for _, value in ipairs(results) do
                assert(issecretvalue(value) == issecretvalue(class))
            end
            return issecretvalue(class)
        end
        assert(not secret())
        A_Admin.SetInstanceInfo('Deadmines', 'party', 1, 5)
        assert(secret() and not issecretvalue(UnitName('player')))
        A_Admin.SetInInstance(false)
        assert(not secret())
        assert(table.concat(target, ' ') == '4:1:false 4:0:false', table.concat(target, ' '))
        "#,
    )
    .expect("the Map restriction follows the instance");
}

#[test]
fn each_unit_of_a_compound_token_must_be_public() {
    let env = create_identity_env();
    env.exec("A_Admin.SetInstanceInfo('Deadmines', 'party', 1, 5)")
        .expect("instance");
    let player: String = env.eval("return UnitGUID('player')").expect("player GUID");
    env.state()
        .borrow_mut()
        .unit_target_guids
        .insert("target".into(), player.clone());
    env.exec("assert(C_Secrets.ShouldUnitIdentityBeSecret('targettarget'))")
        .expect("the target of a foreign unit");
    env.state()
        .borrow_mut()
        .current_target
        .as_mut()
        .unwrap()
        .guid = player;
    env.exec("assert(not C_Secrets.ShouldUnitIdentityBeSecret('targettarget'))")
        .expect("the target of a public unit");
}

#[test]
fn the_name_of_a_foreign_player_is_public_in_a_pvp_match() {
    let env = create_identity_env();
    env.exec("A_Admin.SetInstanceInfo('Warsong Gulch', 'pvp', 0, 10)")
        .expect("battleground");
    let mut state = env.state().borrow_mut();
    state.pvp_match_active = true;
    state.current_target.as_mut().unwrap().guid = "Player-1-0000BEEF".into();
    drop(state);
    env.exec(
        r#"
        assert(not issecretvalue(UnitName('target')))
        assert(issecretvalue(UnitNameUnmodified('target')) and issecretvalue(UnitGUID('target')))
        "#,
    )
    .expect("only UnitName has the exception");
}
