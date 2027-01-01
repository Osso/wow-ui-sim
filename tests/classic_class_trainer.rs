//! The original ClassTrainerFrame teaches the class spells of the client
//! tables. Levels and ranks come from those tables; prices are inferred
//! (twelve copper for each square of the level).
#![cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;

/// Holy Light Rank 2 is a level 6 spell.
const HOLY_LIGHT_2: u32 = 639;
const HOLY_LIGHT_2_COST: i64 = 6 * 6 * 12;
/// Aimed Shot Rank 1 is a talent.
const AIMED_SHOT_1: u32 = 19434;

/// The learned event of Holy Light Rank 2. Its skill line is Holy, the second one after
/// General; on Wrath it is the second tab of the stock spellbook.
const LEARNED: (&str, &str) = if cfg!(feature = "client-wrath") {
    ("LEARNED_SPELL_IN_TAB", "2")
} else {
    ("LEARNED_SPELL_IN_SKILL_LINE", "639,2,false")
};

fn open_trainer(money: i64) -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    {
        let mut sim = env.state().borrow_mut();
        sim.lua_errors.clear();
        sim.player.money = money;
        // The Wrath character starts with every rank.
        sim.known_spells.clear();
    }
    run(
        &env,
        r#"
        A_Admin.OpenTrainer("Class")
        assert(ClassTrainerFrame:IsVisible(), "trainer window opens")
        function serviceIndex(name, rank)
            for index = 1, GetNumTrainerServices() do
                local serviceName, subText = GetTrainerServiceInfo(index)
                if serviceName == name and subText == rank then return index end
            end
        end
        function knownInTabs()
            local count = 0
            for tab = 1, GetNumSpellTabs() do count = count + select(4, GetSpellTabInfo(tab)) end
            return count
        end
        function selectService(name, rank)
            ClassTrainerFrame.showSkillDetails = 1
            ClassTrainer_SetSelection(assert(serviceIndex(name, rank), name))
            ClassTrainerFrame_Update()
        end
    "#,
    );
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("trainer script");
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "Lua errors: {errors:?}");
}

#[test]
fn trainer_lists_the_class_spells_under_skill_line_headers() {
    let env = open_trainer(0);
    run(
        &env,
        r#"
        assert(not IsTradeskillTrainer())
        local name, _, kind = GetTrainerServiceInfo(1)
        assert(name == "Holy" and kind == "header", name)
        assert(select(3, GetTrainerServiceInfo(serviceIndex("Holy Light", "Rank 2"))) == "available")
        assert(select(3, GetTrainerServiceInfo(serviceIndex("Holy Light", "Rank 3"))) == "unavailable")
        selectService("Holy Light", "Rank 3")
        assert(GetTrainerServiceLevelReq(GetTrainerSelectionIndex()) == 14)
        assert(ClassTrainerSkillRequirements:GetText():find("Holy Light (Rank 2)", 1, true))
    "#,
    );
    assert_no_lua_errors(&env);
}

/// The amounts depend on the level of the character. Wrath has no `breakUpLargeNumbers`.
#[test]
fn the_description_has_the_amounts_and_the_digit_groups_of_the_spell_text() {
    let env = open_trainer(0);
    let digits = if cfg!(feature = "client-wrath") {
        "%d%d%d%d"
    } else {
        env.exec("SetCVar('breakUpLargeNumbers', '1')").unwrap();
        "%d,%d%d%d"
    };
    env.exec(&format!("AMOUNTS = '{digits} to {digits}%.$'"))
        .unwrap();
    run(
        &env,
        r#"
        selectService("Holy Light", "Rank 8")
        local index = GetTrainerSelectionIndex()
        local text = GetTrainerServiceDescription(index)
        assert(text:find("^Heals a friendly target for " .. AMOUNTS), text)
        assert(ClassTrainerSkillDescription:GetText() == text)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetTrainerService(index)
        assert(GameTooltipTextLeft2:GetText() == text, GameTooltipTextLeft2:GetText())
    "#,
    );
}

