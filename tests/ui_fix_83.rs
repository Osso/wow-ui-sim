//! Audit retail-visible-ui-64 tooltip producers, driven through the original
//! Blizzard tooltip accessors and setters.
//!
//! - `C_TooltipInfo.GetWorldCursor` / `GetWorldLootObject` must miss (no
//!   values) while no world loot object is supplied, and must resolve the
//!   supplied record once one exists. Retail consumer:
//!   `Blizzard_GameTooltip/Mainline/GameTooltip.lua:978` (`SetWorldCursor`).
//! - `GetOwnedItemByID` must resolve equipped items as owned, not only bags.
//! - Unit-aura hovers for the stocked Mark of the Wild / Blessing of the
//!   Bronze buffs must not publish the generic resolver miss.
//! - `GetArtifactPowerByID` for powers whose rank spell has no catalogued
//!   name or description must not publish the generic description line.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use wow_ui_sim::lua_api::WowLuaEnv;

const WORLD_EMPTY: &str = r#"
    assert(select('#', C_TooltipInfo.GetWorldCursor()) == 0,
        'GetWorldCursor must return no values with no world loot object')
    assert(select('#', C_TooltipInfo.GetWorldLootObject('player')) == 0,
        'GetWorldLootObject must return no values with no world loot object')
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetWorldCursor(Enum.WorldCursorAnchorType.Cursor)
    assert(not GameTooltip:IsVisible(), 'world-cursor tooltip must hide with no object')
"#;

const WORLD_SUPPLIED: &str = r#"
    assert(C_WorldLootObject.IsWorldLootObject('player'),
        'supplied record must be visible to the world-loot queries')
    local info = C_WorldLootObject.GetWorldLootObjectInfo('player')
    assert(info and info.inventoryType == 13, 'supplied inventory type')
    local cursor = C_TooltipInfo.GetWorldCursor()
    assert(cursor and cursor.type == Enum.TooltipDataType.Spell,
        'GetWorldCursor must resolve the supplied record')
    assert(cursor.worldLootObjectGUID == 'GameObject-ui-fix-83',
        'cursor GUID must be the supplied record GUID')
    assert(cursor.worldLootObjectInventoryType == 13,
        'cursor inventory type must come from the supplied record')
    local loot = C_TooltipInfo.GetWorldLootObject('player')
    assert(loot and loot.type == Enum.TooltipDataType.Spell,
        'GetWorldLootObject must resolve the supplied record')
    assert(loot.worldLootObjectGUID == 'GameObject-ui-fix-83',
        'loot GUID must be the supplied record GUID')
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetWorldLootObject('player')
    assert(GameTooltip:IsVisible(), 'world-loot tooltip must show for a supplied object')
    local data = GameTooltip:GetPrimaryTooltipData()
    assert(data and data.type == Enum.TooltipDataType.Spell
        and data.worldLootObjectGUID == 'GameObject-ui-fix-83',
        'world-loot data must publish the supplied GUID')
"#;

#[test]
fn ui_fix_83_world_cursor_misses_without_supplied_object() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(WORLD_EMPTY).unwrap();
}

#[test]
fn ui_fix_83_world_loot_resolves_supplied_object() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.supply_world_loot_object(
        "GameObject-ui-fix-83",
        wow_ui_sim::c_api::world_loot_object::WorldLootObject {
            unit_token: "player".into(),
            inventory_type: 13,
            at_max_quality: false,
            is_upgrade: false,
            distance_squared: 4.0,
            in_range: true,
        },
    )
    .unwrap();
    env.exec(WORLD_SUPPLIED).unwrap();
}

const OWNED_EQUIPPED: &str = r#"
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetOwnedItemByID(221125)
    assert(GameTooltip:IsVisible(), 'equipped owned item must show its tooltip')
    local data = GameTooltip:GetPrimaryTooltipData()
    assert(data and #data.lines >= 2, 'equipped owned tooltip must publish lines')
    assert(data.lines[1].leftText ~= nil and data.lines[1].leftText ~= '',
        'equipped owned name line')
    local by_id = C_TooltipInfo.GetOwnedItemByID(221125)
    assert(by_id and #by_id.lines >= 2, 'getter must resolve the equipped item')
    local missing = C_TooltipInfo.GetOwnedItemByID(25)
    assert(missing and #missing.lines == 0, 'unowned item must stay empty')
"#;

#[test]
fn ui_fix_83_owned_item_by_id_resolves_equipped_item() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.EquipItem(1, 221125)
        assert(C_Item.GetItemCount(221125) >= 1, 'equipped item must be counted as owned')
        "#,
    )
    .unwrap();
    env.exec(OWNED_EQUIPPED).unwrap();
}

const AURA_HOVER: &str = r#"
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetUnitAura('player', INDEX, 'HELPFUL')
    assert(GameTooltip:IsVisible(), 'aura tooltip must show')
    local data = GameTooltip:GetPrimaryTooltipData()
    assert(data and #data.lines >= 1, 'aura lines must publish')
    local line = data.lines[2]
    return line and line.leftText or ''
"#;

#[test]
fn ui_fix_83_stocked_buff_hovers_omit_generic_description() {
    let env = tooltip_full_env_helpers::setup_full_env();
    let mut buffs = wow_ui_sim::lua_api::game_data::default_player_buffs();
    buffs.retain(|aura| aura.spell_id == 1126 || aura.spell_id == 381748);
    assert_eq!(buffs.len(), 2, "both stocked buffs must seed");
    for aura in &mut buffs {
        aura.aura_instance_id = aura.spell_id;
    }
    env.state().borrow_mut().player.buffs = buffs;
    for index in [1_i32, 2] {
        let text: String = env
            .eval(&AURA_HOVER.replace("INDEX", &index.to_string()))
            .unwrap();
        assert_ne!(text, "No description available.", "index {index}");
    }
}

const ARTIFACT_NO_GENERIC: &str = r#"
    local function dump(data)
        local parts = {}
        for index, line in ipairs(data.lines) do
            parts[index] = ('%d|%s'):format(index, tostring(line.leftText))
        end
        return table.concat(parts, ' ')
    end
    local function check(power_id)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetArtifactPowerByID(power_id)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data and data.lines, 'artifact data missing for power ' .. power_id)
        for _, line in ipairs(data.lines) do
            assert(line.leftText ~= 'No description available.',
                'generic line for power ' .. power_id .. ': ' .. dump(data))
        end
        return data
    end
    local one = check(1)
    local two = check(2)
    assert(#one.lines >= 1, 'power 1 must still publish its rank row: ' .. dump(one))
    assert(#two.lines >= 1, 'power 2 must still publish its rank row: ' .. dump(two))
    assert(select('#', C_TooltipInfo.GetArtifactPowerByID(999999)) == 0,
        'unknown power must stay a miss')
"#;

#[test]
fn ui_fix_83_artifact_power_omits_generic_description_without_spell_rows() {
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    env.exec(ARTIFACT_NO_GENERIC).unwrap();
}
