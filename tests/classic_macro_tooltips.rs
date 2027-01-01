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
    19943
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

/// The paladin of the start state; Era and Anniversary know all six ranks of Flash of Light.
#[cfg(not(feature = "client-wrath"))]
fn paladin() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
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

/// `Hearthstone` names the learned spell 8690 and the carried item 6948. `Shows(body)` is the
/// ID of the tooltip of a macro with `body`, or nil for the name tooltip.
fn add_hearthstone(env: &WowLuaEnv) {
    run(
        env,
        r#"
        A_Admin.LearnSpell(8690)
        A_Admin.AddBagItem(0, 1, 6948, 1)
        local id = Macro("")
        function Shows(body)
            EditMacro(id, nil, nil, body)
            return C_TooltipInfo.GetAction(201).id
        end
        "#,
    );
}

#[test]
fn a_use_line_makes_later_lines_and_a_later_directive_read_item_first() {
    let env = paladin();
    env.publish_tooltip_getters_for_tests();
    add_hearthstone(&env);
    run(
        &env,
        r##"
        assert(Shows("#showtooltip Hearthstone") == 8690)
        assert(Shows("#showtooltip Hearthstone\n/use Flash of Light") == 8690)
        assert(Shows("/use Flash of Light\n#showtooltip Hearthstone") == 6948)
        assert(Shows("#showtooltip\n/cast Hearthstone") == 8690)
        assert(Shows("#showtooltip\n/use [combat] Flash of Light\n/cast Hearthstone") == 6948)
        assert(Shows("#showtooltip\n/userandom [combat] a, b\n/cast Hearthstone") == 6948)
        "##,
    );
}

#[test]
fn each_command_reads_a_spell_an_item_or_both_in_its_own_order() {
    let env = paladin();
    env.publish_tooltip_getters_for_tests();
    add_hearthstone(&env);
    run(
        &env,
        r##"
        local function shows(command) return Shows("#showtooltip\n" .. command) end
        assert(shows("/use Hearthstone") == 6948)
        -- Wrath has no strings for this command.
        assert(shows("/usetoy Hearthstone") == (SLASH_USE_TOY1 and 8690))
        assert(shows("/castrandom Hearthstone, Pyroblast") == 8690)
        assert(shows("/userandom Hearthstone, Pyroblast") == 6948)
        assert(shows("/equip Hearthstone") == 6948 and shows("/equip Flash of Light") == nil)
        assert(shows("/equipslot 16 Hearthstone") == 6948)
        assert(shows("/equipslot 16 Flash of Light") == nil)
        -- No set has this name; the item of the name is read.
        assert(shows("/equipset Hearthstone") == 6948)
        -- A directive never names a set, and `none` stops the scan.
        assert(Shows("#showtooltip none\n/cast Flash of Light") == nil)
        assert(shows("/cast none\n/cast Flash of Light") == nil)
        "##,
    );
}

#[test]
fn command_words_are_the_slash_strings_in_any_letter_case() {
    let env = paladin();
    env.publish_tooltip_getters_for_tests();
    add_hearthstone(&env);
    run(
        &env,
        r##"
        local function shows(command) return Shows("#showtooltip\n" .. command) end
        assert(shows("/CAST Flash of Light") == FLASH)
        assert(shows("/Spell Flash of Light") == FLASH)
        assert(shows("/eq Hearthstone") == 6948)
        assert(shows("/casting Flash of Light") == nil)
        -- The strings of the client are the only words; the first empty one ends a list.
        SLASH_CAST1, SLASH_CAST2 = "/Zaubern", ""
        assert(shows("/zaubern Flash of Light") == FLASH)
        assert(shows("/cast Flash of Light") == nil)
        -- `#show` and `tooltip` are case-sensitive.
        assert(Shows("#SHOWTOOLTIP Flash of Light") == nil)
        "##,
    );
}

