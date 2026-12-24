//! Stock Dungeon Finder: the "Specific Dungeons" entry of the Type menu.
//! `LFDQueueFrameSpecificList_Update` indexes `LFGLockList`, which stock code fills
//! only from `LFG_LOCK_INFO_RECEIVED`, the reply to its own lock request.
#![cfg(feature = "retail-12-1-5")]

use crate::common::load_game_startup_inventory;
use crate::common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::lua_api::WowLuaEnv;

fn shipped_session() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.state().borrow_mut().populate_shipped_scenario();
    env.state().borrow_mut().addon_base_paths = vec![crate::common::blizzard_ui_dir()];
    load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

#[test]
fn specific_dungeons_menu_entry_lists_dungeons_without_lua_errors() {
    let env = shipped_session();
    clear_recorded_lua_errors(&env);

    env.exec("PVEFrame_ToggleFrame('GroupFinderFrame', LFDParentFrame)")
        .unwrap();
    wow_ui_sim::startup::run_extra_update_ticks(&env, 5);
    env.exec(
        r#"
        assert(LFDParentFrame:IsVisible(), "Dungeon Finder is not open")
        local picked
        for _, entry in LFDQueueFrame.TypeDropdown:GetMenuDescription():EnumerateElementDescriptions() do
            if entry.data == "specific" then
                entry:Pick(MenuInputContext.MouseButton, "LeftButton")
                picked = true
            end
        end
        assert(picked, "the Type menu has no Specific Dungeons entry")
        "#,
    )
    .unwrap();
    wow_ui_sim::startup::run_extra_update_ticks(&env, 5);

    let (queue_type, listed, visible_rows): (String, i32, i32) = env
        .eval(
            r#"
            local rows = 0
            LFDQueueFrame.Specific.ScrollBox:ForEachFrame(function(row)
                if row:IsVisible() then rows = rows + 1 end
            end)
            return LFDQueueFrame.type, #LFDDungeonList, rows
            "#,
        )
        .unwrap();
    assert_eq!(queue_type, "specific");
    assert!(listed > 0, "LFDDungeonList is empty");
    assert!(visible_rows > 0, "no dungeon row is visible");
    let errors = recorded_lua_errors(&env);
    assert!(errors.is_empty(), "{errors:#?}");
}
