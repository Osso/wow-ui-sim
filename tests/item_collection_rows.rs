//! The toy, container, equipment set, cosmetic and appearance rows of an item tooltip. See
//! `docs/specs/tooltip-item-collection-rows.md`.
#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

const HELPERS: &str = r#"
    function find(data, text)
        for index, line in ipairs(data.lines) do
            if line.leftText == text then return index, line end
        end
    end
    function item(id) return C_TooltipInfo.GetItemByID(id) end
    function expectRow(data, text, color, lineType)
        local index, line = find(data, text)
        assert(index, "no row " .. text)
        local shown = {line.leftColor:GetRGB()}
        for channel, value in ipairs({color:GetRGB()}) do -- a row has 8 bits for a channel
            assert(math.abs(shown[channel] - value) < 1 / 255, "color of " .. text)
        end
        assert(line.type == (lineType or 0), "type of " .. text)
        return index, line
    end
    function expectKnown(data, text)
        local index, line = expectRow(data, text, ERROR_COLOR, 43)
        assert(line.requirementType == 14 and line.usable == false, text)
        return index
    end
"#;

fn env() -> WowLuaEnv {
    let env = crate::common::env_with_tooltip_data();
    crate::common::collection_rows::supply_toys(&env);
    env.exec(HELPERS).unwrap();
    env
}

#[test]
fn a_toy_says_so_and_whether_it_is_known() {
    env()
        .exec(
            r#"
        local REFLECTOR, DEATH_RAY, HEARTHSTONE = 18639, 10645, 6948
        local toy = item(DEATH_RAY)
        local first = expectRow(toy, TOY, TOY_LINK_COLOR)
        assert(expectRow(toy, ITEM_TOY_ONUSE, FRIENDLY_STATUS_COLOR) == first + 1)
        assert(not find(toy, ITEM_SPELL_KNOWN), "an uncollected toy")
        toy = item(REFLECTOR)
        assert(expectKnown(toy, ITEM_SPELL_KNOWN) == expectRow(toy, TOY, TOY_LINK_COLOR) + 2)
        assert(not find(item(HEARTHSTONE), TOY))
    "#,
        )
        .unwrap();
}

#[test]
fn a_bag_has_one_row_with_its_slots() {
    env()
        .exec(
            r#"
        local bag = item(4500)
        expectRow(bag, "16 Slot Bag", HIGHLIGHT_FONT_COLOR)
        assert(not find(bag, "Bag"), "the type has no row of its own")
    "#,
        )
        .unwrap();
}

#[test]
fn an_owned_item_names_its_equipment_sets() {
    env()
        .exec(
            r#"
        local weapon = GetInventoryItemID("player", 16)
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, weapon, 1)
        for _, name in ipairs({"Raid", "Arena"}) do
            C_EquipmentSet.CreateEquipmentSet(name)
            C_EquipmentSet.SaveEquipmentSet(C_EquipmentSet.GetEquipmentSetID(name))
        end
        local text = EQUIPMENT_SETS:format("Raid, Arena")
        local function hasSets(data)
            for _, line in ipairs(data.lines) do
                if line.leftText:find("Raid, Arena", 1, true) then return true end
            end
            return false
        end
        assert(text:find("Raid, Arena", 1, true))
        assert(hasSets(C_TooltipInfo.GetBagItem(0, 1)), "bag")
        assert(hasSets(C_TooltipInfo.GetInventoryItem("player", 16)), "worn")
        assert(not hasSets(item(weapon)), "nobody owns the item of an ID")
    "#,
        )
        .unwrap();
}

#[test]
fn a_cosmetic_item_says_so_and_whether_its_look_is_known() {
    env()
        .exec(
            r#"
        local weapon = GetInventoryItemID("player", 16)
        assert(not find(item(weapon), ITEM_COSMETIC))
        A_Admin.SetItemOverlayFlag(weapon, "cosmetic", true)
        local data = item(weapon)
        local mark = expectRow(data, ITEM_COSMETIC, TRANSMOGRIFY_COLOR)
        local use = expectRow(data, ITEM_COSMETIC_LEARN, GREEN_FONT_COLOR)
        assert(mark < use and not find(data, ERR_COSMETIC_KNOWN))
        A_Admin.AddTransmogAppearance(900001, 1, weapon)
        assert(expectKnown(item(weapon), ERR_COSMETIC_KNOWN) == use + 1)
    "#,
        )
        .unwrap();
}

#[test]
fn the_last_row_tells_about_a_look_that_the_player_does_not_have() {
    let env = env();
    env.exec(
        r#"
        WEAPON = 6948
        A_Admin.AddTransmogAppearance(900001, 1, WEAPON)
        A_Admin.AddTransmogAppearance(900002, 1, 4500)
        assert(not find(item(WEAPON), TRANSMOGRIFY_TOOLTIP_APPEARANCE_UNKNOWN), "collected")
        A_Admin.RemoveTransmog(900001)
        local data = item(WEAPON)
        local index = expectRow(data, TRANSMOGRIFY_TOOLTIP_APPEARANCE_UNKNOWN, CONTEXT_FEEDBACK_COLOR)
        assert(index == #data.lines)
    "#,
    )
    .unwrap();
    for row in &mut env.state().borrow_mut().world.transmog_appearances {
        if row.source_id == 900_002 {
            row.visual_id -= 1; // the look of the other item
        }
    }
    env.exec(
        r#"
        local data = item(WEAPON)
        expectRow(data, TRANSMOGRIFY_TOOLTIP_ITEM_UNKNOWN_APPEARANCE_KNOWN, CONTEXT_FEEDBACK_COLOR)
        assert(not find(data, TRANSMOGRIFY_TOOLTIP_APPEARANCE_UNKNOWN))
    "#,
    )
    .unwrap();
}
