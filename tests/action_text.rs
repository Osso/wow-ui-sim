//! Inferred macro-label semantics; native qualifying action types remain unprobed.
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn action_text_reads_macro_names_and_returns_plain_boolean() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local id = CreateMacro("DrinkBot Water", "icon", "/use water")
        PickupMacro(id); PlaceAction(171)
        assert(GetActionInfo(171) == "macro")
        assert(C_ActionBar.UsesActionText(171) == true, "placed macro must use text")
        assert(type(C_ActionBar.UsesActionText(171)) == "boolean")
        assert(not issecretvalue(C_ActionBar.UsesActionText(171)))
        assert(select("#", C_ActionBar.UsesActionText(171)) == 1)
        assert(C_ActionBar.GetActionText(171) == "DrinkBot Water", "text must be exact stored name")
        assert(select("#", C_ActionBar.GetActionText(171)) == 1)
        EditMacro(id, "  Renamed Water  ", nil, "#showtooltip water")
        assert(C_ActionBar.UsesActionText(171) == true)
        assert(C_ActionBar.GetActionText(171) == "  Renamed Water  ", "rename must be visible without reassignment")
        EditMacro(id, nil, nil, "")
        assert(C_ActionBar.UsesActionText(171) == true, "body does not select label usage")
        assert(C_ActionBar.GetActionText(171) == "  Renamed Water  ")
        "##,
    )
    .unwrap();
}

#[test]
fn action_text_tracks_cursor_move_slot_transfer_and_spell_replacement() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local id = CreateMacro("MoveLabel", "icon", "/say hello")
        PickupMacro(id); PlaceAction(171)
        PickupAction(171); PlaceAction(172)
        assert(C_ActionBar.UsesActionText(171) == false)
        assert(C_ActionBar.GetActionText(171) == nil)
        assert(C_ActionBar.UsesActionText(172) == true, "cursor move must preserve label usage")
        assert(C_ActionBar.GetActionText(172) == "MoveLabel")
        PickupAction(172); PlaceAction(173)
        assert(C_ActionBar.UsesActionText(172) == false)
        assert(C_ActionBar.GetActionText(172) == nil)
        assert(C_ActionBar.UsesActionText(173) == true)
        assert(C_ActionBar.GetActionText(173) == "MoveLabel")
        C_Spell.PickupSpell(853); PlaceAction(173)
        assert(GetActionInfo(173) == "spell")
        assert(C_ActionBar.UsesActionText(173) == false)
        assert(C_ActionBar.GetActionText(173) == nil)
        "#,
    )
    .unwrap();
}

#[test]
fn action_text_deletion_and_slot_reuse_do_not_restore_labels() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local id = CreateMacro("DeleteLabel", "icon", "/say hello")
        PickupMacro(id); PlaceAction(171)
        PickupMacro(id); PlaceAction(172)
        assert(C_ActionBar.UsesActionText(171) == true, "macro must qualify before deletion")
        DeleteMacro("DeleteLabel")
        for _, slot in ipairs({171, 172}) do
            assert(C_ActionBar.UsesActionText(slot) == false)
            assert(C_ActionBar.GetActionText(slot) == nil)
        end
        assert(CreateMacro("Replacement", "icon", "/say bye") == id)
        assert(C_ActionBar.UsesActionText(171) == false)
        assert(C_ActionBar.GetActionText(171) == nil)
        PickupMacro(id); PlaceAction(171)
        assert(C_ActionBar.GetActionText(171) == "Replacement")
        A_Admin.ClearActionSlot(171)
        assert(C_ActionBar.UsesActionText(171) == false)
        assert(C_ActionBar.GetActionText(171) == nil)
        "#,
    )
    .unwrap();
}

#[test]
fn action_text_requires_a_populated_macro_name() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local id = CreateMacro("Occupied", "icon", "/say hello")
        PickupMacro(id); PlaceAction(171)
        assert(C_ActionBar.GetActionText(171) == "Occupied", "occupied name must be returned")
        EditMacro(id, "", nil, nil)
        assert(C_ActionBar.UsesActionText(171) == false)
        assert(C_ActionBar.GetActionText(171) == nil)
        EditMacro(id, "Restored", nil, nil)
        assert(C_ActionBar.UsesActionText(171) == true)
        assert(C_ActionBar.GetActionText(171) == "Restored")
        "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-ptr"))]
#[test]
fn action_text_empty_spell_and_unplaceable_item_controls() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        assert(C_ActionBar.UsesActionText(171) == false)
        assert(type(C_ActionBar.UsesActionText(171)) == "boolean")
        assert(not issecretvalue(C_ActionBar.UsesActionText(171)))
        assert(C_ActionBar.GetActionText(171) == nil)
        assert(select("#", C_ActionBar.GetActionText(171)) == 1)
        C_Spell.PickupSpell(853); PlaceAction(171)
        assert(GetActionInfo(171) == "spell")
        assert(C_ActionBar.UsesActionText(171) == false)
        assert(C_ActionBar.GetActionText(171) == nil)
        -- The current model rejects item action placement: this is not a real item-slot fixture.
        A_Admin.SetMerchantItems({6948})
        PickupMerchantItem(1)
        assert(GetCursorInfo() == "merchant")
        PlaceAction(172)
        assert(GetActionInfo(172) == nil)
        assert(C_ActionBar.UsesActionText(172) == false)
        assert(C_ActionBar.GetActionText(172) == nil)
        "##,
    )
    .unwrap();
}

#[cfg(feature = "client-ptr")]
#[test]
fn action_text_empty_spell_controls() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        assert(C_ActionBar.UsesActionText(171) == false)
        assert(type(C_ActionBar.UsesActionText(171)) == "boolean")
        assert(not issecretvalue(C_ActionBar.UsesActionText(171)))
        assert(C_ActionBar.GetActionText(171) == nil)
        assert(select("#", C_ActionBar.GetActionText(171)) == 1)
        C_Spell.PickupSpell(853); PlaceAction(171)
        assert(GetActionInfo(171) == "spell")
        assert(C_ActionBar.UsesActionText(171) == false)
        assert(C_ActionBar.GetActionText(171) == nil)
        "##,
    )
    .unwrap();
}
