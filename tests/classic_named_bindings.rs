//! `ITEM`, `MACRO` and panel bindings on the clients that load no vendor binding
//! body, after the full UI. See `docs/specs/named-binding-dispatch.md`.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::c_api::container_actions::ContainerUseRequest;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BagItem;

const HEARTHSTONE: u32 = 6948;
/// The highest known rank of Flash of Light. Mists has no ranks.
const FLASH_OF_LIGHT: u32 = if cfg!(feature = "client-mists") {
    19750
} else {
    19943
};

/// A paladin who knows Flash of Light, a carried Hearthstone and the macro `Greet`.
fn env() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.clear();
        sim.player.equipped_items.clear();
        sim.bag_items.insert((0, 3), hearthstone());
        sim.container_actions.usable_items.insert(HEARTHSTONE);
        sim.container_actions.use_requests.clear();
        sim.lua_errors.clear();
    }
    run(
        &env,
        r#"CreateMacro("Greet", "INV_Misc_QuestionMark", "/cast Flash of Light")"#,
    );
    env
}

fn hearthstone() -> BagItem {
    BagItem {
        owned_identity: Some(81),
        item_id: HEARTHSTONE,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    }
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("binding script");
}

fn press(env: &WowLuaEnv, key: &str) {
    env.send_key_press(key, None).expect("press the bound key");
}

/// The simulator models no item count or cooldown; a use is a recorded request.
fn used(env: &WowLuaEnv) -> Vec<ContainerUseRequest> {
    env.state().borrow().container_actions.use_requests.clone()
}

fn casting_spell(env: &WowLuaEnv) -> Option<u32> {
    let state = env.state().borrow();
    state.casting.as_ref().map(|cast| cast.spell_id)
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn bound_item_is_used() {
    let env = env();
    run(&env, "SetBindingItem('F9', 'Hearthstone')");

    press(&env, "F9");

    let expected = ContainerUseRequest {
        bag: 0,
        slot: 3,
        item_id: HEARTHSTONE,
    };
    assert_eq!(used(&env), vec![expected]);
    assert_no_lua_errors(&env);
}

#[test]
fn bound_macro_casts_by_name_and_by_index() {
    for setter in [
        "SetBindingMacro('F9', 'Greet')",
        "SetBinding('F9', 'MACRO 1')",
    ] {
        let env = env();
        run(&env, setter);

        press(&env, "F9");

        assert_eq!(casting_spell(&env), Some(FLASH_OF_LIGHT), "{setter}");
        assert_no_lua_errors(&env);
    }
}

#[test]
fn missing_item_is_not_used() {
    for item in ["Hearthstone", "No Such Item"] {
        let env = env();
        env.state().borrow_mut().bag_items.clear();
        run(&env, &format!("SetBindingItem('F9', '{item}')"));

        press(&env, "F9");

        assert_eq!(used(&env), vec![], "{item}");
        assert_no_lua_errors(&env);
    }
}

#[test]
fn deleted_macro_does_nothing() {
    for setter in [
        "SetBindingMacro('F9', 'Greet')",
        "SetBinding('F9', 'MACRO 1')",
    ] {
        let env = env();
        run(&env, setter);
        run(&env, "DeleteMacro('Greet')");

        press(&env, "F9");

        assert_eq!(casting_spell(&env), None, "{setter}");
        assert_no_lua_errors(&env);
    }
}

/// Without a client binding body, the panel keys run the simulator's table.
#[test]
fn panel_keys_open_the_original_panels() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);

    press(&env, "S");
    run(
        &env,
        "assert(SpellBookFrame:IsShown() and SpellBookFrame.bookType == BOOKTYPE_SPELL)",
    );
    press(&env, "S");
    press(&env, "N");
    run(
        &env,
        "assert(PlayerTalentFrame:IsShown(), 'N opens talents')",
    );
}

#[cfg(feature = "client-mists")]
#[test]
fn profession_book_binding_opens_the_professions_tab() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    run(&env, "SetBinding('F9', 'TOGGLEPROFESSIONBOOK')");

    press(&env, "F9");

    run(
        &env,
        "assert(SpellBookFrame:IsShown() and SpellBookFrame.bookType == BOOKTYPE_PROFESSION)",
    );
}