/// Opens the trainer of a class with every service in the list.
fn open_trainer_of(class: u32) -> WowLuaEnv {
    let env = open_trainer(0);
    env.exec(&format!(
        r#"
        CloseTrainer()
        A_Admin.SetPlayerClass({class})
        A_Admin.OpenTrainer("Class")
        SetTrainerServiceTypeFilter("unavailable", 1)
        SetTrainerServiceTypeFilter("used", 1)
        "#
    ))
    .unwrap();
    env
}

/// On Wrath the texts need the weapon damage of the character. The level of Mind Soothe is a value
/// of the spell.
#[test]
fn a_description_has_the_value_of_the_spell_or_a_question_mark() {
    let cases: &[(u32, &str, &str, &str)] = if cfg!(feature = "client-wrath") {
        &[
            (
                1,
                "Rend",
                "Rank 2",
                "plus an additional %d+ %(based on weapon damage%)",
            ),
            (4, "Deadly Throw", "Rank 1", "5 points: %d+ %- %d+ damage"),
        ]
    } else {
        &[(5, "Mind Soothe", "Rank 2", "targets level 55 or lower%.")]
    };
    for (class, name, rank, pattern) in cases {
        let env = open_trainer_of(*class);
        env.exec(&format!(
            r#"
            local text = GetTrainerServiceDescription(assert(serviceIndex("{name}", "{rank}")))
            assert(text:find("{pattern}") and not text:find("?", 1, true), text)
            "#
        ))
        .unwrap();
    }
}

