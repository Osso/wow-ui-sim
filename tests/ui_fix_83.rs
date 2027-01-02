//! Audit retail-visible-ui-64 tooltip producers, driven through the original
//! Blizzard tooltip accessors and setters. All Lua is exec-only asserts.
//!
//! - `C_TooltipInfo.GetWorldCursor` / `GetWorldLootObject` must return no
//!   values (the shared unknown-getter miss) with nothing supplied, with an
//!   unselected record, and with a supplied record that has no tooltip
//!   identity. A selected record publishes its own spell/item lines, GUID
//!   and inventory type. Retail consumer:
//!   `Blizzard_GameTooltip/Mainline/GameTooltip.lua:978` (`SetWorldCursor`);
//!   native miss shape UNKNOWN (R88h280 Q1), no-values is the simulator miss.
//! - `GetOwnedItemByID` resolves bag and equipped copies; per R88h280 Q2 a
//!   known catalog item publishes its bare tooltip even when unequipped and
//!   unbagged, while an unknown catalog ID stays an empty miss.
//! - Unit-aura hovers publish catalogued aura texts on both routes:
//!   1459 Intellect (control) and, on Retail, 1126/381748 per R88h280 Q3
//!   (70391 rows, transfer to 70783 INFERRED). Forever keeps its own path.
//! - `GetArtifactPowerByID` powers 1/2 preserve the spec rank row + blank
//!   spacer (`Rank 0/0`, `Rank 0/1`) with no generic description line
//!   (their rank spells 179497/166305 have no catalogued rows); modelled
//!   power 41 keeps name + rank + spacer + description.
//! - Retail target debuff 113746: name 'Mystic Touch' and aura
//!   line 2 'Physical damage taken increased by 5%.' (70391 catalog row,
//!   transfer INFERRED) on both `SetUnitDebuff` routes; the cast spell
//!   name/description must not substitute for the fixture aura.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use wow_ui_sim::c_api::world_loot_object::WorldLootObject;
use wow_ui_sim::lua_api::WowLuaEnv;

const WORLD_EMPTY: &str = r#"
    assert(select('#', C_TooltipInfo.GetWorldCursor()) == 0,
        'GetWorldCursor must return no values with no supplied object')
    assert(select('#', C_TooltipInfo.GetWorldLootObject('player')) == 0,
        'GetWorldLootObject must return no values with no supplied object')
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetWorldCursor(Enum.WorldCursorAnchorType.Cursor)
    assert(not GameTooltip:IsVisible(), 'world-cursor tooltip must hide with no object')
"#;

#[test]
fn ui_fix_83_world_cursor_misses_without_supplied_object() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(WORLD_EMPTY).unwrap();
}

fn supply_loot(
    env: &WowLuaEnv,
    guid: &str,
    spell_id: Option<u32>,
    item_id: Option<u32>,
    cursor: bool,
) {
    env.supply_world_loot_object(
        guid,
        WorldLootObject {
            unit_token: "player".into(),
            inventory_type: 13,
            at_max_quality: false,
            is_upgrade: false,
            distance_squared: 4.0,
            in_range: true,
            spell_id,
            item_id,
            under_cursor: cursor,
        },
    )
    .unwrap();
}

const WORLD_SPELL: &str = r#"
    assert(C_WorldLootObject.IsWorldLootObject('player'),
        'supplied record must be visible to the world-loot queries')
    local cursor = C_TooltipInfo.GetWorldCursor()
    assert(cursor and cursor.type == Enum.TooltipDataType.Spell,
        'GetWorldCursor must resolve the selected record')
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

#[test]
fn ui_fix_83_world_loot_resolves_selected_spell_a() {
    let env = tooltip_full_env_helpers::setup_full_env();
    supply_loot(&env, "GameObject-ui-fix-83", Some(19750), None, true);
    let lua = WORLD_SPELL
        .replace("SPELL_ID", "19750")
        .replace("SPELL_NAME", "'Flash of Light'");
    env.exec(&lua).unwrap();
}

/// Holy Light. Forever has no name for the Retail spell.
const HOLY_LIGHT: u32 = if cfg!(feature = "client-wowforever") {
    635
} else {
    82326
};

#[test]
fn ui_fix_83_world_loot_resolves_selected_spell_b() {
    let env = tooltip_full_env_helpers::setup_full_env();
    supply_loot(&env, "GameObject-ui-fix-83", Some(HOLY_LIGHT), None, true);
    let lua = WORLD_SPELL
        .replace("SPELL_ID", &HOLY_LIGHT.to_string())
        .replace("SPELL_NAME", "'Holy Light'");
    env.exec(&lua).unwrap();
}

