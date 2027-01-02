//! What the player must be, have and know for an item. See `docs/specs/tooltip-item-requirement-rows.md`.

use super::item_detail_lines::{has, item_rows, rows_of, tooltip_env};
use super::*;
use wow_ui_sim::c_api::reputation_model::ReputationFaction;
use wow_ui_sim::c_api::weapon_enchants::{TEMPORARY_ENCHANT_TYPE, WeaponEnchant};
use wow_ui_sim::lua_api::globals::profession_data::skill_lines::LineRank;

const HUMAN: usize = 0;
const ORC: usize = 1;
const TAUREN: usize = 5;

const BLACK_STALLION_BRIDLE: u32 = 2411;
const LUNAR_LANTERN: u32 = 74610;
const DULL_HEATER_SHIELD: u32 = 1201;
const MISHANDLED_POTION: u32 = 241656;
const ROUGH_DYNAMITE: u32 = 4358;
const WINTERHOOF_TOTEM: u32 = 5411;
const RUNED_COPPER_PLANS: u32 = 2881;
const GNOMISH_ALARM_O_BOT: u32 = 18654;
const MANNA_BISCUIT: u32 = 13724;
const ARGENT_DAWN: u32 = 529;
const BLOODVINE_VEST: u32 = 19682;
const SACK_OF_COINS: u32 = 5335;
const BRONZE_LOCKBOX: u32 = 4632;
const WIZARD_OIL: u32 = 2628;

const BLACKSMITHING: i32 = 164;
/// The line of the plans on Retail and PTR.
const CLASSIC_BLACKSMITHING: i32 = 2477;
/// The line that gives the rank on Forever.
const FOREVER_BLACKSMITHING: i32 = 2938;
const TAILORING: i32 = 197;
const ENGINEERING: i32 = 202;
const ENCHANTING: i32 = 333;

/// A text of the client with its values.
fn text(env: &WowLuaEnv, key: &str, values: &str) -> String {
    let values = if values.is_empty() {
        String::new()
    } else {
        format!(", {values}")
    };
    env.eval(&format!("return format({key}{values})")).unwrap()
}

fn assert_red(rows: &[String], row: &str) {
    assert!(has(rows, &format!("!{row}")), "no red {row}: {rows:?}");
}

fn assert_met(rows: &[String], row: &str) {
    assert!(has(rows, row), "no {row}: {rows:?}");
}

fn set_race(env: &WowLuaEnv, race: usize) {
    let mut sim = env.state().borrow_mut();
    sim.player.race_index = race;
    sim.player.joined_faction = None;
}

/// Takes all skills of the character.
fn forget_skills(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    let professions = [BLACKSMITHING, TAILORING, ENGINEERING, ENCHANTING];
    sim.crafting.unlearned_profession_ids.extend(professions);
    #[cfg(ptr_forever_api)]
    sim.skill_info.lines.clear();
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    sim.wrath_legacy.skills.clear();
}

/// Blacksmithing with its first line on the modern clients.
fn learn_blacksmithing(env: &WowLuaEnv, current: i32) {
    let mut sim = env.state().borrow_mut();
    let crafting = &mut sim.crafting;
    crafting.unlearned_profession_ids.remove(&BLACKSMITHING);
    for line in [BLACKSMITHING, CLASSIC_BLACKSMITHING, FOREVER_BLACKSMITHING] {
        let maximum = 300;
        let rank = LineRank { current, maximum };
        crafting.skill_ranks.insert(line, rank);
    }
}

/// Wrath has no string for a side: the row names the races.
fn alliance_row(env: &WowLuaEnv) -> String {
    if cfg!(feature = "client-wrath") {
        let races = "'Human, Dwarf, Night Elf, Gnome, Draenei'";
        text(env, "ITEM_RACES_ALLOWED", races)
    } else {
        text(env, "ITEM_REQ_ALLIANCE", "")
    }
}

#[test]
fn an_item_of_one_side_names_the_side() {
    let env = tooltip_env(1, 90);
    let row = alliance_row(&env);
    set_race(&env, HUMAN);
    assert_met(&item_rows(&env, BLACK_STALLION_BRIDLE), &row);
    set_race(&env, ORC);
    assert_red(&item_rows(&env, BLACK_STALLION_BRIDLE), &row);
}

