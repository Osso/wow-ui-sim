#![cfg(feature = "gui")]

use crate::c_spell_probes::shown_number;
use wow_ui_sim::lua_api::WowLuaEnv;

fn prepare_tooltip_layout(env: &WowLuaEnv) {
    use wow_ui_sim::render::font::WowFontSystem;

    let mut font_sys = WowFontSystem::new();
    let mut state = env.state().borrow_mut();
    sim_gui::iced_app::tooltip::prepare_tooltip_layout(&mut state, &mut font_sys);
}

/// A tooltip without an owner does not show, and its content goes.
fn env_with_owned_tooltip() -> WowLuaEnv {
    let env = crate::common::env_with_tooltip_data();
    env.publish_tooltip_getters_for_tests();
    env.exec("GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')")
        .unwrap();
    env
}

fn assert_color_close(actual: (f32, f32, f32), expected: (f32, f32, f32), label: &str) {
    assert!(
        (actual.0 - expected.0).abs() < 0.01
            && (actual.1 - expected.1).abs() < 0.01
            && (actual.2 - expected.2).abs() < 0.01,
        "{label} color mismatch; expected rgb=({:.3},{:.3},{:.3}), got rgb=({:.3},{:.3},{:.3})",
        expected.0,
        expected.1,
        expected.2,
        actual.0,
        actual.1,
        actual.2
    );
}

#[test]
fn test_set_item_by_id_populates_lines() {
    let env = env_with_owned_tooltip();

    // Item 17193: Sulfuron Hammer, epic (quality 4), Two-Hand
    env.exec("GameTooltip:SetItemByID(17193)").unwrap();

    let num_lines: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert!(num_lines > 0, "SetItemByID should populate tooltip lines");

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    assert_eq!(td.lines[0].left_text, "Sulfuron Hammer");
    // Epic quality is purple (0.64, 0.21, 0.93)
    assert!((td.lines[0].left_color.0 - 0.64).abs() < 0.01);
    let level = wow_ui_sim::items::get_item(17193).unwrap().item_level;
    let rows: Vec<_> = td.lines[1..].iter().map(|line| &line.left_text).collect();
    let expected = crate::common::level_and_slot_rows(level, "Two-Hand");
    // The binding stands between the level and the slot.
    assert!(expected.iter().all(|row| rows.contains(&row)), "{rows:?}");
}

/// Sulfuron Hammer, Copper Chain Pants, Hearthstone and Defias Mage Ring.
#[test]
fn the_slot_row_shows_the_armor_or_weapon_type_on_the_right() {
    let env = env_with_owned_tooltip();
    let rows: String = env
        .eval(
            r#"
            local rows = {}
            for _, item in ipairs({ 17193, 2852, 6948, 1077 }) do
                local text = "none"
                for _, line in ipairs(C_TooltipInfo.GetItemByID(item).lines) do
                    if line.type == Enum.TooltipDataLineType.EquipSlot then
                        text = line.leftText .. "|" .. tostring(line.rightText)
                    end
                end
                rows[#rows + 1] = text
            end
            return table.concat(rows, ";")
            "#,
        )
        .unwrap();
    // Retail and PTR made plate of the old mail for warriors (`Item.SubclassID` 4 of item 2852).
    let armor = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        "Plate"
    } else {
        "Mail"
    };
    assert_eq!(rows, format!("Two-Hand|Mace;Legs|{armor};none;Finger|nil"));
    env.exec("GameTooltip:SetItemByID(17193)").unwrap();
    let right: Option<String> = env
        .eval(
            r#"
            for row = 1, GameTooltip:NumLines() do
                if _G["GameTooltipTextLeft" .. row]:GetText() == "Two-Hand" then
                    return _G["GameTooltipTextRight" .. row]:GetText()
                end
            end
            "#,
        )
        .unwrap();
    assert_eq!(right.as_deref(), Some("Mace"));
}