const WORLD_ITEM: &str = r#"
    local cursor = C_TooltipInfo.GetWorldCursor()
    assert(cursor and cursor.type == Enum.TooltipDataType.Item,
        'GetWorldCursor must resolve the selected item record')
    assert(cursor.id == 6948, 'cursor id must be the supplied item id')
    assert(cursor.lines and cursor.lines[1].leftText == 'Hearthstone',
        'cursor name line must be the supplied item name')
    assert(cursor.worldLootObjectGUID == 'GameObject-ui-fix-83',
        'cursor GUID must be the supplied record GUID')
    local loot = C_TooltipInfo.GetWorldLootObject('player')
    assert(loot and loot.id == 6948 and loot.lines[1].leftText == 'Hearthstone',
        'loot tooltip must resolve the supplied item')
"#;

#[test]
fn ui_fix_83_world_loot_resolves_selected_item() {
    let env = tooltip_full_env_helpers::setup_full_env();
    supply_loot(&env, "GameObject-ui-fix-83", None, Some(6948), true);
    env.exec(WORLD_ITEM).unwrap();
}

const WORLD_UNSELECTED: &str = r#"
    assert(C_WorldLootObject.IsWorldLootObject('player'),
        'unselected record must still answer the world-loot queries')
    assert(select('#', C_TooltipInfo.GetWorldCursor()) == 0,
        'GetWorldCursor must miss while no record is under the cursor')
    local loot = C_TooltipInfo.GetWorldLootObject('player')
    assert(loot and loot.id == 19750, 'loot getter resolves its token record')
"#;

#[test]
fn ui_fix_83_world_cursor_misses_unselected_record() {
    let env = tooltip_full_env_helpers::setup_full_env();
    supply_loot(&env, "GameObject-ui-fix-83", Some(19750), None, false);
    env.exec(WORLD_UNSELECTED).unwrap();
}

const WORLD_NO_IDENTITY: &str = r#"
    assert(C_WorldLootObject.IsWorldLootObject('player'),
        'identity-less record must still answer the world-loot queries')
    assert(select('#', C_TooltipInfo.GetWorldLootObject('player')) == 0,
        'loot getter must miss a record with no tooltip identity')
    assert(select('#', C_TooltipInfo.GetWorldCursor()) == 0,
        'cursor getter must miss a record with no tooltip identity')
"#;

#[test]
fn ui_fix_83_world_getters_miss_record_without_identity() {
    let env = tooltip_full_env_helpers::setup_full_env();
    supply_loot(&env, "GameObject-ui-fix-83", None, None, true);
    env.exec(WORLD_NO_IDENTITY).unwrap();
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
"#;

#[test]
fn ui_fix_83_owned_item_by_id_resolves_equipped_helm() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.EquipItem(1, 12633)
        assert(C_Item.GetItemCount(12633) >= 1, 'equipped item must count as owned')
        "#,
    )
    .unwrap();
    let lua = OWNED_EQUIPPED
        .replace("ITEM_ID", "12633")
        .replace("SLOT", "1")
        .replace("ITEM_NAME", "'Whitesoul Helm'");
    env.exec(&lua).unwrap();
}

#[test]
fn ui_fix_83_owned_item_by_id_resolves_equipped_weapon() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.EquipItem(16, 17193)
        assert(C_Item.GetItemCount(17193) >= 1, 'equipped item must count as owned')
        "#,
    )
    .unwrap();
    let lua = OWNED_EQUIPPED
        .replace("ITEM_ID", "17193")
        .replace("SLOT", "16")
        .replace("ITEM_NAME", "'Sulfuron Hammer'");
    env.exec(&lua).unwrap();
}

const OWNED_BARE: &str = r#"
    local bare = C_TooltipInfo.GetOwnedItemByID(6948)
    assert(bare and bare.type == Enum.TooltipDataType.Item and bare.lines
        and bare.lines[1] and bare.lines[1].leftText == 'Hearthstone',
        'known catalog item must publish its bare tooltip when unowned')
    local unknown = C_TooltipInfo.GetOwnedItemByID(1)
    assert(unknown and unknown.type == Enum.TooltipDataType.Item
        and #unknown.lines == 0,
        'unknown catalog id must stay an empty miss')
"#;

#[test]
fn ui_fix_83_owned_item_by_id_bare_request_for_known_catalog_item() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.UnequipItem(1)
        A_Admin.UnequipItem(16)
        "#,
    )
    .unwrap();
    env.exec(OWNED_BARE).unwrap();
}

