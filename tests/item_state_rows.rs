//! The upgrade, quality, creator, lock, transmog, profession gear and refund rows of an item tooltip.
//! See `docs/specs/tooltip-item-state-rows.md`.
#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::AppliedTransmog;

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
"#;

fn env() -> WowLuaEnv {
    let env = crate::common::env_with_tooltip_data();
    env.exec(HELPERS).unwrap();
    env
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_link_shows_the_upgrade_level_of_its_bonus_list() {
    env()
        .exec(
            r#"
        local function link(bonus) return C_TooltipInfo.GetHyperlink("item:6948::::::::1::::1:" .. bonus) end
        local myth = link(13445)
        local text = ITEM_UPGRADE_TOOLTIP_FORMAT_STRING:format("Myth", 7, 8)
        local _, line = expectRow(myth, text, NORMAL_FONT_COLOR, 32)
        assert(line.currentLevel == 7 and line.maxLevel == 8 and line.trackStringID == 978)
        local _, unnamed = expectRow(link(7196), ITEM_UPGRADE_TOOLTIP_FORMAT:format(2, 7), NORMAL_FONT_COLOR, 32)
        assert(unnamed.trackStringID == nil)
        for _, row in ipairs(item(6948).lines) do assert(row.type ~= 32) end
    "#,
        )
        .unwrap();
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn the_quality_of_a_crafted_copy_wins_over_that_of_the_item() {
    env()
        .exec(
            r#"
        local function quality(data)
            for _, line in ipairs(data.lines) do
                if line.type == 12 then
                    assert(line.wrapText)
                    return line.leftText:match("Quality%-([%w-]+):")
                end
            end
        end
        assert(quality(item(188658)) == "Tier2-Small")
        local crafted = C_TooltipInfo.GetHyperlink("item:188658::::::::1:::::1:38:8")
        assert(quality(crafted) == "Tier5-Small", quality(crafted))
        assert(quality(item(6948)) == nil)
    "#,
        )
        .unwrap();
}

#[test]
fn only_a_creator_with_a_name_is_shown() {
    env()
        .exec(
            r#"
        local function crafted(guid)
            return C_TooltipInfo.GetHyperlink("item:6948::::::::1:::::::::" .. guid)
        end
        local text = ITEM_CREATED_BY:format((UnitName("player"))):gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", "")
        local function shows(data)
            for _, line in ipairs(data.lines) do
                if line.leftText:find(text, 1, true) then return true end
            end
            return false
        end
        assert(shows(crafted(UnitGUID("player"))), "own work")
        assert(not shows(crafted("Player-9-99999999")), "a stranger")
        assert(not shows(item(6948)), "no creator")
        local sack = C_TooltipInfo.GetHyperlink("item:5335::::::::1:::::::::" .. UnitGUID("player"))
        local hint = find(sack, ITEM_OPENABLE)
        assert(sack.lines[hint - 1].leftText:find(text, 1, true), "the creator stands in front of the hint")
    "#,
        )
        .unwrap();
}

/// The player who cannot open a lock sees its two rows in red.
#[test]
fn a_lockbox_names_the_skill_that_opens_it() {
    env()
        .exec(
            r#"
        local box = item(4632)
        local heading = find(box, LOCKED)
        local canOpen = box.lines[heading].type == 0
        local color = canOpen and EASY_DIFFICULTY_COLOR or IMPOSSIBLE_DIFFICULTY_COLOR
        expectRow(box, LOCKED, color, canOpen and 0 or 41)
        local need = box.lines[heading + 1]
        assert(need.leftText:match("^Requires .+ %(%d+%)$"), need.leftText)
        assert(need.type == box.lines[heading].type)
        assert(not find(item(6948), LOCKED))
    "#,
        )
        .unwrap();
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_lock_names_one_key_or_one_skill() {
    env()
        .exec(
            r#"
        A_Admin.ClearBags()
        local satchel = item(7209)
        local heading = expectRow(satchel, LOCKED, IMPOSSIBLE_DIFFICULTY_COLOR, 41)
        local key = LOCKED_WITH_ITEM:format((C_Item.GetItemInfo(7208)))
        assert(expectRow(satchel, key, HIGHLIGHT_FONT_COLOR) == heading + 1)
        A_Admin.AddBagItem(0, 1, 7208, 1)
        expectRow(item(7209), LOCKED, EASY_DIFFICULTY_COLOR)
        local envelope = item(42953)
        assert(find(envelope, ENCRYPTED) and not find(envelope, LOCKED))
        assert(find(envelope, "Requires Inscription (400)"))
    "#,
        )
        .unwrap();
}

#[test]
fn an_owned_item_names_its_look_and_its_illusion() {
    const WEAPON_OF_LOOK: u32 = 2092;
    const UNHOLY_WEAPON: i32 = 1899;
    let env = env();
    env.exec(&format!(
        "A_Admin.AddTransmogAppearance(987001, 12, {WEAPON_OF_LOOK})"
    ))
    .unwrap();
    let look = AppliedTransmog {
        appearance_id: 987_001,
        secondary_appearance_id: 0,
        illusion_id: UNHOLY_WEAPON,
    };
    let state = env.state();
    let mut sim = state.borrow_mut();
    sim.player
        .equipped_items
        .get_mut(&16)
        .unwrap()
        .applied_transmog = Some(look);
    drop(sim);
    let has_illusions = cfg!(feature = "retail-12-0-5");
    env.exec(&format!("HAS_ILLUSIONS = {has_illusions}"))
        .unwrap();
    env.exec(
        r#"
        local weapon = C_TooltipInfo.GetInventoryItem("player", 16)
        local header = expectRow(weapon, TRANSMOGRIFIED_HEADER, TRANSMOGRIFY_COLOR)
        local name = C_Item.GetItemInfo(2092)
        assert(weapon.lines[header + 1].leftText == name, weapon.lines[header + 1].leftText)
        local illusion = TRANSMOGRIFIED_ENCHANT:format("Unholy Weapon")
        if HAS_ILLUSIONS then
            assert(expectRow(weapon, illusion, TRANSMOGRIFY_COLOR) == header + 2)
        end
        local id = GetInventoryItemID("player", 16)
        assert(not find(item(id), TRANSMOGRIFIED_HEADER), "an item that nobody owns")
    "#,
    )
    .unwrap();
}

/// No item of Forever has the item class 19.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn profession_gear_names_its_profession() {
    env()
        .exec(
            r#"
        local tool, accessory = item(778), item(219861)
        local _, line = find(tool, "Mining Tool")
        assert(line and line.rightText == nil)
        assert(find(accessory, "Herbalism Accessory"))
        assert(not find(tool, INVTYPE_PROFESSION_TOOL or ""), "no slot row")
        local known = {}
        for _, index in pairs({GetProfessions()}) do known[GetProfessionInfo(index)] = true end
        expectRow(tool, "Mining Tool", known.Mining and HIGHLIGHT_FONT_COLOR or ERROR_COLOR, known.Mining and 0 or 41)
    "#,
        )
        .unwrap();
}

#[test]
fn an_item_that_can_go_back_says_for_how_long() {
    use wow_ui_sim::c_api::container_purchase::PurchaseRecord;
    const IDENTITY: u64 = 4711;
    let env = env();
    env.exec("A_Admin.ClearBags() A_Admin.AddBagItem(0, 1, 6948, 1)")
        .unwrap();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.bag_items.get_mut(&(0, 1)).unwrap().owned_identity = Some(IDENTITY);
        let record = PurchaseRecord {
            money: 5,
            purchased_at: -70,
            ..Default::default()
        };
        sim.purchase_inputs.records.insert(IDENTITY, record);
    }
    env.exec(
        r#"
        local prefix = REFUND_TIME_REMAINING:match("^(.-)%%s")
        local function shows(data)
            for _, line in ipairs(data.lines) do
                if line.leftText:find(prefix, 1, true) then return line end
            end
        end
        local line = shows(C_TooltipInfo.GetBagItem(0, 1))
        assert(line and line.wrapText and line.leftText:find("1 |4hour:hrs; 58 min", 1, true), line and line.leftText)
        assert(not shows(item(6948)))
    "#,
    )
    .unwrap();
}
