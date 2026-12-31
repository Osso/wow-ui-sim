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

#[test]
fn a_supplied_follower_of_the_party_is_ai() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetPartySize(2); assert(not UnitInPartyIsAI('party1'))")
        .unwrap();
    let guid: String = env.eval("return UnitGUID('party1')").unwrap();
    env.state().borrow_mut().party_ai_guids.insert(guid);
    env.exec("assert(UnitInPartyIsAI('party1') and not UnitInPartyIsAI('party2'))")
        .unwrap();
}