const AURA_CHECK: &str = r#"
    local function second_text(data)
        local line = data and data.lines and data.lines[2]
        return line and line.leftText or ''
    end
    local function find(spell_id)
        for index = 1, 40 do
            local aura = C_UnitAuras.GetAuraDataByIndex('player', index, 'HELPFUL')
            if aura and aura.spellId == spell_id then
                return index, aura.auraInstanceID
            end
        end
        error('loaded profile must stock spell ' .. spell_id)
    end
    local function check(spell_id, name, text)
        local index, instance = find(spell_id)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetUnitAura('player', index, 'HELPFUL')
        assert(GameTooltip:IsVisible(), name .. ' index tooltip must show')
        local by_index = GameTooltip:GetPrimaryTooltipData()
        assert(by_index.lines[1].leftText == name, name .. ' index name line')
        assert(second_text(by_index) == text, name .. ' index text')
        GameTooltip:SetUnitAuraByAuraInstanceID('player', instance)
        assert(GameTooltip:IsVisible(), name .. ' instance tooltip must show')
        local by_instance = GameTooltip:GetPrimaryTooltipData()
        assert(by_instance.lines[1].leftText == name, name .. ' instance name line')
        assert(second_text(by_instance) == text, name .. ' instance text')
    end
    CONTROL_CHECK
    PROFILE_CHECKS
"#;

// Retail 70391 rows (R88h280/R88h283, transfer INFERRED): 1459 via the
// comparison catalog; 1126/381748 added by this lane.
const AURA_RETAIL_CONTROL: &str = r#"
    check(1459, 'Arcane Intellect', 'Intellect increased by 3%.')
"#;

const AURA_RETAIL_CHECKS: &str = r#"
    check(1126, 'Mark of the Wild', 'Versatility increased by 3%.')
    check(381748, 'Blessing of the Bronze', 'Cooldown of Hover reduced by 15%.')
"#;

// Forever uses AuraDescription_lang, not the cast duration or Retail percentages.
const AURA_FOREVER_CONTROL: &str = r#"
    check(1459, 'Arcane Intellect', 'Increases Intellect by 2.')
    check(1126, 'Mark of the Wild', 'Increases armor by 34.')
"#;

