#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

fn load_game_addons(env: &WowLuaEnv) {
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![common::blizzard_ui_dir()];
    common::supply_empty_forever_spellbook_outfits(env);
    common::load_game_startup_inventory(env);
}

fn assert_original_spellbook_world_boundary(env: &WowLuaEnv) {
    env.exec(
        r#"
        C_AddOns.LoadAddOn("Blizzard_PlayerSpells")
        local book = PlayerSpellsFrame.SpellBookFrame
        assert(not book:IsEventRegistered("LEARNED_SPELL_IN_SKILL_LINE"),
            "original OnLoad must defer world-only events before entry")
        book:HookScript("OnEvent", function(self, event)
            if event == "PLAYER_ENTERING_WORLD" then
                self.worldEntryObserved = IsPlayerInWorld()
            end
        end)
    "#,
    )
    .expect("load-time original spellbook consumer");
    wow_ui_sim::startup::settle_headless_startup(env);
    env.exec(
        r#"
        local book = PlayerSpellsFrame.SpellBookFrame
        assert(book.worldEntryObserved == true, "world state must be true inside entry handler")
        assert(book:IsEventRegistered("LEARNED_SPELL_IN_SKILL_LINE"),
            "original entry handler must register world-only events")
    "#,
    )
    .expect("world-entry original spellbook consumer");
}

#[test]
fn original_spellbook_defers_world_events_until_world_entry() {
    test_timeout! {
        let mut env = WowLuaEnv::new().expect("Lua environment");
        load_game_addons(&env);
        assert_original_spellbook_world_boundary(&env);
        env.exec("ReloadUI()").expect("request reload");
        assert!(env.service_reload(&mut None).expect("reconstruct UI"));
        load_game_addons(&env);
        assert_original_spellbook_world_boundary(&env);
    }
}
