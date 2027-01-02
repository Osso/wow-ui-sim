use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::TargetInfo;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn tooltip_spell_identity_survives_missing_local_metadata() {
    let env = env();
    env.publish_tooltip_getters_for_tests();
    env.state().borrow_mut().action_bars.insert(5, 999999999);
    // Clean room answer 238: no value on Retail, PTR and Forever.
    let unknown_spell_has_data = ACTIVE.is_classic();
    env.exec(&format!(
        "UNKNOWN_SPELL_HAS_DATA = {unknown_spell_has_data}"
    ))
    .unwrap();
    env.exec(
        r#"
        for _, id in ipairs({999999999, 19750}) do
            local getters = {
                C_TooltipInfo.GetHyperlink("|Hspell:" .. id .. "|h[Spell]|h"),
                C_TooltipInfo.GetMountBySpellID(id),
            }
            for _, data in ipairs(getters) do
                assert(data.type == Enum.TooltipDataType.Spell, "wrong tooltip type for spell " .. id)
                assert(data.id == id, "spell tooltip lost supplied identity " .. id)
            end
        end
        assert(C_TooltipInfo.GetSpellByID(19750).id == 19750)
        if UNKNOWN_SPELL_HAS_DATA then
            assert(C_TooltipInfo.GetSpellByID(999999999).id == 999999999)
        else
            assert(select('#', C_TooltipInfo.GetSpellByID(999999999)) == 0)
        end
        local action = C_TooltipInfo.GetAction(5)
        assert(action.id == 999999999, "action tooltip lost spell identity")
        -- R81 Q3: unsupported binding rows are omitted, even without catalog metadata.
        for _, line in ipairs(action.lines) do
            assert(not line.leftText:find('Key bound') and line.leftText ~= 'Not bound')
        end
        assert(C_TooltipInfo.GetAction(999) == nil)
        "#,
    )
    .expect("supplied spell identity must not depend on local spell metadata");
}

