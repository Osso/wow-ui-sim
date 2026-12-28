use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn unit_relationship_defaults_are_registered_by_unit_owner() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let result: String = env
        .eval(
            r#"
            if UnitIsPossessed("player") then return "possessed" end
            if LE_REALM_RELATION_SAME ~= 1 then return "realm constant" end
            if UnitRealmRelationship("player") ~= LE_REALM_RELATION_SAME then return "realm" end
            if UnitInPartyIsAI("player") then return "ai_party" end
            if UnitIsPVPFreeForAll("player") then return "pvp_ffa" end
            if UnitPhaseReason("player") ~= nil then return "phase" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

/// Clean-room 412: a number for a player only, and nil for each other unit.
#[test]
fn unit_realm_relationship_is_a_number_for_players_only() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.exec(
        r#"
        local function expect(value, label, ...)
            assert(select('#', UnitRealmRelationship(...)) == 1, label .. ' result count')
            local got = UnitRealmRelationship(...)
            assert(got == value, label .. ': ' .. tostring(got))
        end
        expect(1, 'local player', 'player')
        expect(nil, 'no unit')
        expect(nil, 'empty target', 'target')
        expect(nil, 'empty party slot', 'party1')
        A_Admin.SetPartySize(1)
        A_Admin.SetPartyMember(1, 'Partner', 1, 30)
        expect(1, 'party member', 'party1')
        A_Admin.SetTarget('Boss', 63, 1, true)
        expect(nil, 'NPC target', 'target')
        A_Admin.SetTarget('Talker', 60, 1, false)
        expect(1, 'player target', 'target')
        "#,
    )
    .unwrap();
}