/// `SkillLineAbility` has no class for these ranks. The trainer has the ranks of Aimed Shot when the
/// character has the talent.
#[test]
fn trainer_teaches_the_ranks_that_the_tables_give_to_no_class() {
    let env = open_trainer_of(3);
    run(&env, r#"assert(not serviceIndex("Aimed Shot", "Rank 2"))"#);
    env.state().borrow_mut().known_spells.insert(AIMED_SHOT_1);
    run(
        &env,
        r#"
        ClassTrainerFrame_Update()
        for rank = 2, 6 do assert(serviceIndex("Aimed Shot", "Rank " .. rank), rank) end
        local text = GetTrainerServiceDescription(serviceIndex("Aimed Shot", "Rank 2"))
        assert(text:find("^An aimed shot that increases ranged damage by %d+"), text)
    "#,
    );
}

/// The tables give these spells to no class.
#[test]
fn trainer_teaches_the_spells_that_only_a_later_client_gives_to_the_class() {
    let cases: &[(u32, &[(&str, &str, u32)])] = if cfg!(feature = "client-wrath") {
        &[
            (8, &[("Spellsteal", "", 70), ("Invisibility", "", 68)]),
            (
                7,
                &[
                    ("Hex", "", 80),
                    ("Water Shield", "Rank 2", 28),
                    ("Cure Toxins", "", 16),
                ],
            ),
            (11, &[("Revive", "Rank 7", 80)]),
        ]
    } else {
        &[
            (11, &[("Innervate", "", 40)]),
            (7, &[("Tranquil Air Totem", "", 50)]),
        ]
    };
    for (class, spells) in cases {
        let env = open_trainer_of(*class);
        for (name, rank, level) in *spells {
            run(
                &env,
                &format!(
                    r#"
                    local index = assert(serviceIndex("{name}", "{rank}"), "{name}")
                    assert(GetTrainerServiceLevelReq(index) == {level}, GetTrainerServiceLevelReq(index))
                    assert(GetTrainerServiceDescription(index) ~= "", "{name} has a text")
                    "#
                ),
            );
        }
        env.exec(r#"assert(not serviceIndex("Felfire", ""))"#)
            .unwrap();
        assert_no_lua_errors(&env);
    }
}

/// Hurricane Rank 5 is the channeled spell 48467, not the damage spell 48466 that it triggers.
#[cfg(feature = "client-wrath")]
#[test]
fn trainer_teaches_the_channeled_hurricane() {
    let env = open_trainer_of(11);
    run(
        &env,
        r#"
        local text = GetTrainerServiceDescription(assert(serviceIndex("Hurricane", "Rank 5")))
        assert(text:find("causing %d+ Nature damage to enemies every 1 sec"), text)
        assert(text:find("Druid must channel", 1, true), text)
    "#,
    );
}

/// The spell tables hold helper spells with the name of a class spell: with its rank, without a rank (19993 on Era),
/// or with a rank that the class spell does not have (20185 on Wrath).
#[test]
fn trainer_lists_each_spell_rank_once() {
    let env = open_trainer(0);
    run(
        &env,
        r#"
        local seen = {}
        for index = 1, GetNumTrainerServices() do
            local name, subText, kind = GetTrainerServiceInfo(index)
            local key = name .. ":" .. (subText or "")
            assert(kind == "header" or not seen[key], key)
            seen[key] = true
        end
        assert(seen["Holy Light:Rank 2"])
        assert(seen["Flash of Light:Rank 1"] and not seen["Flash of Light:"])
        assert(not seen["Judgement of Light:Rank 1"])
    "#,
    );
}

#[test]
fn the_trainer_greets_and_knows_the_points_of_the_character() {
    let env = open_trainer(0);
    run(
        &env,
        r#"
        A_Admin.SetTrainerGreeting("Well met.")
        ClassTrainerFrame_Update()
        assert(ClassTrainerGreetingText:GetText() == "Well met.")
        assert(IsTrainerServiceLearnSpell(1) == nil)
        assert(IsTrainerServiceLearnSpell(serviceIndex("Holy Light", "Rank 2")) == 1)
        assert(GetNumPrimaryProfessions() == 2)
        local talents, places = UnitCharacterPoints("player")
        assert(talents == GetUnspentTalentPoints() and places == 0)
    "#,
    );
    env.state()
        .borrow_mut()
        .crafting
        .unlearned_profession_ids
        .insert(186);
    run(
        &env,
        r#"
        assert(GetNumPrimaryProfessions() == 1 and select(2, UnitCharacterPoints("player")) == 1)
    "#,
    );
}

#[cfg(feature = "client-wrath")]
#[test]
fn a_step_is_in_the_requirements() {
    let env = open_trainer(0);
    run(
        &env,
        r#"
        A_Admin.SetTrainerStep("The Tome of Divinity", false)
        selectService("Holy Light", "Rank 2")
        local text = ClassTrainerSkillRequirements:GetText()
        assert(text:find(TRAINER_REQ_ABILITY_RED:format("The Tome of Divinity"), 1, true), text)
    "#,
    );
}

#[test]
fn buying_a_spell_takes_money_and_adds_it_to_the_spellbook() {
    let env = open_trainer(10_000);
    run(
        &env,
        r#"
        changed = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("SPELLS_CHANGED")
        listener:SetScript("OnEvent", function() changed = changed + 1 end)
        local before = knownInTabs()
        selectService("Holy Light", "Rank 2")
        ClassTrainerTrainButton:Click()
        assert(changed == 1)
        assert(knownInTabs() == before + 1)
        assert(C_SpellBook.IsSpellKnown(639))
        assert(not serviceIndex("Holy Light", "Rank 2"), "used services are hidden")
        assert(select(3, GetTrainerServiceInfo(serviceIndex("Holy Light", "Rank 3"))) == "available")
    "#,
    );
    let sim = env.state().borrow();
    assert_eq!(sim.player.money, 10_000 - HOLY_LIGHT_2_COST);
    assert!(sim.known_spells.contains(&HOLY_LIGHT_2));
    drop(sim);
    assert_no_lua_errors(&env);
}

#[test]
fn trainer_refuses_a_spell_above_the_money() {
    let env = open_trainer(0);
    run(
        &env,
        r#"
        selectService("Holy Light", "Rank 2")
        BuyTrainerService(GetTrainerSelectionIndex())
        assert(not C_SpellBook.IsSpellKnown(639))
    "#,
    );
    assert_no_lua_errors(&env);
}

/// Vanilla and TBC list the learned spell in the tab of its skill line.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn the_spellbook_shows_the_learned_spell() {
    let env = open_trainer(10_000);
    run(
        &env,
        r#"
        selectService("Holy Light", "Rank 2")
        ClassTrainerTrainButton:Click()
        HideUIPanel(ClassTrainerFrame)
        ToggleSpellBook("spell")
        -- Holy is the second tab, after General with the spells that open a profession window.
        local slot = select(3, GetSpellTabInfo(2)) + 1
        SpellBookSkillLineTab2:Click()
        assert(SpellButton1SpellName:GetText() == "Holy Light")
        assert(SpellButton1SubSpellName:GetText() == "Rank 2")
        local name, rank, spell = GetSpellBookItemName(slot, "spell")
        assert(name == "Holy Light" and rank == "Rank 2" and spell == 639)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:SetSpellBookItem(slot, "spell"))
        assert(GameTooltipTextLeft1:GetText() == "Holy Light")
        assert(select(2, GameTooltip:GetSpell()) == 639)
    "#,
    );
    assert_no_lua_errors(&env);
}

