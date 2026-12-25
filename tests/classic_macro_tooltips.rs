//! Macro action tooltips, icons and `GameTooltip` values of the original clients.
//! See `docs/specs/macro-action-showtooltip.md`.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[cfg(feature = "client-wrath")]
use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(feature = "client-wrath"))]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

/// The highest known rank of Flash of Light. Mists has no ranks.
const FLASH_OF_LIGHT: u32 = if cfg!(feature = "client-wrath") {
    27137
} else if cfg!(feature = "client-mists") {
    19750
} else {
    19939
};

/// `Macro` puts the macro `Heal` with the question mark icon on action slot 201.
const HELPERS: &str = r#"
    function Macro(body, icon)
        local id = CreateMacro("Heal", icon or "134400", body, false)
        A_Admin.SetMacroActionSlot(201, id)
        return id
    end
    function Hover()
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        return GameTooltip:SetAction(201)
    end
    function ShownId()
        return C_TooltipInfo.GetAction(201).id
    end
    function AssertNameOnly()
        local data = C_TooltipInfo.GetAction(201)
        assert(data.type == 25 and #data.lines == 1, "name tooltip: " .. tostring(data.type))
        assert(data.lines[1].leftText == "Heal", tostring(data.lines[1].leftText))
    end
"#;

/// A level 70 human paladin.
#[cfg(feature = "client-wrath")]
fn paladin() -> common::LockedEnv {
    let env = common::action_bar_fixture::wrath_env();
    run(
        &env,
        "A_Admin.SetPlayerRace(0) A_Admin.SetPlayerClass(2) A_Admin.SetPlayerLevel(70)",
    );
    prepare(&env);
    env
}

/// A paladin; Era and Anniversary know two ranks of Flash of Light.
#[cfg(not(feature = "client-wrath"))]
fn paladin() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    if !cfg!(feature = "client-mists") {
        run(&env, "A_Admin.LearnSpell(19939) A_Admin.LearnSpell(19750)");
    }
    prepare(&env);
    env
}

fn prepare(env: &WowLuaEnv) {
    env.state().borrow_mut().macros.clear();
    run(env, HELPERS);
    run(env, &format!("FLASH = {FLASH_OF_LIGHT}"));
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("macro tooltip script");
}

#[test]
fn a_directive_with_a_name_wins_over_the_command_lines() {
    let env = paladin();
    run(
        &env,
        r##"
        local id = Macro("#showtooltip Flash of Light\n/cast Pyroblast")
        assert(ShownId() == FLASH, tostring(ShownId()))
        EditMacro(id, nil, nil, "#showtooltip item:6948\n/cast Flash of Light")
        assert(ShownId() == 6948, tostring(ShownId()))
        "##,
    );
}

#[test]
fn show_and_a_macro_without_a_directive_give_the_name() {
    let env = paladin();
    run(
        &env,
        r##"
        local id = Macro("#show Flash of Light\n/cast Flash of Light")
        AssertNameOnly()
        EditMacro(id, nil, nil, "/cast Flash of Light")
        AssertNameOnly()
        assert(Hover() == false and GameTooltip:IsShown())
        local r, g, b = GameTooltipTextLeft1:GetTextColor()
        local highlight = HIGHLIGHT_FONT_COLOR
        assert(math.abs(r - highlight.r) < 0.01, r)
        assert(math.abs(g - highlight.g) < 0.01, g)
        assert(math.abs(b - highlight.b) < 0.01, b)
        "##,
    );
}

#[test]
fn a_directive_without_text_reads_the_first_command_that_passes() {
    let env = paladin();
    run(
        &env,
        r##"
        Macro("#showtooltip\n/use [combat] item:6948\n/cast Flash of Light")
        assert(ShownId() == FLASH, tostring(ShownId()))
        "##,
    );
    env.state().borrow_mut().player.in_combat = true;
    run(&env, "assert(ShownId() == 6948, tostring(ShownId()))");
}

#[test]
fn an_unknown_spell_gives_the_name_without_a_later_line() {
    let env = paladin();
    run(
        &env,
        r##"
        local id = Macro("#showtooltip\n/cast Pyroblast\n/cast Flash of Light")
        AssertNameOnly()
        EditMacro(id, nil, nil, "#showtooltip Pyroblast\n/cast Flash of Light")
        AssertNameOnly()
        assert(Hover() == false)
        "##,
    );
}

#[test]
fn slots_random_lists_and_sequences_name_their_target() {
    let env = paladin();
    run(
        &env,
        r##"
        A_Admin.AddBagItem(0, 1, 6948, 1)
        local id = Macro("#showtooltip\n/use 0 1")
        assert(ShownId() == 6948, "bag slot: " .. tostring(ShownId()))
        EditMacro(id, nil, nil, "#showtooltip\n/castrandom Flash of Light, Pyroblast")
        assert(ShownId() == FLASH, "castrandom: " .. tostring(ShownId()))
        EditMacro(id, nil, nil, "#showtooltip\n/castsequence Flash of Light, Pyroblast")
        assert(ShownId() == FLASH, "castsequence: " .. tostring(ShownId()))
        "##,
    );
}

#[test]
fn only_the_question_mark_icon_follows_the_result() {
    let env = paladin();
    run(
        &env,
        r##"
        A_Admin.SetActionSlot(202, FLASH)
        local spellIcon = assert(GetActionTexture(202))
        local id = Macro("/cast Flash of Light")
        assert(GetActionTexture(201) == spellIcon, tostring(GetActionTexture(201)))
        local chosen = "Interface\\Icons\\Spell_Fire_Fireball"
        EditMacro(id, nil, chosen, "#showtooltip\n/cast Flash of Light")
        assert(GetActionTexture(201) == chosen, tostring(GetActionTexture(201)))
        "##,
    );
}

#[test]
fn the_tooltip_methods_return_the_values_of_the_result() {
    let env = paladin();
    run(
        &env,
        r##"
        local id = Macro("#showtooltip Flash of Light")
        assert(select("#", Hover()) == 1 and Hover() == true)
        local name, spell = GameTooltip:GetSpell()
        assert(name == "Flash of Light" and spell == FLASH, tostring(spell))
        assert(select("#", GameTooltip:GetItem()) == 0)

        EditMacro(id, nil, nil, "#showtooltip item:6948")
        assert(Hover() == true)
        local item, link = GameTooltip:GetItem()
        assert(item == "Hearthstone" and link:find("item:6948"), tostring(link))
        assert(select("#", GameTooltip:GetSpell()) == 0)

        EditMacro(id, nil, nil, "/cast Flash of Light")
        assert(Hover() == false)
        assert(select("#", GameTooltip:GetSpell()) == 0)
        assert(select("#", GameTooltip:GetItem()) == 0)
        assert(GetActionInfo(201) == "macro" and select(2, GetActionInfo(201)) == id)
        "##,
    );
}

#[cfg(feature = "client-mists")]
#[test]
fn an_equipment_set_returns_true_only_when_it_is_re_evaluated() {
    let env = paladin();
    run(
        &env,
        r##"
        A_Admin.EquipItem(1, 12640)
        C_EquipmentSet.CreateEquipmentSet("Tank", 132089)
        local set = C_EquipmentSet.GetEquipmentSetID("Tank")
        local id = Macro("#showtooltip\n/equipset Tank")
        assert(ShownId() == set, tostring(ShownId()))
        assert(Hover() == false)
        EditMacro(id, nil, nil, "#showtooltip\n/equipset [nocombat] Tank")
        assert(Hover() == true)
        "##,
    );
}
