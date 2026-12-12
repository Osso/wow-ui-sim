//! Audit retail-visible-ui-64 tooltip producers, driven through the original
//! Blizzard tooltip accessors and setters.
//!
//! - `C_TooltipInfo.GetWorldCursor` / `GetWorldLootObject` must miss (no
//!   values) while no world loot object is supplied, and must resolve the
//!   supplied record (its GUID/inventory type, its spell lines) once one
//!   exists. Retail consumer:
//!   `Blizzard_GameTooltip/Mainline/GameTooltip.lua:978` (`SetWorldCursor`).
//! - `GetOwnedItemByID` must resolve equipped items as owned, not only bags.
//! - Unit-aura hovers for Mark of the Wild (1126) and Blessing of the
//!   Bronze (381748) must not publish the generic resolver miss. Their
//!   native aura strings are UNKNOWN (no Spell/SpellEffect/Description
//!   rows in the pinned exports; R88h280), so the second line is omitted
//!   while catalogued controls (Arcane Intellect 1459) keep their text.
//!   Both routes (index and instance-ID) are checked on every input.
//! - `GetArtifactPowerByID` for powers 1/2 (rank spells 179497/166305 with
//!   no catalogued name/description rows) must preserve the spec rank row
//!   and blank spacer but omit the generic description line.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use wow_ui_sim::c_api::world_loot_object::WorldLootObject;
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
    assert(cursor.id == SPELL_ID, 'cursor id must be the supplied spell id')
    assert(cursor.lines and cursor.lines[1].leftText == SPELL_NAME,
        'cursor name line must be the supplied spell name')
    local loot = C_TooltipInfo.GetWorldLootObject('player')
    assert(loot and loot.id == SPELL_ID and loot.lines[1].leftText == SPELL_NAME,
        'loot tooltip must resolve the supplied spell')
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetWorldLootObject('player')
    assert(GameTooltip:IsVisible(), 'world-loot tooltip must show for a supplied object')
    local data = GameTooltip:GetPrimaryTooltipData()
    assert(data and data.worldLootObjectGUID == 'GameObject-ui-fix-83',
        'world-loot data must publish the supplied GUID')
"#;

fn supply_loot(env: &WowLuaEnv, guid: &str, spell_id: u32) {
    env.supply_world_loot_object(
        guid,
        WorldLootObject {
            unit_token: "player".into(),
            inventory_type: 13,
            at_max_quality: false,
            is_upgrade: false,
            distance_squared: 4.0,
            in_range: true,
            spell_id: Some(spell_id),
            item_id: None,
        },
    )
    .unwrap();
}

#[test]
fn ui_fix_83_world_cursor_misses_without_supplied_object() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(WORLD_EMPTY).unwrap();
}

#[test]
fn ui_fix_83_world_loot_resolves_supplied_spell_a() {
    let env = tooltip_full_env_helpers::setup_full_env();
    supply_loot(&env, "GameObject-ui-fix-83", 19750);
    let lua = WORLD_SUPPLIED
        .replace("SPELL_ID", "19750")
        .replace("SPELL_NAME", "'Flash of Light'");
    env.exec(&lua).unwrap();
}

#[test]
fn ui_fix_83_world_loot_resolves_supplied_spell_b() {
    let env = tooltip_full_env_helpers::setup_full_env();
    supply_loot(&env, "GameObject-ui-fix-83", 82326);
    let lua = WORLD_SUPPLIED
        .replace("SPELL_ID", "82326")
        .replace("SPELL_NAME", "'Holy Light'");
    env.exec(&lua).unwrap();
}

const OWNED_EQUIPPED: &str = r#"
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetOwnedItemByID(ITEM_ID)
    assert(GameTooltip:IsVisible(), 'equipped owned item must show its tooltip')
    local owned = GameTooltip:GetPrimaryTooltipData()
    assert(owned and #owned.lines >= 2, 'equipped owned tooltip must publish lines')
    assert(owned.lines[1].leftText == ITEM_NAME, 'equipped owned name line')
    local by_id = C_TooltipInfo.GetOwnedItemByID(ITEM_ID)
    assert(by_id and by_id.lines[1].leftText == ITEM_NAME,
        'getter must resolve the equipped item name')
    GameTooltip:SetInventoryItem('player', SLOT)
    local worn = GameTooltip:GetPrimaryTooltipData()
    assert(worn and worn.lines[1].leftText == ITEM_NAME,
        'inventory route must show the same equipped name')
    local missing = C_TooltipInfo.GetOwnedItemByID(25)
    assert(missing and #missing.lines == 0, 'unowned item must stay empty')
"#;

#[test]
fn ui_fix_83_owned_item_by_id_resolves_equipped_helm() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.EquipItem(1, 221125)
        assert(C_Item.GetItemCount(221125) >= 1, 'equipped item must count as owned')
        "#,
    )
    .unwrap();
    let lua = OWNED_EQUIPPED
        .replace("ITEM_ID", "221125")
        .replace("SLOT", "1")
        .replace("ITEM_NAME", "'Helm of the Righteous Crusade'");
    env.exec(&lua).unwrap();
}