#[test]
fn ui_fix_83_stocked_buff_hovers_publish_catalogued_texts() {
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
    let (control, checks) = if cfg!(feature = "client-retail") {
        (AURA_RETAIL_CONTROL, AURA_RETAIL_CHECKS)
    } else {
        (AURA_FOREVER_CONTROL, "")
    };
    let lua = AURA_CHECK
        .replace("CONTROL_CHECK", control)
        .replace("PROFILE_CHECKS", checks);
    env.exec(&lua).unwrap();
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
    for _, line in ipairs(data.lines) do
        assert(line.leftText ~= 'No description available.',
            'generic description must never publish')
    end
    assert(select('#', C_TooltipInfo.GetArtifactPowerByID(999999)) == 0,
        'unknown power must stay a miss')
"#;

#[test]
fn ui_fix_83_artifact_power_preserves_rank_rows_without_generic_text() {
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    env.exec(
        &ARTIFACT_ROWS
            .replace("POWER_ID", "1")
            .replace("RANK_TEXT", "TOOLTIP_TALENT_RANK:format(0, 0)"),
    )
    .unwrap();
    env.exec(
        &ARTIFACT_ROWS
            .replace("POWER_ID", "2")
            .replace("RANK_TEXT", "TOOLTIP_TALENT_RANK:format(0, 1)"),
    )
    .unwrap();
}

#[cfg(not(feature = "client-wowforever"))]
const ARTIFACT_MODELLED: &str = r#"
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetArtifactPowerByID(41)
    local info = GameTooltip:GetPrimaryTooltipInfo()
    local data = GameTooltip:GetPrimaryTooltipData()
    assert(info and info.getterName == 'GetArtifactPowerByID', 'accessor missing')
    assert(data and data.lines, 'modelled artifact data missing')
    assert(#data.lines == 4, 'modelled composition must keep all rows')
    assert(data.lines[1].type == 13 and data.lines[1].leftText == "Highlord's Judgment",
        'modelled name line')
    assert(data.lines[2].type == 0
        and data.lines[2].leftText == TOOLTIP_TALENT_RANK:format(2, 4),
        'modelled rank row')
    assert(data.lines[3].type == 1 and data.lines[3].leftText == ' ',
        'modelled blank spacer')
    assert(data.lines[4].type == 34
        and #data.lines[4].leftText > 0
        and data.lines[4].leftText ~= 'No description available.',
        'modelled description line')
"#;

fn modelled_artifact_info() -> wow_ui_sim::lua_api::state::ArtifactInfo {
    wow_ui_sim::lua_api::state::ArtifactInfo {
        item_id: 128_000,
        alt_item_id: 0,
        name: "Fist of Ra-den".to_string(),
        icon: String::new(),
        total_xp: 0,
        points_spent: 0,
        quality: 6,
        artifact_appearance_id: 0,
        appearance_mod_id: 0,
        item_appearance_id: 0,
        alt_item_appearance_id: 0,
        alt_on_top: false,
        tier: 2,
        maxed: false,
        disabled: false,
        category: 0,
    }
}

fn seed_modelled_artifact(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.viewed_artifact.info = Some(modelled_artifact_info());
    state.viewed_artifact.powers.insert(
        41,
        wow_ui_sim::lua_api::state::ArtifactPowerInfo {
            spell_id: 0,
            cost: 0,
            current_rank: 2,
            max_rank: 3,
            bonus_ranks: 0,
            num_max_rank_bonus_from_tier: 0,
            prereqs_met: true,
            is_start: false,
            is_gold_medal: false,
            is_final: false,
            tier: 0,
            position: (0.0, 0.0),
            offset: None,
            linear_index: None,
        },
    );
}

/// Forever has a name and a description for no spell of the artifact powers, so only
/// the rank row and the spacer stay.
#[cfg(feature = "client-wowforever")]
const ARTIFACT_MODELLED: &str = r#"
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetArtifactPowerByID(41)
    local info = GameTooltip:GetPrimaryTooltipInfo()
    local data = GameTooltip:GetPrimaryTooltipData()
    assert(info and info.getterName == 'GetArtifactPowerByID', 'accessor missing')
    assert(data and #data.lines == 2, 'only the rank row and the spacer')
    assert(data.lines[1].type == 0
        and data.lines[1].leftText == TOOLTIP_TALENT_RANK:format(2, 4),
        'modelled rank row')
    assert(data.lines[2].type == 1 and data.lines[2].leftText == ' ',
        'modelled blank spacer')
"#;

#[test]
fn ui_fix_83_artifact_power_modelled_rows_keep_description() {
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    seed_modelled_artifact(&env);
    env.exec(ARTIFACT_MODELLED).unwrap();
}

#[cfg(feature = "client-retail")]
const TARGET_DEBUFF_113746: &str = r#"
    local function find(id)
        for i = 1, 40 do
            local a = C_UnitAuras.GetAuraDataByIndex('target', i, 'HARMFUL')
            if a and a.spellId == id then return i, a.auraInstanceID, a.name end
        end
        error('target must stock ' .. id)
    end
    local function check(name, text, by_instance, id)
        local i, inst, fixture = find(id)
        assert(fixture == name, name .. ' fixture name must be preserved')
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        if by_instance then GameTooltip:SetUnitDebuffByAuraInstanceID('target', inst, 'HARMFUL')
        else GameTooltip:SetUnitDebuff('target', i, 'HARMFUL') end
        assert(GameTooltip:IsVisible(), name .. ' tooltip must show')
        local d = GameTooltip:GetPrimaryTooltipData()
        assert(d and d.lines and d.lines[1].leftText == name, name .. ' name line')
        assert(d.lines[2] and d.lines[2].leftText == text, name .. ' aura line')
    end
    local aura_text = 'Physical damage taken increased by 5%.'
    assert(select('#', C_Spell.GetSpellDescription(113746)) == 0, 'aura text must not replace the missing cast description')
    for _, by_instance in ipairs({false, true}) do
        check('Mystic Touch', aura_text, by_instance, 113746)
        check('Arcane Intellect', 'Intellect increased by 3%.', by_instance, 1459)
    end
"#;

#[cfg(feature = "client-retail")]
fn seed_target_debuff_control(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    let mut control = state.target_auras[0].clone();
    control.name = "Arcane Intellect".into();
    control.spell_id = 1459;
    control.aura_instance_id = 99;
    state.target_auras.push(control);
}

#[cfg(feature = "client-retail")]
#[test]
fn ui_fix_83_target_debuff_113746_publishes_fixture_aura_text() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec("A_Admin.SetTarget('Defias Pillager', 12, 1, true)")
        .unwrap();
    seed_target_debuff_control(&env);
    env.exec(TARGET_DEBUFF_113746).unwrap();
}
