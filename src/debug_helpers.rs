//! Debug helpers for screenshot testing (game menu inspection, etc.).

use crate::lua_api::WowLuaEnv;
use sim_loading::debug_helpers::log_game_menu_child;
use sim_loading::debug_helpers::log_game_menu_frame;

/// Debug: open game menu via micro button click for screenshot testing.
pub fn debug_show_game_menu(env: &WowLuaEnv) {
    if std::env::var("WOW_SIM_SHOW_GAME_MENU").is_err() {
        return;
    }
    if let Err(e) = env.exec(
        r#"
        local btn = MainMenuMicroButton
        if btn then
            local onclick = btn:GetScript("OnClick")
            if onclick then onclick(btn, "LeftButton", false) end
        end
    "#,
    ) {
        eprintln!("[debug_game_menu] click error: {e}");
    }
    // Check what SetText resolves to for a game menu button
    let probe = env.eval::<String>(
        r#"if GameMenuFrame and GameMenuFrame.buttonPool then
        for button in GameMenuFrame.buttonPool:EnumerateActive() do
            local text, st = button:GetText() or "(nil)", button.SetText
            local info = type(st) == "function" and debug.getinfo(st, "S")
            return ("text=%q type(SetText)=%s source=%s"):format(
                text, type(st), info and info.source or "unknown")
        end end return "no active button""#,
    );
    match probe {
        Ok(line) => eprintln!("[lua_debug] {line}"),
        Err(e) => eprintln!("[debug_game_menu] lua debug error: {e}"),
    }
    dump_game_menu_buttons(env);
}

fn dump_game_menu_buttons(env: &WowLuaEnv) {
    let state = env.state().borrow();
    let gmf_id = state.widgets.get_id_by_name("GameMenuFrame");
    eprintln!("[debug] GameMenuFrame id={gmf_id:?}");
    let Some(gmf_id) = gmf_id else { return };
    let Some(gmf) = state.widgets.get(gmf_id) else {
        return;
    };
    log_game_menu_frame(gmf);
    for (i, &cid) in gmf.children.iter().enumerate() {
        log_game_menu_child(&state.widgets, i, cid);
    }
}