/// Records the payload of each `event` in `learned` and the action bar in `before`.
fn watch_learned_event_and_actions(env: &WowLuaEnv, event: &str) {
    run(
        env,
        &format!(
            r##"
            learned = {{}}
            local listener = CreateFrame("Frame")
            listener:RegisterEvent("{event}")
            listener:SetScript("OnEvent", function(_, _, ...)
                local parts = {{}}
                for index = 1, select("#", ...) do
                    parts[index] = tostring((select(index, ...)))
                end
                table.insert(learned, table.concat(parts, ","))
            end)
            before = {{}}
            local occupied = 0
            for slot = 1, 120 do
                before[slot] = select(2, GetActionInfo(slot))
                occupied = occupied + (before[slot] and 1 or 0)
            end
            assert(occupied > 0, "the bar has actions")
            "##
        ),
    );
}

/// A purchase takes the path of `A_Admin.LearnSpell`: the learned event names the tab of
/// the spell, and the action bar stays as it is.
#[test]
fn a_bought_spell_names_its_skill_line_and_moves_no_action() {
    let env = open_trainer(10_000);
    let (event, payload) = LEARNED;
    watch_learned_event_and_actions(&env, event);
    run(
        &env,
        &format!(
            r#"
            selectService("Holy Light", "Rank 2")
            ClassTrainerTrainButton:Click()
            assert(table.concat(learned, ";") == "{payload}", table.concat(learned, ";"))
            for slot = 1, 120 do
                assert(select(2, GetActionInfo(slot)) == before[slot], slot)
            end
            "#
        ),
    );
    assert_no_lua_errors(&env);
}

/// The first spell of a line adds its tab, and the stock spellbook flashes it.
#[test]
fn the_spellbook_adds_and_flashes_the_tab_of_the_bought_spell() {
    let env = open_trainer(10_000);
    run(
        &env,
        r#"
        assert(not SpellBookSkillLineTab2Flash:IsShown() and not SpellBookFrame.flashTabs)
        assert(GetNumSpellTabs() == 1)
        selectService("Holy Light", "Rank 2")
        ClassTrainerTrainButton:Click()
        assert(GetNumSpellTabs() == 2 and GetSpellTabInfo(2) == "Holy")
        assert(SpellBookSkillLineTab2Flash:IsShown() and SpellBookFrame.flashTabs == 1)
    "#,
    );
    assert_no_lua_errors(&env);
}