/// Clean room answer 544: a cloak has no type, a mount has only the type, and the slot of an off-hand
/// weapon is red without Dual Wield.
#[test]
fn the_slot_row_of_a_cloak_a_mount_and_an_off_hand_weapon() {
    let env = env_with_owned_tooltip();
    // The classic clients do not know that a class has no Dual Wield.
    let has_answer = cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    // The table of Era has no subclass of the mounts. Retail and PTR have a line of another type.
    let has_mount_type = cfg!(any(
        feature = "client-wowforever",
        feature = "client-mists",
        feature = "client-wrath"
    ));
    env.exec(&format!(
        "HAS_DUAL_WIELD_ANSWER, HAS_MOUNT_TYPE = {has_answer}, {has_mount_type}"
    ))
    .unwrap();
    env.exec(
            r#"
            local function first_item(wanted)
                for item = 1, 60000 do
                    if C_Item.GetItemInfo(item) and wanted(C_Item.GetItemInfoInstant(item)) then return item end
                end
                error("no such item")
            end
            local function slot_row(item)
                for _, line in ipairs(C_TooltipInfo.GetItemByID(item).lines) do
                    if line.type == Enum.TooltipDataLineType.EquipSlot then return line end
                end
            end
            local cloak = slot_row(first_item(function(_, _, _, slot) return slot == "INVTYPE_CLOAK" end))
            assert(cloak.leftText == INVTYPE_CLOAK and cloak.rightText == nil, "cloak")
            if HAS_MOUNT_TYPE then
                local mount = first_item(function(_, _, _, _, _, class, subclass)
                    return class == 15 and subclass == 5
                end)
                local row = slot_row(mount)
                assert(row.leftText == select(3, C_Item.GetItemInfoInstant(mount)) and row.rightText == nil, "mount")
            end
            local blade = slot_row(first_item(function(_, _, _, slot) return slot == "INVTYPE_WEAPONOFFHAND" end))
            assert(blade.leftText == INVTYPE_WEAPONOFFHAND and blade.rightText, "off hand")
            local is_red = (blade.leftColor or NORMAL_FONT_COLOR).g < 0.5
            assert(is_red == HAS_DUAL_WIELD_ANSWER, "off hand color")
            "#,
        )
        .unwrap();
}

/// Clean room answer 553, B.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_mount_shows_its_category_in_the_place_of_the_slot() {
    env_with_owned_tooltip()
        .exec(
            r#"
            local mounts = { [5656] = "Ground Mount", [25470] = "Flying Mount", [23720] = "Aquatic Mount" }
            for item, text in pairs(mounts) do
                local found
                for _, line in ipairs(C_TooltipInfo.GetItemByID(item).lines) do
                    assert(line.type ~= Enum.TooltipDataLineType.EquipSlot, text)
                    if line.leftText == text then found = line end
                end
                assert(found and found.type == Enum.TooltipDataLineType.None, text)
                assert(found.rightText == nil, text)
                local r, g, b = found.leftColor:GetRGB()
                local color = string.format("%.2f %.2f %.2f", r, g, b)
                assert(color == "0.40 0.73 1.00", "TOY_LINK_COLOR, not " .. color)
            end
            "#,
        )
        .unwrap();
}

/// Clean room answer 553, A: Claws of Ursoc have the flag that skips the check.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn an_off_hand_weapon_with_the_flag_is_not_red() {
    env_with_owned_tooltip()
        .exec(
            r#"
            for _, line in ipairs(C_TooltipInfo.GetItemByID(128822).lines) do
                if line.type == Enum.TooltipDataLineType.EquipSlot then
                    assert(line.leftText == INVTYPE_WEAPONOFFHAND)
                    assert(line.leftColor.g > 0.5, "white")
                    return
                end
            end
            error("no slot line")
            "#,
        )
        .unwrap();
}

#[test]
fn test_set_item_by_id_6948_contains_hearthstone_line() {
    let env = env_with_owned_tooltip();

    env.exec("GameTooltip:SetItemByID(6948)").unwrap();

    let num_lines: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert!(
        num_lines > 0,
        "SetItemByID(6948) should populate tooltip lines"
    );

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    assert!(
        td.lines
            .iter()
            .any(|line| line.left_text.contains("Hearthstone")),
        "Tooltip lines for item 6948 should contain Hearthstone, got: {:?}",
        td.lines
            .iter()
            .map(|line| line.left_text.clone())
            .collect::<Vec<_>>()
    );
}