/// An item for all races with the Alliance flag.
#[test]
fn a_side_flag_shows_only_to_the_other_side() {
    let has_flag_row = cfg!(modern_retail_api);
    let item = if has_flag_row {
        LUNAR_LANTERN
    } else if cfg!(any(feature = "client-mists", feature = "client-wrath")) {
        DULL_HEATER_SHIELD
    } else {
        MISHANDLED_POTION
    };
    let env = tooltip_env(1, 90);
    let row = alliance_row(&env);
    set_race(&env, HUMAN);
    assert!(!item_rows(&env, item).iter().any(|r| r.ends_with(&row)));
    set_race(&env, ORC);
    let is_red = has(&item_rows(&env, item), &format!("!{row}"));
    assert_eq!(is_red, has_flag_row);
}

#[test]
fn an_item_of_some_races_names_the_races() {
    let env = tooltip_env(1, 90);
    let row = text(&env, "ITEM_RACES_ALLOWED", "'Tauren'");
    set_race(&env, TAUREN);
    assert_met(&item_rows(&env, WINTERHOOF_TOTEM), &row);
    set_race(&env, ORC);
    assert_red(&item_rows(&env, WINTERHOOF_TOTEM), &row);
}

#[test]
fn a_mount_needs_the_riding_skill() {
    let env = tooltip_env(1, 90);
    let riding = |env: &WowLuaEnv| -> String {
        let rows = item_rows(env, BLACK_STALLION_BRIDLE);
        let row = rows.iter().find(|row| row.contains("Riding"));
        row.unwrap_or_else(|| panic!("{rows:?}")).clone()
    };
    env.state().borrow_mut().player.movement.riding_skill = Some(0);
    assert!(riding(&env).starts_with('!'));
    env.state().borrow_mut().player.movement.riding_skill = Some(75);
    assert!(!riding(&env).starts_with('!'));
}

#[test]
fn a_recipe_needs_the_rank_of_its_skill() {
    let env = tooltip_env(1, 90);
    let (name, rank) = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        ("Classic Blacksmithing", 80)
    } else if cfg!(feature = "client-wowforever") {
        ("Blacksmithing", 55)
    } else {
        ("Blacksmithing", 80)
    };
    let row = text(&env, "ITEM_MIN_SKILL", &format!("'{name}', {rank}"));
    forget_skills(&env);
    assert_red(&item_rows(&env, RUNED_COPPER_PLANS), &row);
    learn_blacksmithing(&env, rank - 1);
    assert_red(&item_rows(&env, RUNED_COPPER_PLANS), &row);
    learn_blacksmithing(&env, rank);
    assert_met(&item_rows(&env, RUNED_COPPER_PLANS), &row);
}

#[test]
fn the_first_rank_of_a_skill_is_in_the_row() {
    let env = tooltip_env(1, 90);
    forget_skills(&env);
    let skill = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        "'Classic Engineering', 1"
    } else {
        "'Engineering', 1"
    };
    let row = text(&env, "ITEM_MIN_SKILL", skill);
    assert_red(&item_rows(&env, ROUGH_DYNAMITE), &row);
}

#[test]
fn the_ability_stands_behind_the_skill() {
    let env = tooltip_env(1, 90);
    forget_skills(&env);
    let rows = item_rows(&env, GNOMISH_ALARM_O_BOT);
    let ability = text(&env, "ITEM_REQ_SKILL", "'Gnomish Engineer'");
    let place = rows.iter().position(|row| *row == format!("!{ability}"));
    let place = place.unwrap_or_else(|| panic!("{rows:?}"));
    assert!(rows[place - 1].contains("Engineering (265)"), "{rows:?}");
}

#[test]
fn an_item_needs_the_standing_with_its_faction() {
    let env = tooltip_env(1, 90);
    let row = text(
        &env,
        "ITEM_REQ_REPUTATION",
        "'Argent Dawn', FACTION_STANDING_LABEL5",
    );
    set_standing(&env, 4);
    assert_red(&item_rows(&env, MANNA_BISCUIT), &row);
    set_standing(&env, 5);
    assert_met(&item_rows(&env, MANNA_BISCUIT), &row);
}

/// The faction list of the client has only the Argent Dawn.
fn set_standing(env: &WowLuaEnv, standing: i32) {
    let mut sim = env.state().borrow_mut();
    sim.reputation.factions = vec![ReputationFaction {
        faction_id: ARGENT_DAWN as i32,
        reaction: standing,
        ..Default::default()
    }];
    if let Some(faction) = sim.factions.first_mut() {
        faction.faction_id = ARGENT_DAWN;
        faction.standing = standing;
    }
}

