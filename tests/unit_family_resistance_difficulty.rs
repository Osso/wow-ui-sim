//! Pet family, resistances, creature difficulty and free-for-all flag in the frames that show them.
//! See `docs/specs/unit-family-resistance-difficulty.md`.

use crate::common::panel_fixtures::started_panel_env;
use wow_ui_sim::lua_api::WowLuaEnv;

const GIVE_WOLF: &str = r#"
    A_Admin.SetPet({ icon = "icon", name = "Rex", level = 12, healthMax = 400, creatureFamilyID = 1 })
"#;

#[test]
fn a_supplied_pet_has_a_family() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(UnitCreatureFamily('pet') == nil and UnitCreatureFamily('player') == nil)")
        .unwrap();
    env.exec(GIVE_WOLF).unwrap();
    let family = if cfg!(feature = "client-wrath") {
        "local name = UnitCreatureFamily('pet') assert(name == 'Wolf', name)"
    } else {
        "local name, id = UnitCreatureFamily('pet') assert(name == 'Wolf' and id == 1, name)"
    };
    env.exec(family).unwrap();
    env.exec(
        "assert(not pcall(A_Admin.SetPet, {icon='i', name='x', level=1, healthMax=1, creatureFamilyID=9999}))",
    )
    .unwrap();
}

#[cfg(any(classic_client_api, feature = "client-wrath"))]
#[test]
fn the_pet_page_shows_the_family() {
    let env = started_panel_env();
    env.exec(GIVE_WOLF).unwrap();
    env.exec(
        r#"
        PetPaperDollFrame_Update()
        assert(PetLevelText:GetText():find("Wolf", 1, true), PetLevelText:GetText())
        "#,
    )
    .unwrap();
}

/// 812 has 15 nature; 10555 has -50 fire.
#[cfg(any(vanilla_client_api, feature = "client-wrath"))]
#[test]
fn the_character_page_shows_the_resistances_of_the_items() {
    use wow_ui_sim::lua_api::state::EquippedItem;

    let env = started_panel_env();
    {
        let state = env.state();
        let equipped = &mut state.borrow_mut().player.equipped_items;
        equipped.clear();
        equipped.insert(16, EquippedItem::new(812));
        equipped.insert(1, EquippedItem::new(10555));
    }
    env.exec(
        r#"
        PaperDollFrame_SetResistances()
        local function text(school)
            for index = 1, NUM_RESISTANCE_TYPES do
                if _G["MagicResFrame"..index]:GetID() == school then
                    return _G["MagicResText"..index]:GetText()
                end
            end
        end
        assert(text(2) == RED_FONT_COLOR_CODE.."-50"..FONT_COLOR_CODE_CLOSE, text(2))
        local base, total, positive, negative = UnitResistance("player", 3)
        assert(positive == 15 and negative == -50 and total == base - 35)
        assert(select(2, UnitResistance("player", 0)) == select(2, UnitArmor("player")))
        "#,
    )
    .unwrap();
}

#[cfg(any(vanilla_client_api, feature = "client-wowforever"))]
#[test]
fn a_dwarf_resists_frost() {
    const DWARF: usize = 2;

    let env = WowLuaEnv::new().unwrap();
    {
        let player = &mut env.state().borrow_mut().player;
        player.race_index = DWARF;
        player.equipped_items.clear();
    }
    env.exec(
        r#"
        assert(select(2, UnitRace("player")) == "Dwarf")
        local base, total = UnitResistance("player", 4)
        assert(base == 10 and total == 10, base)
        assert(UnitResistance("player", 2) == 0)
        "#,
    )
    .unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn the_level_of_an_enemy_has_the_color_of_its_difficulty() {
    let env = started_panel_env();
    env.exec(
        r#"
        local text = TargetFrame.TargetFrameContent.TargetFrameContentMain.LevelText
        local level = UnitLevel("player")
        local function check(difference, difficulty)
            A_Admin.SetTarget("Enemy", level + difference, 1, true)
            local found = C_PlayerInfo.GetContentDifficultyCreatureForPlayer("target")
            assert(found == Enum.RelativeContentDifficulty[difficulty], difficulty)
            if difference >= 0 then
                local color, red, green = GetDifficultyColor(found), text:GetVertexColor()
                assert(math.abs(red - color.r) < 0.01 and math.abs(green - color.g) < 0.01, difficulty)
            end
        end
        check(0, "Fair")
        check(3, "Difficult")
        check(5, "Impossible")
        check(-3, "Easy")
        check(-9, "Trivial")
        A_Admin.SetTarget("Boss", -1, 1, true)
        assert(C_PlayerInfo.GetContentDifficultyCreatureForPlayer("target")
            == Enum.RelativeContentDifficulty.Impossible)
        "#,
    )
    .unwrap();
}

#[test]
fn a_free_for_all_zone_marks_the_group() {
    let env = started_panel_env();
    env.exec(
        r#"
        local events = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("UNIT_FACTION")
        listener:SetScript("OnEvent", function(_, _, unit) events[#events + 1] = unit end)
        A_Admin.SetPartySize(2)
        assert(not UnitIsPVPFreeForAll("player"))
        A_Admin.SetZonePVP("arena")
        assert(events[1] == "player" and events[2] == "party1", events[1])
        assert(UnitIsPVPFreeForAll("player") and UnitIsPVPFreeForAll("party1"))
        assert(not UnitIsPVPFreeForAll("target"))
        local player = PlayerPVPIcon
        if player then
            assert(player:IsShown(), "the player frame shows the free-for-all icon")
        end
        A_Admin.SetZonePVP("contested")
        assert(not UnitIsPVPFreeForAll("player"))
        "#,
    )
    .unwrap();
}
