#![cfg(feature = "client-wowforever")]

use crate::common::forever_game_env;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BagItem;

const MAP_LINKS: &str = r#"
    assert(#DungeonScoreLinkAddDungeonsToTable() == 0)
    A_Admin.SetMythicPlusScoreLinks([[{"maps":[{"mapChallengeModeID":399,"level":3,"completedInTime":1,"dungeonScore":31,"name":"Ruby"}]}]])
    local data = DungeonScoreLinkAddDungeonsToTable()
    assert(#data == 3 and data[1] == 399 and data[2] == 1 and data[3] == 3)
    A_Admin.SetMythicPlusScoreLinks([[{"maps":[{"mapChallengeModeID":400,"level":8,"completedInTime":0,"dungeonScore":92,"name":"Azure"}]}]])
    data = DungeonScoreLinkAddDungeonsToTable()
    assert(#data == 3 and data[1] == 400 and data[2] == 0 and data[3] == 8)
"#;

#[test]
fn dungeon_score_link_uses_each_map_snapshot() {
    forever_game_env().exec(MAP_LINKS).unwrap();
}

const SEASON_LINKS: &str = r#"
    assert(C_MythicPlus.GetSeasonBestMythicRatingFromThisExpansion() == nil)
    for _, pair in ipairs({{325, 4}, {946, 7}}) do
        A_Admin.SetMythicPlusScoreLinks(('{"bestSeason":{"score":%d,"season":%d}}'):format(unpack(pair)))
        local link = GetDungeonScoreLink(0, 'LaneFixture')
        assert(link:find((':%d:%d|h'):format(unpack(pair)), 1, true), link)
    end
"#;

#[test]
fn dungeon_score_link_serializes_the_supplied_expansion_best() {
    forever_game_env().exec(SEASON_LINKS).unwrap();
}

fn stable_fixture() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let mut sim = env.state().borrow_mut();
    sim.pet_stables_open = true;
    let mut current = crate::wowforever_stable_reads::wolf();
    current.native_flags = 0;
    let mut stabled = current.clone();
    stabled.name = "Birch".into();
    stabled.native_record_id = 23;
    stabled.pet_number = 23;
    stabled.native_flags = 2;
    sim.stable_reads.pets = [(1, current), (2, stabled)].into();
    drop(sim);
    env
}

const ACTIVE_LIST: &str = r#"
    local list = C_StableInfo.GetActivePetList()
    assert(#list == 1 and list[1].name == 'Fang' and list[1].loyaltyLevel == 6)
    C_StableInfo.SetPetSlot(2, 1)
    list = C_StableInfo.GetActivePetList()
    assert(#list == 1 and list[1].name == 'Birch' and list[1].petNumber == 23)
    assert(C_StableInfo.GetStabledPetList()[1].name == 'Fang')
"#;

#[test]
fn active_pet_list_tracks_stable_swaps() {
    stable_fixture().exec(ACTIVE_LIST).unwrap();
}

#[test]
fn active_pet_count_tracks_current_slot_membership() {
    let env = stable_fixture();
    env.exec("assert(C_StableInfo.GetNumActivePets() == 1)")
        .unwrap();
    env.state().borrow_mut().stable_reads.pets.remove(&1);
    env.exec("assert(C_StableInfo.GetNumActivePets() == 0); C_StableInfo.SetPetSlot(2,1); assert(C_StableInfo.GetNumActivePets() == 1)").unwrap();
}

#[test]
fn pet_search_getter_preserves_distinct_entered_terms() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        for _, term in ipairs({'aNiCaL sQu', 'HaTcHl'}) do
            C_PetJournal.SetSearchFilter(term)
            assert(C_PetJournal.GetSearchFilter() == term)
        end
    "#,
        )
        .unwrap();
}

const CLEAR_SEARCH: &str = r#"
    C_PetJournal.SetSearchFilter('')
    local fullCount = C_PetJournal.GetNumPets()
    assert(fullCount > 1)
    for _, term in ipairs({'aNiCaL sQu', 'zzz no pet zzz'}) do
        C_PetJournal.SetSearchFilter(term)
        local filteredCount = C_PetJournal.GetNumPets()
        assert(filteredCount < fullCount)
        C_PetJournal.ClearSearchFilter()
        assert(C_PetJournal.GetNumPets() == fullCount)
    end
"#;

#[test]
fn clear_pet_search_restores_catalog_after_each_term() {
    WowLuaEnv::new().unwrap().exec(CLEAR_SEARCH).unwrap();
}

const MOUNT_TYPES: &str = r#"
    local all = C_MountJournal.GetNumDisplayedMounts()
    assert(all > 0)
    C_MountJournal.SetAllTypeFilters(false)
    assert(C_MountJournal.GetNumDisplayedMounts() == 0)
    for index = 1, 5 do assert(not C_MountJournal.IsTypeChecked(index)) end
    C_MountJournal.SetAllTypeFilters(true)
    assert(C_MountJournal.GetNumDisplayedMounts() == all)
    for index = 1, 5 do assert(C_MountJournal.IsTypeChecked(index)) end
"#;

#[test]
fn mount_type_bulk_filter_hides_and_restores_catalog_rows() {
    WowLuaEnv::new().unwrap().exec(MOUNT_TYPES).unwrap();
}

const SPELL_SLOTS: &str = r#"
    local sets = Enum.ActionBarSet
    assert(C_ActionBar.HasSpellActionButtons(853, sets.Mkb))
    assert(not C_ActionBar.HasSpellActionButtons(853, sets.Gamepad))
    assert(C_ActionBar.HasSpellActionButtons(19750, sets.Gamepad))
    assert(not C_ActionBar.HasSpellActionButtons(19750, sets.Mkb))
    assert(C_ActionBar.HasSpellActionButtons(853) and C_ActionBar.HasSpellActionButtons(19750))
    assert(not C_ActionBar.HasSpellActionButtons(853, sets.None))
    assert(#C_ActionBar.FindSpellActionButtons(19750, sets.Mkb) == 0)
    assert(C_ActionBar.FindSpellActionButtons(19750, sets.Gamepad)[1] == 181)
"#;

#[test]
fn spell_membership_distinguishes_keyboard_and_gamepad_storage() {
    let env = WowLuaEnv::new().unwrap();
    let gamepad: i32 = env
        .eval("return C_GamepadUI.GetFirstGamepadActionStorageSlotIndex()")
        .unwrap();
    let mut sim = env.state().borrow_mut();
    sim.action_bars.clear();
    sim.action_macros.clear();
    sim.action_outfits.clear();
    sim.action_bars.insert(1, 853);
    sim.action_bars
        .insert(u32::try_from(gamepad).unwrap(), 19750);
    drop(sim);
    env.exec(SPELL_SLOTS).unwrap();
}

fn bag_item(id: u32) -> BagItem {
    BagItem {
        owned_identity: None,
        item_id: id,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    }
}

fn armor_fixture() -> WowLuaEnv {
    let env = forever_game_env();
    let mut sim = env.state().borrow_mut();
    let ordinary = sim.item_info(7005).unwrap().clone();
    for (slot, id, subclass) in [(1, 2572, 1), (2, 7930, 4)] {
        let metadata = wow_ui_sim::items::ItemInfo {
            item_class: Some(4),
            item_subclass: Some(subclass),
            inventory_type: 5,
            ..ordinary.clone()
        };
        sim.item_overrides.insert(id, metadata);
        sim.bag_items.insert((0, slot), bag_item(id));
    }
    drop(sim);
    env
}

#[test]
fn armor_preference_compares_equipment_subclass_to_character() {
    let env = armor_fixture();
    env.exec("A_Admin.SetPlayerClass(2); local cloth=ItemLocation:CreateFromBagAndSlot(0,1); local plate=ItemLocation:CreateFromBagAndSlot(0,2); assert(not IsItemPreferredArmorType(cloth)); assert(IsItemPreferredArmorType(plate))").unwrap();
    env.exec("A_Admin.SetPlayerClass(8); local cloth=ItemLocation:CreateFromBagAndSlot(0,1); local plate=ItemLocation:CreateFromBagAndSlot(0,2); assert(IsItemPreferredArmorType(cloth)); assert(not IsItemPreferredArmorType(plate))").unwrap();
}

#[test]
fn guild_achievement_query_uses_supplied_row_classification() {
    let env = WowLuaEnv::new().unwrap();
    let mut sim = env.state().borrow_mut();
    let mut rows = sim.achievements.values().cloned();
    let mut row = rows.next().expect("seeded achievement");
    drop(rows);
    row.achievement_id = 180001;
    row.is_guild = true;
    sim.achievements.insert(180001, row.clone());
    row.achievement_id = 180002;
    row.is_guild = false;
    sim.achievements.insert(180002, row);
    drop(sim);
    env.exec("assert(C_AchievementInfo.IsGuildAchievement(180001)); assert(not C_AchievementInfo.IsGuildAchievement(180002))").unwrap();
}