#[test]
fn a_set_names_the_skill_of_its_bonuses() {
    let env = tooltip_env(8, 90);
    forget_skills(&env);
    let rows = item_rows(&env, BLOODVINE_VEST);
    let title = rows.iter().position(|row| row.contains("Bloodvine Garb"));
    let title = title.unwrap_or_else(|| panic!("{rows:?}"));
    let row = text(&env, "ITEM_MIN_SKILL", "'Tailoring', 300");
    assert_eq!(rows[title + 1], format!("!{row}"), "{rows:?}");
}

/// The rows of a weapon with an enchantment.
fn enchanted_rows(env: &WowLuaEnv, enchantment: u32) -> Vec<String> {
    let link = format!("C_TooltipInfo.GetHyperlink('item:19019:{enchantment}')");
    rows_of(env, &link)
}

/// Era and Forever have no enchantment with a level.
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
#[test]
fn an_enchantment_shows_the_level_that_the_player_lacks() {
    let (enchantment, level) = if cfg!(feature = "client-wrath") {
        (1503, 50)
    } else if cfg!(feature = "client-mists") {
        (1144, 25)
    } else {
        (1144, 11)
    };
    let env = tooltip_env(1, level - 1);
    let row = text(&env, "ENCHANT_ITEM_REQ_LEVEL", &level.to_string());
    let rows = enchanted_rows(&env, enchantment);
    let place = rows.iter().position(|shown| *shown == format!("!{row}"));
    let place = place.unwrap_or_else(|| panic!("{rows:?}"));
    assert!(rows[place - 1].starts_with('!'), "{rows:?}");

    env.state().borrow_mut().player.level = level;
    let rows = enchanted_rows(&env, enchantment);
    assert!(!rows.iter().any(|shown| shown.ends_with(&row)), "{rows:?}");
}

#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
#[test]
fn an_enchantment_shows_the_skill_that_the_player_lacks() {
    let (enchantment, needed) = if cfg!(any(feature = "client-mists", feature = "client-wrath")) {
        (2928, "'Enchanting', 350")
    } else {
        (7919, "'Engineering', 250")
    };
    let env = tooltip_env(1, 90);
    forget_skills(&env);
    let row = text(&env, "ENCHANT_ITEM_MIN_SKILL", needed);
    assert_red(&enchanted_rows(&env, enchantment), &row);
}

#[test]
fn a_worn_weapon_shows_its_temporary_enchantment_with_the_time() {
    let env = tooltip_env(1, 90);
    env.exec("A_Admin.EquipItem(16, 19019)").unwrap();
    let worn = "C_TooltipInfo.GetInventoryItem('player', 16)";
    let is_oil = |row: &String| row.contains("Brilliant Wizard Oil");
    assert!(!rows_of(&env, worn).iter().any(is_oil));

    env.state().borrow_mut().weapon_enchants[0] = vec![WeaponEnchant {
        enchant_type: TEMPORARY_ENCHANT_TYPE,
        time_left: 600_000.0,
        charges: 0,
        enchant_id: WIZARD_OIL,
        icon_id: 0,
    }];
    let values = "'Brilliant Wizard Oil', 10";
    let row = text(&env, "ITEM_ENCHANT_TIME_LEFT_MIN", values);
    assert_met(&rows_of(&env, worn), &row);

    env.state().borrow_mut().weapon_enchants[0][0].charges = 5;
    let rows = rows_of(&env, worn);
    let row = format!("{row} (5 ");
    assert!(rows.iter().any(|shown| shown.starts_with(&row)), "{rows:?}");
}

#[test]
fn only_a_container_without_a_lock_says_that_it_opens() {
    let env = tooltip_env(1, 90);
    let row = text(&env, "ITEM_OPENABLE", "");
    assert_met(&item_rows(&env, SACK_OF_COINS), &row);
    assert!(!has(&item_rows(&env, BRONZE_LOCKBOX), &row));
}

#[cfg(modern_retail_api)]
#[test]
fn an_item_with_a_page_says_how_to_read_it() {
    const DOCUMENTS: u32 = 745;
    let env = tooltip_env(1, 90);
    let owned = text(&env, "ITEM_READABLE", "");
    let unowned = text(&env, "ITEM_CAN_BE_READ", "");
    let rows = item_rows(&env, DOCUMENTS);
    assert_met(&rows, &unowned);
    assert!(!has(&rows, &owned));
    env.exec(&format!(
        "A_Admin.ClearBags() A_Admin.AddBagItem(0, 1, {DOCUMENTS}, 1)"
    ))
    .unwrap();
    let rows = rows_of(&env, "C_TooltipInfo.GetBagItem(0, 1)");
    assert_met(&rows, &owned);
    assert!(!has(&rows, &unowned));
    assert!(!has(&item_rows(&env, SACK_OF_COINS), &unowned));
}
