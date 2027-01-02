use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::WowLuaEnv;

/// `item_level_row_ok(tooltip, item)`: the second row has the item level, and `BINDING_ROW` is the
/// row behind it. Era and Anniversary have no such row, and Wrath only with the CVar `showItemLevel`.
pub(super) fn install_item_level_check(env: &WowLuaEnv) {
    let has_row = !matches!(
        ACTIVE,
        ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::Wrath
    );
    env.exec(&format!(
        r#"
        BINDING_ROW = {has_row} and 3 or 2
        function item_level_row_ok(tooltip, item)
            local row = tooltip.lines[2]
            local is_level = row ~= nil and row.type == Enum.TooltipDataLineType.ItemLevel
            if not {has_row} then return not is_level end
            return is_level and row.leftText == "Item Level " .. select(4, C_Item.GetItemInfo(item))
        end
        "#
    ))
    .unwrap();
}

pub(super) fn fortitude_aura() -> crate::lua_api::game_data::AuraInfo {
    crate::lua_api::game_data::AuraInfo {
        name: "Power Word: Fortitude".to_string(),
        spell_id: 21562,
        icon: crate::lua_api::game_data::AuraIcon::FileId(135987),
        duration: 3600.0,
        expiration_time: 3600.0,
        applications: 0,
        source_unit: "player".to_string(),
        is_helpful: true,
        is_raid: true,
        is_nameplate_only: false,
        is_stealable: false,
        can_apply_aura: true,
        is_from_player_or_player_pet: true,
        dispel_type: None,
        aura_instance_id: 1,
    }
}

pub(super) fn lady_liadrin_target() -> sim_input::TargetInfo {
    sim_input::TargetInfo {
        unit_id: "target".to_string(),
        name: "Lady Liadrin".to_string(),
        class_index: 2,
        level: 80,
        health: 100_000,
        health_max: 100_000,
        power: 50_000,
        power_max: 100_000,
        power_type: 0,
        power_type_name: "MANA".to_string(),
        is_player: true,
        is_enemy: false,
        guid: "Player-0000-0000BEEF".to_string(),
        classification: "normal".to_string(),
        creature_type: "Blood Elf".to_string(),
        race_index: Some(8),
        reaction: 5,
        has_vehicle_ui: false,
        interaction: Default::default(),
    }
}

pub(super) fn seed_c_tooltip_info_test_state(env: &WowLuaEnv) {
    {
        let mut state = env.state().borrow_mut();
        state.player.buffs = vec![fortitude_aura()];
        state.current_target = Some(lady_liadrin_target());
    }
    env.supply_world_loot_object(
        "WorldLootObject-0000-0000C0DE",
        crate::c_api::world_loot_object::WorldLootObject {
            unit_token: "player".into(),
            inventory_type: 13,
            at_max_quality: false,
            is_upgrade: false,
            distance_squared: 4.0,
            in_range: true,
            spell_id: Some(19750),
            item_id: None,
            under_cursor: true,
        },
    )
    .unwrap();
}

pub(super) fn assert_item_tooltip_has_name_level_and_slot(
    env: &WowLuaEnv,
    tooltip_expr: &str,
    (item_id, expected_name, expected_slot): (u32, &str, &str),
    message: &str,
) {
    install_item_level_check(env);
    let has_real_tooltip: bool = env
        .eval(&format!(
            r#"
            local tooltip = {tooltip_expr}
            if not tooltip or tooltip.type ~= Enum.TooltipDataType.Item or not tooltip.lines then
                return false
            end

            local nameLine = tooltip.lines[1]
            local equipSlotLine
            for _, line in ipairs(tooltip.lines) do
                if line.type == Enum.TooltipDataLineType.EquipSlot then equipSlotLine = line end
            end

            return nameLine
                and nameLine.type == Enum.TooltipDataLineType.ItemName
                and nameLine.leftText == "{expected_name}"
                and item_level_row_ok(tooltip, {item_id})
                and equipSlotLine
                and equipSlotLine.leftText == "{expected_slot}"
            "#,
        ))
        .unwrap();
    assert!(has_real_tooltip, "{message}");
}