#[test]
fn set_action_returns_true_while_a_cooldown_or_a_recharge_counts_down() {
    use wow_ui_sim::c_api::charge_state::SpellChargeState;

    let env = paladin();
    env.publish_tooltip_getters_for_tests();
    run(&env, r##"Macro("#showtooltip Flash of Light")"##);
    {
        let mut sim = env.state().borrow_mut();
        let now = sim.clock_elapsed().as_secs_f64();
        sim.gcd = Some((now, 1.5));
    }
    run(
        &env,
        "assert(Hover() == true, 'INFERRED: the global cooldown alone counts')",
    );
    env.state().borrow_mut().gcd = None;
    run(&env, "assert(Hover() == false)");
    run(
        &env,
        "A_Admin.SetSpellCooldown(FLASH, 30) assert(Hover() == true)",
    );
    run(
        &env,
        "A_Admin.SetSpellCooldown(FLASH, 0) assert(Hover() == false)",
    );
    let charge = SpellChargeState {
        current_charges: 1,
        max_charges: 2,
        recharge_start: env.state().borrow().clock_elapsed().as_secs_f64(),
        recharge_duration: 30.0,
        charge_mod_rate: 1.0,
    };
    env.state()
        .borrow_mut()
        .spell_charges
        .insert(FLASH_OF_LIGHT, charge);
    run(&env, "assert(Hover() == true)");
    run(
        &env,
        r##"
        EditMacro("Heal", nil, nil, "#showtooltip item:6948")
        assert(Hover() == false)
        A_Admin.SetItemCooldown(6948, 30)
        assert(Hover() == true)
        "##,
    );
}

#[test]
fn a_directive_with_a_name_wins_over_the_command_lines() {
    let env = paladin();
    env.publish_tooltip_getters_for_tests();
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
    env.publish_tooltip_getters_for_tests();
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
    env.publish_tooltip_getters_for_tests();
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
    env.publish_tooltip_getters_for_tests();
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

/// Clean room answer 248: the spell of a collected mount is a known name on the original
/// clients too, and no book spell. Wrath has the mounts of its companion list only; this
/// test puts Brown Horse on it and not Invincible, which is collected too.
#[test]
fn a_collected_mount_is_a_known_name_and_no_book_spell() {
    let env = paladin();
    env.publish_tooltip_getters_for_tests();
    #[cfg(feature = "client-wrath")]
    env.state()
        .borrow_mut()
        .wrath_legacy
        .eligible_mounts
        .insert(6);
    run(
        &env,
        r##"
        Macro("#showtooltip\n/cast Brown Horse")
        assert(ShownId() == 458, tostring(ShownId()))
        assert(not C_SpellBook.IsSpellInSpellBook(458))
        A_Admin.UncollectMount(6)
        AssertNameOnly()
        A_Admin.CollectMount(6)
        assert(ShownId() == 458, tostring(ShownId()))
        EditMacro("Heal", nil, nil, "#showtooltip\n/cast Invincible")
        "##,
    );
    // Era and Anniversary do not have the spell.
    if cfg!(any(feature = "client-wrath", vanilla_client_api)) {
        run(&env, "AssertNameOnly()");
    } else {
        run(&env, "assert(ShownId() == 72286, tostring(ShownId()))");
    }
}

#[test]
fn slots_random_lists_and_sequences_name_their_target() {
    let env = paladin();
    env.publish_tooltip_getters_for_tests();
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
    env.publish_tooltip_getters_for_tests();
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
    env.publish_tooltip_getters_for_tests();
    run(
        &env,
        r##"
        local id = Macro("#showtooltip Flash of Light")
        -- Not re-evaluated and nothing counts down.
        assert(select("#", Hover()) == 1 and Hover() == false)
        local name, spell = GameTooltip:GetSpell()
        assert(name == "Flash of Light" and spell == FLASH, tostring(spell))
        assert(select("#", GameTooltip:GetItem()) == 0)

        EditMacro(id, nil, nil, "#showtooltip item:6948")
        assert(Hover() == false)
        local item, link = GameTooltip:GetItem()
        assert(item == "Hearthstone" and link:find("item:6948"), tostring(link))
        assert(select("#", GameTooltip:GetSpell()) == 0)

        EditMacro(id, nil, nil, "/cast Flash of Light")
        assert(Hover() == false)
        assert(select("#", GameTooltip:GetSpell()) == 0)
        assert(select("#", GameTooltip:GetItem()) == 0)
        -- Two values: the clients without the Retail API never name what the macro shows.
        assert(select("#", GetActionInfo(201)) == 2)
        assert(GetActionInfo(201) == "macro" and select(2, GetActionInfo(201)) == id)
        "##,
    );
}

#[test]
fn plain_spell_and_item_slots_give_the_values_of_get_spell_and_get_item() {
    use wow_ui_sim::lua_api::state::CollectionAction;

    let env = paladin();
    env.publish_tooltip_getters_for_tests();
    {
        let mut sim = env.state().borrow_mut();
        sim.action_bars.remove(&204);
        sim.action_collections
            .insert(203, CollectionAction::Item(6948));
    }
    run(
        &env,
        r##"
        A_Admin.SetActionSlot(202, FLASH)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        local function set(slot)
            assert(select("#", GameTooltip:SetAction(slot)) == 1)
            return GameTooltip:SetAction(slot)
        end
        assert(set(202) == false)
        local name, spell = GameTooltip:GetSpell()
        assert(name == "Flash of Light" and spell == FLASH, tostring(spell))
        assert(select("#", GameTooltip:GetItem()) == 0)

        assert(set(203) == false)
        local item, link = GameTooltip:GetItem()
        assert(item == "Hearthstone" and link:find("item:6948", 1, true), tostring(link))
        assert(select("#", GameTooltip:GetSpell()) == 0)

        A_Admin.SetSpellCooldown(FLASH, 30)
        assert(set(202) == true)
        A_Admin.SetItemCooldown(6948, 30)
        assert(set(203) == true)
        assert(select("#", GameTooltip:SetAction(204)) == 0)
        "##,
    );
}

#[test]
fn the_attack_action_shows_the_attack_text_and_no_spell() {
    let env = paladin();
    env.publish_tooltip_getters_for_tests();
    run(
        &env,
        r##"
        A_Admin.SetActionSlot(202, 6603)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:SetAction(202) == false)
        assert(select("#", GameTooltip:GetSpell()) == 0)
        local lines = C_TooltipInfo.GetAction(202).lines
        assert(#lines == 1 and lines[1].leftText == ATTACK, tostring(lines[1].leftText))
        "##,
    );
}

/// VERIFIED (answer 399): only a slot has the `ATTACK` line.
#[cfg(feature = "client-mists")]
#[test]
fn the_attack_spell_by_id_shows_its_name_and_its_text() {
    let env = paladin();
    env.publish_tooltip_getters_for_tests();
    run(
        &env,
        r##"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetSpellByID(6603)
        assert(GameTooltip:NumLines() == 2, GameTooltip:NumLines())
        assert(GameTooltipTextLeft1:GetText() == GetSpellInfo(6603))
        assert(GameTooltipTextLeft2:GetText() == C_Spell.GetSpellDescription(6603))
        "##,
    );
}

#[test]
fn a_macro_shows_the_attack_text_also_without_a_directive() {
    let env = paladin();
    env.publish_tooltip_getters_for_tests();
    let name = if cfg!(any(feature = "client-wrath", feature = "client-mists")) {
        "Auto Attack"
    } else {
        "Attack"
    };
    run(&env, &format!("ATTACK_NAME = '{name}'"));
    run(
        &env,
        r##"
        for _, body in ipairs({"/cast " .. ATTACK_NAME, "#showtooltip\n/cast [combat] x; " .. ATTACK_NAME}) do
            Macro(body)
            assert(Hover() == false, body)
            assert(select("#", GameTooltip:GetSpell()) == 0, body)
            local lines = C_TooltipInfo.GetAction(201).lines
            assert(#lines == 1 and lines[1].leftText == ATTACK, tostring(lines[1].leftText))
        end
        "##,
    );
}

#[cfg(feature = "client-mists")]
#[test]
fn an_equipment_set_returns_true_only_when_it_is_re_evaluated() {
    let env = paladin();
    env.publish_tooltip_getters_for_tests();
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