#[test]
fn ui_fix_83_owned_item_by_id_resolves_equipped_weapon() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.EquipItem(16, 229181)
        assert(C_Item.GetItemCount(229181) >= 1, 'equipped item must count as owned')
        "#,
    )
    .unwrap();
    let lua = OWNED_EQUIPPED
        .replace("ITEM_ID", "229181")
        .replace("SLOT", "16")
        .replace("ITEM_NAME", "'Ordained Forge Maul'");
    env.exec(&lua).unwrap();
}

const AURA_FIND: &str = r#"
    for index = 1, 40 do
        local aura = C_UnitAuras.GetAuraDataByIndex('player', index, 'HELPFUL')
        if aura and aura.spellId == SPELL_ID then
            return index, aura.auraInstanceID
        end
    end
    return nil
"#;

const AURA_INDEX_HOVER: &str = r#"
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetUnitAura('player', INDEX, 'HELPFUL')
    assert(GameTooltip:IsVisible(), 'aura tooltip must show')
    local data = GameTooltip:GetPrimaryTooltipData()
    assert(data and data.lines and data.lines[1].leftText == AURA_NAME, 'aura name line')
    local line = data.lines[2]
    return line and line.leftText or ''
"#;

const AURA_INSTANCE_HOVER: &str = r#"
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetUnitAuraByAuraInstanceID('player', INSTANCE)
    assert(GameTooltip:IsVisible(), 'aura tooltip must show')
    local data = GameTooltip:GetPrimaryTooltipData()
    assert(data and data.lines and data.lines[1].leftText == AURA_NAME, 'aura name line')
    local line = data.lines[2]
    return line and line.leftText or ''
"#;

fn find_aura(env: &WowLuaEnv, spell_id: i32) -> (i32, i32) {
    let lua = AURA_FIND.replace("SPELL_ID", &spell_id.to_string());
    let found: Option<(i32, i32)> = env.eval(&lua).unwrap();
    found.unwrap_or_else(|| panic!("loaded profile must stock spell {spell_id}"))
}

fn check_aura(env: &WowLuaEnv, spell_id: i32, name: &str, text: &str) {
    let (index, instance) = find_aura(env, spell_id);
    assert_eq!(
        aura_second_line(env, index, None, name),
        text,
        "{name} index route"
    );
    assert_eq!(
        aura_second_line(env, index, Some(instance), name),
        text,
        "{name} instance route"
    );
}

fn aura_second_line(env: &WowLuaEnv, index: i32, instance: Option<i32>, name: &str) -> String {
    let lua = match instance {
        Some(id) => AURA_INSTANCE_HOVER
            .replace("INSTANCE", &id.to_string())
            .replace("AURA_NAME", &format!("'{name}'")),
        None => AURA_INDEX_HOVER
            .replace("INDEX", &index.to_string())
            .replace("AURA_NAME", &format!("'{name}'")),
    };
    env.eval(&lua).unwrap()
}

fn check_aura_omitted(env: &WowLuaEnv, spell_id: i32, name: &str) {
    let (index, instance) = find_aura(env, spell_id);
    let routes = [
        aura_second_line(env, index, None, name),
        aura_second_line(env, index, Some(instance), name),
    ];
    for via in routes {
        assert_ne!(
            via, "No description available.",
            "{name} must omit the generic line"
        );
    }
}

#[test]
fn ui_fix_83_stocked_buff_hovers_omit_generic_description() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(
        r#"
        A_Admin.ClearBuffs()
        A_Admin.AddBuff(1459, 'Arcane Intellect', 135932, 3600, 0)
        A_Admin.AddBuff(1126, 'Mark of the Wild', 136078, 3600, 0)
        A_Admin.AddBuff(381748, 'Blessing of the Bronze', 4622449, 3600, 0)
        "#,
    )
    .unwrap();
    check_aura(&env, 1459, "Arcane Intellect", "Intellect increased by 3%.");
    check_aura_omitted(&env, 1126, "Mark of the Wild");
    check_aura_omitted(&env, 381748, "Blessing of the Bronze");
}

const ARTIFACT_ROWS: &str = r#"
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetArtifactPowerByID(POWER_ID)
    local data = GameTooltip:GetPrimaryTooltipData()
    assert(data and data.lines, 'artifact data missing')
    assert(#data.lines == 2, 'unmodelled spell rows must publish rank plus spacer only')
    assert(data.lines[1].leftText == RANK_TEXT, 'rank row must be preserved')
    assert(data.lines[2].type == 1 and data.lines[2].leftText == ' ',
        'blank spacer must be preserved')
    assert(select('#', C_TooltipInfo.GetArtifactPowerByID(999999)) == 0,
        'unknown power must stay a miss')
"#;

#[test]
fn ui_fix_83_artifact_power_preserves_rank_rows_without_generic_text() {
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    let one = ARTIFACT_ROWS
        .replace("POWER_ID", "1")
        .replace("RANK_TEXT", "TOOLTIP_TALENT_RANK:format(0, 0)");
    env.exec(&one).unwrap();
    let two = ARTIFACT_ROWS
        .replace("POWER_ID", "2")
        .replace("RANK_TEXT", "TOOLTIP_TALENT_RANK:format(0, 1)");
    env.exec(&two).unwrap();
}