#[test]
fn test_set_item_by_id_makes_tooltip_visible() {
    let env = env_with_owned_tooltip();

    let initially_visible: bool = env.eval("return GameTooltip:IsVisible()").unwrap();
    assert!(!initially_visible);

    env.exec("GameTooltip:SetItemByID(17193)").unwrap();

    let visible: bool = env.eval("return GameTooltip:IsVisible()").unwrap();
    assert!(visible, "SetItemByID should make tooltip visible");
}

#[test]
fn test_set_hyperlink_populates_lines() {
    let env = env_with_owned_tooltip();

    // Standard WoW hyperlink format
    env.exec(r#"GameTooltip:SetHyperlink("|Hitem:17193:0:0:0:0:0:0:0:0:0|h[Sulfuron Hammer]|h")"#)
        .unwrap();

    let num_lines: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert!(num_lines > 0, "SetHyperlink should populate tooltip lines");

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    assert_eq!(td.lines[0].left_text, "Sulfuron Hammer");
}

#[test]
fn test_set_hyperlink_short_format() {
    let env = env_with_owned_tooltip();

    env.exec(r#"GameTooltip:SetHyperlink("item:17193")"#)
        .unwrap();

    let num_lines: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert!(
        num_lines > 0,
        "SetHyperlink with short format should populate lines"
    );
}

#[test]
fn test_set_hyperlink_spell_link_populates_spell_tooltip() {
    let env = env_with_owned_tooltip();

    env.exec(r#"GameTooltip:SetHyperlink(C_Spell.GetSpellLink(19750))"#)
        .unwrap();

    let num_lines: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert!(
        num_lines >= 2,
        "SetHyperlink with a spell link should populate spell tooltip lines"
    );

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    assert_eq!(td.lines[0].left_text, "Flash of Light");
    drop(state);
    let (name, spell_id): (String, u32) = env
        .eval("return (GameTooltip.GetSpell or TooltipUtil.GetDisplayedSpell)(GameTooltip)")
        .unwrap();
    assert_eq!((name.as_str(), spell_id), ("Flash of Light", 19750));
}

#[test]
fn test_num_lines_returns_actual_count() {
    let env = env_with_owned_tooltip();
    let count = || -> i32 { env.eval("return GameTooltip:NumLines()").unwrap() };
    assert_eq!(count(), 0);

    env.exec("GameTooltip:SetItemByID(17193)").unwrap();
    let id = env
        .state()
        .borrow()
        .widgets
        .get_id_by_name("GameTooltip")
        .unwrap();
    let stored = env.state().borrow().tooltips[&id].lines.len();
    assert!(stored > 0);
    assert_eq!(count() as usize, stored);
}

#[test]
fn test_set_unit_aura_populates_lines() {
    let env = env_with_owned_tooltip();
    // Player has default buffs; buff 1 should exist
    let has_buff: bool = env
        .eval("return C_UnitAuras.GetAuraDataByIndex('player', 1, 'HELPFUL') ~= nil")
        .unwrap();
    assert!(has_buff, "Player should have at least one buff");

    env.exec(r#"GameTooltip:SetUnitAura("player", 1, "HELPFUL")"#)
        .unwrap();

    let count: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert!(count > 0, "SetUnitAura should populate tooltip lines");

    let visible: bool = env.eval("return GameTooltip:IsVisible()").unwrap();
    assert!(visible, "SetUnitAura should make tooltip visible");

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    assert!(
        !td.lines[0].left_text.is_empty(),
        "First line should be the buff name"
    );
}

#[test]
fn test_set_unit_aura_colors_its_rows() {
    let env = env_with_owned_tooltip();
    crate::common::load_color_globals(&env);
    env.exec("A_Admin.ClearBuffs() A_Admin.AddBuff(21562, 'Aura', 135987, 3600, 0)")
        .unwrap();
    env.exec(r#"GameTooltip:SetUnitAura("player", 1, "HELPFUL")"#)
        .unwrap();

    let highlight: (f32, f32, f32) = env
        .eval("local r,g,b = HIGHLIGHT_FONT_COLOR:GetRGB(); return r,g,b")
        .unwrap();
    let normal: (f32, f32, f32) = env
        .eval("local r,g,b = NORMAL_FONT_COLOR:GetRGB(); return r,g,b")
        .unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    let [title, description, duration] = &td.lines[..] else {
        panic!("name, aura text and time: {} rows", td.lines.len());
    };
    assert!(
        duration.left_text.ends_with(" remaining"),
        "{}",
        duration.left_text
    );

    assert_color_close(title.left_color, normal, "unit aura title");
    assert_color_close(duration.left_color, normal, "unit aura duration");
    assert_color_close(description.left_color, highlight, "unit aura description");
}

#[test]
fn test_set_unit_buff_populates_lines() {
    let env = env_with_owned_tooltip();
    env.exec(r#"GameTooltip:SetUnitBuff("player", 1)"#).unwrap();
    let count: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert!(count > 0, "SetUnitBuff should populate tooltip lines");
}

#[test]
fn test_set_unit_aura_by_aura_instance_id_populates_lines() {
    let env = env_with_owned_tooltip();
    let aura_instance_id = {
        let state = env.state().borrow();
        state
            .player
            .buffs
            .first()
            .map(|aura| aura.aura_instance_id)
            .expect("Player should have at least one buff")
    };

    env.exec(&format!(
        r#"GameTooltip:SetUnitAuraByAuraInstanceID("player", {aura_instance_id})"#
    ))
    .unwrap();

    let count: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert!(
        count > 0,
        "SetUnitAuraByAuraInstanceID should populate tooltip lines for a valid player aura"
    );
}

#[test]
fn test_set_unit_debuff_by_aura_instance_id_does_not_show_helpful_buffs() {
    let env = env_with_owned_tooltip();
    let aura_instance_id = {
        let state = env.state().borrow();
        state
            .player
            .buffs
            .first()
            .map(|aura| aura.aura_instance_id)
            .expect("Player should have at least one buff")
    };

    env.exec(&format!(
        r#"GameTooltip:SetUnitDebuffByAuraInstanceID("player", {aura_instance_id}, "HARMFUL")"#
    ))
    .unwrap();

    let count: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert_eq!(
        count, 0,
        "SetUnitDebuffByAuraInstanceID should leave the tooltip empty for helpful-only player buffs"
    );
}

#[test]
fn test_set_unit_buff_by_aura_instance_id_respects_unit() {
    let env = env_with_owned_tooltip();
    let aura_instance_id = {
        let state = env.state().borrow();
        state
            .player
            .buffs
            .first()
            .map(|aura| aura.aura_instance_id)
            .expect("Player should have at least one buff")
    };

    env.exec(&format!(
        r#"GameTooltip:SetUnitBuffByAuraInstanceID("target", {aura_instance_id})"#
    ))
    .unwrap();

    let count: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert_eq!(
        count, 0,
        "SetUnitBuffByAuraInstanceID should not read player buffs when asked for another unit"
    );
}

#[test]
fn test_set_unit_aura_invalid_index_no_crash() {
    let env = env_with_owned_tooltip();
    env.exec(r#"GameTooltip:SetUnitAura("player", 999, "HELPFUL")"#)
        .unwrap();
    let count: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert_eq!(count, 0, "Invalid index should leave tooltip empty");
}

#[test]
fn test_set_unit_player_populates_tooltip() {
    let env = env_with_owned_tooltip();
    // Show hides a tooltip without an owner (clean room answer 343).
    env.exec(r#"GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")"#)
        .unwrap();

    let result: bool = env
        .eval(r#"return GameTooltip:SetUnit("player") == true"#)
        .unwrap();
    assert!(result, "SetUnit('player') should return true");

    let count: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert!(count >= 2, "Should have at least name + level lines");

    let visible: bool = env.eval("return GameTooltip:IsVisible()").unwrap();
    assert!(visible, "SetUnit should make tooltip visible");

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    assert_eq!(td.lines[0].left_text, state.player.name);
    // The guild can be between the name and the level.
    assert!(
        td.lines[1..]
            .iter()
            .any(|line| line.left_text.starts_with("Level ")),
        "a line after the name should contain the level"
    );
}

#[test]
fn test_set_unit_party_member_populates_tooltip_and_fires_event() {
    let env = env_with_owned_tooltip();
    env.exec("A_Admin.SetPartySize(1)").unwrap();

    let result: String = env
        .eval(
            r#"
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            local eventCount = 0
            local eventName, eventUnit, eventGuid
            if GameTooltip:HasScript("OnTooltipSetUnit") then
                GameTooltip:SetScript("OnTooltipSetUnit", function(self)
                    eventCount = eventCount + 1
                    eventName, eventUnit, eventGuid = self:GetUnit()
                end)
            end

            local hasUnit = GameTooltip:SetUnit("party1")
            local name, unit, guid = (GameTooltip.GetUnit or TooltipUtil.GetDisplayedUnit)(GameTooltip)

            return table.concat({
                tostring(hasUnit),
                tostring(GameTooltip:NumLines()),
                tostring(name),
                tostring(unit),
                tostring(guid),
                tostring(eventCount),
                tostring(eventName),
                tostring(eventUnit),
                tostring(eventGuid),
            }, "|")
            "#,
        )
        .unwrap();

    // Retail, PTR and Forever have no OnTooltipSetUnit script.
    let callback = if cfg!(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )) {
        "1|Thrynn|party1|Player-0000-00000002"
    } else {
        "0|nil|nil|nil"
    };
    assert_eq!(
        result,
        format!("true|4|Thrynn|party1|Player-0000-00000002|{callback}"),
        "SetUnit('party1') should populate unit lines and preserve displayed unit data"
    );
}

/// On Retail, PTR and Forever the getter returns no data, so the original setter hides the tooltip.
#[test]
fn test_set_unit_invalid_returns_false() {
    let env = env_with_owned_tooltip();
    let result: bool = env
        .eval(r#"return GameTooltip:SetUnit("nonexistent")"#)
        .unwrap();
    assert!(!result, "SetUnit with invalid unit should return false");
    let lines: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert_eq!(lines, 0);
}

/// The level row of Retail, PTR and Forever has the race inside; the other clients give it a row.
const PARTY_RACE_LINES_LUA: &str = r#"
    local function raceRow(unit)
        local race, english = UnitRace(unit)
        assert(race == english, unit .. ' race locale mismatch')
        if RACE_HAS_OWN_ROW then return race end
        return TOOLTIP_UNIT_LEVEL_RACE_TYPE:format(UnitLevel(unit), race, PLAYER)
    end
    local function hasRow(count, textOf, expected)
        for index = 2, count do
            if textOf(index) == expected then return true end
        end
        return false
    end
    for _, unit in ipairs({'party1', 'party2', 'party3', 'party4', 'player'}) do
        GameTooltip:Hide()
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        assert(GameTooltip:SetUnit(unit), 'set unit: ' .. unit)
        assert(GameTooltip:IsVisible(), 'unit tooltip hidden: ' .. unit)
        assert(GameTooltip:NumLines() >= 4, 'unit lines: ' .. unit)
        local expected = raceRow(unit)
        local shown = function(index) return GameTooltip:GetLeftLine(index):GetText() end
        assert(hasRow(GameTooltip:NumLines(), shown, expected), unit .. ' tooltip has no row ' .. expected)
        local lines = C_TooltipInfo.GetUnit(unit).lines
        local given = function(index) return lines[index].leftText end
        assert(hasRow(#lines, given, expected), unit .. ' GetUnit has no row ' .. expected)
    end
"#;

#[test]
fn test_party_unit_tooltips_print_member_race() {
    let env = env_with_owned_tooltip();
    env.publish_tooltip_getters_for_tests();
    env.exec("A_Admin.SetPartySize(4)").unwrap();
    let has_own_row = cfg!(not(modern_retail_api));
    env.exec(&format!("RACE_HAS_OWN_ROW = {has_own_row}"))
        .unwrap();
    env.exec(PARTY_RACE_LINES_LUA).unwrap();
}

// --- Spell tooltip tests ---

#[test]
fn test_set_spell_by_id_populates_lines() {
    let env = env_with_owned_tooltip();

    // Flash of Light (19750): has cast time (1.5s), description, and power cost
    env.exec("GameTooltip:SetSpellByID(19750)").unwrap();

    let num_lines: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert!(
        num_lines >= 2,
        "SetSpellByID should populate tooltip lines, got {num_lines}"
    );

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    let expected_name: String = env.eval("return C_Spell.GetSpellName(19750)").unwrap();
    assert_eq!(td.lines[0].left_text, expected_name);
}

/// The width of the widest row with a right text: both texts and the gap of 38.4 between them.
fn widest_two_sided_row(env: &WowLuaEnv) -> f32 {
    let width: f64 = env
        .eval(
            r#"
            local widest = 0
            for row = 1, GameTooltip:NumLines() do
                local left = _G["GameTooltipTextLeft" .. row]
                local right = _G["GameTooltipTextRight" .. row]
                if right and right:IsShown() then -- Retail: a row can have no right text
                    widest = math.max(widest, left:GetStringWidth() + right:GetStringWidth() + 38.4)
                end
            end
            return widest
            "#,
        )
        .unwrap();
    width as f32
}

#[test]
fn test_set_spell_by_id_uses_wrapped_description_for_tooltip_width() {
    let env = env_with_owned_tooltip();

    env.exec("GameTooltip:SetSpellByID(642)").unwrap();
    prepare_tooltip_layout(&env);
    let two_sided = widest_two_sided_row(&env);

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let frame = state.widgets.get(gt_id).unwrap();

    // The description row counts up to 230.4 (clean room answer 336); the lines that it
    // breaks into can be shorter. A longer row that does not wrap sets the width instead: on
    // Era that is "Instant cast" with its cooldown. The outer padding is 20.48. Wrath has its
    // own rule.
    let widths = if cfg!(feature = "client-wrath") {
        240.0..f32::MAX
    } else {
        200.0..two_sided.max(230.4) + 20.48 + 0.1
    };
    assert!(
        widths.contains(&frame.width),
        "Divine Shield tooltip should have the width of its wrapped description, got {}",
        frame.width
    );
}

#[test]
fn test_set_spell_by_id_colors_title_and_metadata_lines() {
    let env = env_with_owned_tooltip();
    crate::common::load_color_globals(&env);
    // R81 Q2: final helper outputs, not a cost or cast-time formula.
    {
        let mut sim = env.state().borrow_mut();
        let input = sim.spell_tooltip_inputs.entry(19750).or_default();
        input.cost = Some("host MANA cost".into());
        input.cast_ms = Some(1500);
    }

    env.exec("GameTooltip:SetSpellByID(19750)").unwrap();

    let highlight: (f32, f32, f32) = env
        .eval("local r,g,b = HIGHLIGHT_FONT_COLOR:GetRGB(); return r,g,b")
        .unwrap();
    let normal: (f32, f32, f32) = env
        .eval("local r,g,b = NORMAL_FONT_COLOR:GetRGB(); return r,g,b")
        .unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    let title = &td.lines[0];
    let cost = td
        .lines
        .iter()
        .find(|line| line.left_text.contains("MANA"))
        .expect("Flash of Light tooltip should include resource cost");
    let cast = td
        .lines
        .iter()
        .find(|line| line.left_text.contains("sec cast"))
        .expect("Flash of Light tooltip should include cast time");
    let description = td
        .lines
        .last()
        .expect("Flash of Light tooltip should include a description");

    for line in [title, cost, cast] {
        assert_color_close(line.left_color, highlight, "spell metadata line");
    }
    assert_color_close(description.left_color, normal, "spell description line");
}

#[test]
fn test_set_spell_by_id_colors_cooldown_line() {
    let env = env_with_owned_tooltip();
    crate::common::load_color_globals(&env);
    env.exec("GameTooltip:SetSpellByID(642)").unwrap();
    let highlight: (f32, f32, f32) = env
        .eval("local r,g,b = HIGHLIGHT_FONT_COLOR:GetRGB(); return r,g,b")
        .unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    let cooldown = td
        .lines
        .iter()
        .find(|line| line.right_text.as_deref() == Some("5 min cooldown"))
        .expect("Divine Shield tooltip should include cooldown line");

    assert_color_close(cooldown.right_color, highlight, "cooldown line");
    drop(state);
    // Flash of Light has only the global cooldown.
    env.exec("GameTooltip:SetSpellByID(19750)").unwrap();
    let texts: Vec<_> = env.state().borrow().tooltips[&gt_id]
        .lines
        .iter()
        .map(|line| (line.left_text.clone(), line.right_text.clone()))
        .collect();
    let shown = format!("{texts:?}").to_lowercase();
    assert!(!shown.contains("cooldown"), "{texts:?}");
}

#[test]
fn test_get_action_omits_unsupported_binding_line() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    env.state().borrow_mut().action_bars.insert(5, 19750);
    // R81 Q3: fixed slot-to-key mapping has no native evidence; no replacement seam.
    env.exec(
        r#"
        for _, line in ipairs(C_TooltipInfo.GetAction(5).lines) do
            assert(not line.leftText:find('Key bound') and line.leftText ~= 'Not bound')
        end
    "#,
    )
    .unwrap();
}

#[test]
fn test_set_spell_by_id_shows_cast_time() {
    let env = env_with_owned_tooltip();

    // R81 Q2: final positive helper result is supplied, not computed from catalog.
    env.state()
        .borrow_mut()
        .spell_tooltip_inputs
        .entry(19750)
        .or_default()
        .cast_ms = Some(1500);
    env.exec("GameTooltip:SetSpellByID(19750)").unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    let has_cast_line = td.lines.iter().any(|l| l.left_text.contains("sec cast"));
    assert!(has_cast_line, "Should have a cast time line");
    drop(state);
    env.state().borrow_mut().spell_tooltip_inputs.clear();
    env.exec("GameTooltip:SetSpellByID(19750)").unwrap();
    let has_cast_line = env.state().borrow().tooltips[&gt_id]
        .lines
        .iter()
        .any(|line| line.left_text.contains("sec cast"));
    assert!(has_cast_line, "the client table gives the time");
}

#[test]
fn test_set_spell_by_id_instant_cast() {
    let env = env_with_owned_tooltip();

    env.exec("GameTooltip:SetSpellByID(853)").unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    assert_eq!(td.lines[0].left_text, "Hammer of Justice");
    // The cost row is before the cast row. Era, Anniversary and Wrath add " cast".
    assert!(
        td.lines[1].left_text.ends_with(" Mana"),
        "{}",
        td.lines[1].left_text
    );
    assert!(
        td.lines[2].left_text.starts_with("Instant"),
        "{}",
        td.lines[2].left_text
    );
}

#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-mists",
    feature = "client-wowforever"
)))]
#[test]
fn test_set_spell_by_id_replaces_damage_placeholders_in_description() {
    let env = env_with_owned_tooltip();

    env.exec("GameTooltip:SetSpellByID(31935)").unwrap();
    let damage = crate::c_spell_probes::avengers_shield_damage(&env);

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();

    assert!(
        td.lines
            .iter()
            .any(|line| line.left_text.contains(&format!("{damage} Holy damage"))),
        "SetSpellByID should replace spell damage placeholders with AP-scaled values, got: {:?}",
        td.lines
            .iter()
            .map(|line| line.left_text.clone())
            .collect::<Vec<_>>()
    );
    assert!(
        td.lines.iter().all(|line| !line.left_text.contains('$')),
        "SetSpellByID should not leave raw parameter placeholders in tooltip text, got: {:?}",
        td.lines
            .iter()
            .map(|line| line.left_text.clone())
            .collect::<Vec<_>>()
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_set_spell_by_id_replaces_shield_placeholders_from_player_health() {
    let env = env_with_owned_tooltip();

    env.state().borrow_mut().player.health_max = 120_000;
    env.exec("GameTooltip:SetSpellByID(184662)").unwrap();
    let shield_amount: f64 = env
        .eval("return 120000 * 0.30 * (1 + GetCombatRatingBonus(29) / 100)")
        .unwrap();
    let shield_amount = shown_number(shield_amount);

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();

    assert!(
        td.lines.iter().any(|line| line
            .left_text
            .contains(&format!("absorbs {shield_amount} damage"))),
        "SetSpellByID should calculate shield values from player health, got: {:?}",
        td.lines
            .iter()
            .map(|line| line.left_text.clone())
            .collect::<Vec<_>>()
    );
    assert!(
        td.lines.iter().all(|line| !line.left_text.contains('$')),
        "SetSpellByID should not leave raw parameter placeholders in shield text, got: {:?}",
        td.lines
            .iter()
            .map(|line| line.left_text.clone())
            .collect::<Vec<_>>()
    );
}

// The text of Retail. Its row on Mists is no armor: -25, a part of the physical damage. The text of Wrath names no
// armor: "causing Holy damage based on your block value plus an additional 390."
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_set_spell_by_id_replaces_armor_placeholder_for_shield_of_the_righteous() {
    let env = env_with_owned_tooltip();
    // From 1000 up, the fraction of an expression is cut (clean room answer 442, a9).
    let armor: i32 = env
        .eval("local armor = UnitStat('player', 1) * 1.60; assert(armor >= 1000); return math.floor(armor)")
        .unwrap();
    let expected_armor = shown_number(armor.into());

    env.exec("GameTooltip:SetSpellByID(53600)").unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();

    assert!(
        td.lines.iter().any(|line| line
            .left_text
            .contains(&format!("Armor by {expected_armor}"))),
        "SetSpellByID should calculate Shield of the Righteous armor from 160% primary stat, got: {:?}",
        td.lines
            .iter()
            .map(|line| line.left_text.clone())
            .collect::<Vec<_>>()
    );
    assert!(
        td.lines
            .iter()
            .any(|line| line.left_text.contains("for 4.5")),
        "SetSpellByID should resolve Shield of the Righteous armor duration from spell 132403, got: {:?}",
        td.lines
            .iter()
            .map(|line| line.left_text.clone())
            .collect::<Vec<_>>()
    );
    let description_line = td
        .lines
        .iter()
        .find(|line| line.left_text.contains("Armor by"))
        .expect("Shield of the Righteous tooltip should include armor description");
    assert!(
        description_line.left_segments.is_empty(),
        "resolved numeric values should not invent inline color segments"
    );
}

#[path = "tooltip_item_spell/aura_lines.rs"]
mod aura_lines;

#[path = "tooltip_item_spell/enchantment_line.rs"]
mod enchantment_line;
#[path = "tooltip_item_spell/item_detail_lines.rs"]
mod item_detail_lines;
#[path = "tooltip_item_spell/item_set_lines.rs"]
mod item_set_lines;
#[path = "tooltip_item_spell/spell_requirements.rs"]
mod spell_requirements;
#[path = "tooltip_item_spell/use_requirement_lines.rs"]
mod use_requirement_lines;

#[path = "tooltip_item_spell/item_level_line.rs"]
mod item_level_line;

#[path = "tooltip_item_spell/spell_lines.rs"]
mod spell_lines;

#[path = "tooltip_item_spell/inventory.rs"]
mod inventory;

#[cfg(any(
    feature = "client-retail",
    feature = "client-mists",
    feature = "client-wowforever"
))]
#[path = "tooltip_item_spell/chosen_branch.rs"]
mod chosen_branch;