const TOOLTIP_DATA_SHAPE_LUA: &str = r#"
    local function colorShapeOk(color)
        return color == nil or (type(color) == "table" and type(color.r) == "number")
    end

    local function lineShapeOk(line)
        return type(line) == "table"
            and type(line.type) == "number"
            and (line.leftText == nil or type(line.leftText) == "string")
            and colorShapeOk(line.leftColor)
            and (line.wrapText == nil or type(line.wrapText) == "boolean")
            and (line.rightText == nil or type(line.rightText) == "string")
            and colorShapeOk(line.rightColor)
            and (line.leftOffset == nil or type(line.leftOffset) == "number")
    end

    local function tooltipShapeOk(tooltip, expectedType, allowEmpty)
        if type(tooltip) ~= "table" or tooltip.type ~= expectedType or type(tooltip.lines) ~= "table" then
            return false
        end

        local lineCount = 0
        for index, line in ipairs(tooltip.lines) do
            lineCount = index
            if not lineShapeOk(line) then
                return false
            end
        end

        return allowEmpty and lineCount == 0 or lineCount > 0
    end

    local function traitEntryShapeOk()
        for _, nodeID in ipairs(C_Traits.GetTreeNodes(__TREE_ID__)) do
            local nodeInfo = C_Traits.GetNodeInfo(1, nodeID)
            local entryID = nodeInfo and nodeInfo.entryIDs and nodeInfo.entryIDs[1]
            if entryID then
                return tooltipShapeOk(C_TooltipInfo.GetTraitEntry(entryID, 1), Enum.TooltipDataType.Spell, false)
            end
        end
        return false
    end

    local checks = {
        not __HAS_TRAIT_ENTRY__ or traitEntryShapeOk(),
        tooltipShapeOk(C_TooltipInfo.GetAction(1), Enum.TooltipDataType.Spell, false),
        tooltipShapeOk(C_TooltipInfo.GetItemByID(2852), Enum.TooltipDataType.Item, false),
        tooltipShapeOk(C_TooltipInfo.GetItemByGUID(C_Item.GetItemGUID({ bagID = 0, slotIndex = 1 })), Enum.TooltipDataType.Item, false),
        tooltipShapeOk(C_TooltipInfo.GetOwnedItemByID(6948), Enum.TooltipDataType.Item, false),
        tooltipShapeOk(C_TooltipInfo.GetRecipeResultItem(2662, {}, nil, nil, nil), Enum.TooltipDataType.Item, false),
        tooltipShapeOk(C_TooltipInfo.GetRecipeResultItemForOrder(2662, {}, 1, nil, nil), Enum.TooltipDataType.Item, false),
        tooltipShapeOk(C_TooltipInfo.GetMinimapMouseover(), Enum.TooltipDataType.MinimapMouseover, false),
        tooltipShapeOk((function()
            C_ItemUpgrade.SetItemUpgradeFromLocation({ bagID = 0, slotIndex = 1 })
            return C_TooltipInfo.GetUpgradeItem()
        end)(), Enum.TooltipDataType.Item, false),
        tooltipShapeOk(C_TooltipInfo.GetInventoryItem("player", __WORN_SLOT__), Enum.TooltipDataType.Item, false),
        tooltipShapeOk(C_TooltipInfo.GetSpellBookItem(1, Enum.SpellBookSpellBank.Player), Enum.TooltipDataType.Spell, false),
        tooltipShapeOk(C_TooltipInfo.GetSpellByID(19750), Enum.TooltipDataType.Spell, false),
        tooltipShapeOk(C_TooltipInfo.GetUnitBuff("player", 1, "HELPFUL"), Enum.TooltipDataType.UnitAura, false),
        tooltipShapeOk(C_TooltipInfo.GetUnitBuffByAuraInstanceID("player", 1, "HELPFUL"), Enum.TooltipDataType.UnitAura, false),
        tooltipShapeOk(C_TooltipInfo.GetUnitDebuff("player", 1, "HARMFUL"), Enum.TooltipDataType.UnitAura, true),
        tooltipShapeOk(C_TooltipInfo.GetUnitDebuffByAuraInstanceID("player", 1, "HARMFUL"), Enum.TooltipDataType.UnitAura, true),
        tooltipShapeOk(C_TooltipInfo.GetUnitAura("player", 1, "HELPFUL"), Enum.TooltipDataType.UnitAura, false),
        tooltipShapeOk(C_TooltipInfo.GetUnitAuraByAuraInstanceID("player", 1), Enum.TooltipDataType.UnitAura, false),
        tooltipShapeOk(C_TooltipInfo.GetHyperlink("|cff0070dd|Hitem:2852:0:0:0:0:0:0:0:0:0|h[Copper Chain Pants]|h|r"), Enum.TooltipDataType.Item, false),
        tooltipShapeOk(C_TooltipInfo.GetHyperlink(C_Spell.GetSpellLink(19750)), Enum.TooltipDataType.Spell, false),
        tooltipShapeOk(C_TooltipInfo.GetWorldCursor(), Enum.TooltipDataType.Spell, false),
        tooltipShapeOk(C_TooltipInfo.GetWorldLootObject("player"), Enum.TooltipDataType.Spell, false),
        tooltipShapeOk(C_TooltipInfo.GetUnit("player"), Enum.TooltipDataType.Unit, false),
    }

    local failed = {}
    for index, check in ipairs(checks) do
        if not check then
            failed[#failed + 1] = index
        end
    end
    return table.concat(failed, " ")
"#;

/// The numbers of the checks that fail.
pub(super) fn failed_tooltip_shape_checks(env: &WowLuaEnv) -> String {
    // The Forever start character wears no head item.
    let (tree_id, worn_slot) = if cfg!(feature = "client-wowforever") {
        ("1100", "5")
    } else {
        ("790", "1")
    };
    // Era and Anniversary do not have `C_TooltipInfo.GetTraitEntry`, and Wrath has no trait tree.
    let has_trait_entry = !cfg!(any(vanilla_client_api, feature = "client-wrath"));
    let checks = TOOLTIP_DATA_SHAPE_LUA
        .replace("__HAS_TRAIT_ENTRY__", &has_trait_entry.to_string())
        .replace("__TREE_ID__", tree_id)
        .replace("__WORN_SLOT__", worn_slot);
    env.eval(&checks).unwrap()
}