#[test]
fn hyperlink_unit_guids_do_not_invent_lookup_rows() {
    let env = env();
    env.publish_tooltip_getters_for_tests();
    let target_guid = "Creature-0-0-0-0-12345-0000000000";
    {
        let mut sim = env.state().borrow_mut();
        sim.player.name = "Uther".into();
        sim.current_target = Some(TargetInfo {
            unit_id: "target".into(),
            name: "Quilboar".into(),
            guid: target_guid.into(),
            level: 10,
            creature_type: "Humanoid".into(),
            race_index: None,
            class_index: 1,
            health: 100,
            health_max: 100,
            power: 0,
            power_max: 0,
            power_type: 0,
            power_type_name: "MANA".into(),
            is_player: false,
            is_enemy: true,
            classification: "normal".into(),
            reaction: 2,
            has_vehicle_ui: false,
            interaction: Default::default(),
        });
    }
    env.exec(
        r#"
        -- R82 Q2 UNKNOWN: GUID acceptance and native object lookup are not established.
        -- Approved by main: remove guessed rows, without asserting native miss shape.
        for _, guid in ipairs({'Player-1-00000001', 'Creature-0-0-0-0-12345-0000000000'}) do
            local data = C_TooltipInfo.GetHyperlink('unit:' .. guid)
            assert(not (type(data) == 'table' and data.lines and #data.lines > 0))
        end
        "#,
    )
    .expect("unit hyperlinks must not fabricate UNKNOWN object lookup rows");
}

#[test]
fn missing_unit_hyperlink_does_not_invent_rows_on_retry() {
    let env = env();
    env.publish_tooltip_getters_for_tests();
    env.exec(
        r#"
        -- R82 Q2 UNKNOWN object lookup; native miss arity/shape is not asserted.
        -- Approved by main: preserve only the no-fabricated-data retry boundary.
        local guid = "Creature-0-0-0-0-98765-0000000000"
        for _ = 1, 2 do
            local data = C_TooltipInfo.GetHyperlink("unit:" .. guid)
            assert(not (type(data) == 'table' and data.lines and #data.lines > 0))
        end
        "#,
    )
    .expect("missing GUID must not fabricate a tooltip on retry");
}

#[test]
fn hyperlink_unmodelled_links_do_not_invent_rows_or_change_item_spell() {
    let env = env();
    env.publish_tooltip_getters_for_tests();
    env.exec(
        r#"
        -- R82 Q1/Q2 UNKNOWN: malformed cases and native miss shape remain unmodelled.
        -- Approved by main: retain no-fabricated-data preservation and the controls.
        for _, link in ipairs({"unit:", "unit:not-a-guid", "unit:Creature-0-0-0-0-12-0000000000-extra", "quest:42", "|Hfoo:1|h[foo]|h", "|Hitem:bad|h[x]|h"}) do
            local data = C_TooltipInfo.GetHyperlink(link)
            assert(not (type(data) == 'table' and data.lines and #data.lines > 0), link)
        end
        local item = C_TooltipInfo.GetHyperlink("|Hitem:6948|h[Hearthstone]|h")
        assert(item.type == Enum.TooltipDataType.Item and item.lines[1].leftText == "Hearthstone")
        local spell = C_TooltipInfo.GetHyperlink("|Hspell:19750|h[Flash of Light]|h")
        assert(spell.type == Enum.TooltipDataType.Spell and spell.lines[1].leftText == "Flash of Light")
        "#,
    )
    .expect("hyperlink presence and item/spell payloads follow the modeled source");
}

#[test]
fn tooltip_item_and_toy_payloads_retain_modeled_identity() {
    let env = env();
    env.publish_tooltip_getters_for_tests();
    env.exec(
        r#"
        local item = C_TooltipInfo.GetItemByID(6948)
        assert(item.id == 6948 and item.lines[1].leftText == "Hearthstone")
        local itemByLink = C_TooltipInfo.GetHyperlink("|Hitem:6948|h[Hearthstone]|h")
        assert(itemByLink.id == 6948)
        local toy = C_TooltipInfo.GetToyByItemID(18660)
        assert(toy.id == 18660 and toy.lines[1].leftText == "World Enlarger")
        local mount = C_TooltipInfo.GetMountBySpellID(458)
        assert(mount.id == 458 and mount.lines[1].leftText == "Brown Horse")
        "#,
    )
    .expect("identified item, toy and mount payloads retain their modeled identity");
}

#[test]
#[cfg(not(modern_retail_api))]
fn c_tooltip_info_item_source_aliases_delegate_to_existing_paths() {
    let env = env();
    env.publish_tooltip_getters_for_tests();
    let result: String = env
        .eval(
            r#"
            local baseline = C_TooltipInfo.GetItemByID(6948)
            local bagItem = C_TooltipInfo.GetBagItem(0, 1)
            local viaBagLocation = C_TooltipInfo.GetItem({ bagID = 0, slotIndex = 1 })
            local viaItemId = C_TooltipInfo.GetItem(6948)
            local viaItemLink = C_TooltipInfo.GetTooltipDataForItem("item:6948")

            local equipped = C_TooltipInfo.GetInventoryItem("player", 16)
            local viaEquipmentLocation = C_TooltipInfo.GetItem({ equipmentSlotIndex = 16 })

            local spellBaseline = C_TooltipInfo.GetSpellByID(19750)
            local spellByLink = C_TooltipInfo.GetSpell(C_Spell.GetSpellLink(19750))

            if bagItem.lines[1].leftText ~= baseline.lines[1].leftText then
                return "bag_item_should_match_item_by_id"
            end
            if viaBagLocation.lines[1].leftText ~= baseline.lines[1].leftText then
                return "item_location_should_match_bag_item"
            end
            if viaItemId.lines[1].leftText ~= baseline.lines[1].leftText then
                return "numeric_item_should_match_item_by_id"
            end
            if viaItemLink.lines[1].leftText ~= baseline.lines[1].leftText then
                return "tooltip_data_for_item_should_match_item_by_id"
            end
            if viaEquipmentLocation.lines[1].leftText ~= equipped.lines[1].leftText then
                return "equipment_location_should_match_inventory_item"
            end
            if spellByLink.lines[1].leftText ~= spellBaseline.lines[1].leftText then
                return "spell_alias_should_match_spell_by_id"
            end

            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(
        result, "ok",
        "Tooltip item/spell source aliases should reuse the existing item and spell tooltip paths"
    );
}
