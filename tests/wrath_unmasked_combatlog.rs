//! The original combat log replays an empty and a supplied history.
#![cfg(feature = "client-wrath")]
use wow_ui_sim::loader::{discover_blizzard_startup_addons_for_screen, load_startup_addon};
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::collect_lua_error_startup;

#[test]
fn wrath_unmasked_original_empty_refilter_clears_and_completes() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.set_screen_size(1600.0, 1200.0);
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(
        wow_ui_sim::render::font::WowFontSystem::new_without_casc(),
    )));
    let ui = wow_ui_sim::paths::default_blizzard_ui_addons_path().unwrap();
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    // Wrath's main UI is a separate FrameXML TOC, not an AddOns node.
    let framexml = wow_ui_sim::client_profile::blizzard_ui_framexml_toc().unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &framexml).unwrap();
    for addon in discover_blizzard_startup_addons_for_screen(&ui, ScreenKind::Game) {
        load_startup_addon(&env.loader_env(), &addon.toc_path, addon.kind, None)
            .unwrap_or_else(|error| panic!("load {}: {error}", addon.name));
    }
    env.apply_post_load_workarounds();
    collect_lua_error_startup(&env);
    // Keep unrelated sound/loot startup failures visible but outside this
    // consumer's gate. Do not replace the formatter, history or callbacks.
    let history_errors: Vec<_> = env
        .state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|error| {
            error.contains("Blizzard_CombatLog")
                && (error.contains("Refilter") || error.contains("CombatLogUpdateFrame"))
        })
        .cloned()
        .collect();
    assert!(history_errors.is_empty(), "{history_errors:?}");
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_CombatLog'))
        assert(CombatLogGetNumEntries() == 0)
        ChatFrame2:AddMessage('stale sentinel')
        assert(ChatFrame2:GetNumMessages() > 0)
        Blizzard_CombatLog_Refilter()
        assert(ChatFrame2:GetNumMessages() == 0)
        assert(ChatFrame2:GetMaxLines() == 300)
        assert(CombatLogUpdateFrame.refiltering == false)
        assert(CombatLogUpdateFrame:GetScript('OnUpdate') == nil)
        assert(CombatLogGetCurrentEntry() == nil)
        assert(CombatLogAdvanceEntry(-1) == false)
        "#,
    )
    .expect("empty original refilter never formats a cursor as an event");
    env.exec(SUPPLIED_HISTORY_LUA).expect("supply the history");
    for (button, name, hits) in [
        (2, "QUICKBUTTON_NAME_EVERYTHING", "41,52,63"),
        (1, "QUICKBUTTON_NAME_SELF", "41,52"),
        (3, "QUICKBUTTON_NAME_ME", "52"),
    ] {
        assert_eq!(hits_after_click(&env, button, name), hits, "{name}");
    }
    env.exec(HISTORY_CURSOR_LUA)
        .expect("the cursor walks from the newest record to the oldest");
}

/// The refilter shows one record per frame (`COMBATLOG_LIMIT_PER_FRAME`, `Blizzard_CombatLog.lua:29`).
fn hits_after_click(env: &wow_ui_sim::lua_api::WowLuaEnv, button: u32, name: &str) -> String {
    env.exec(&format!(
        "local button = CombatLogQuickButtonFrameButton{button}
        assert(button:GetText() == {name}, button:GetText())
        button:Click()"
    ))
    .expect("click the filter button");
    for _ in 0..3 {
        env.fire_on_update(0.016).expect("one frame");
    }
    env.eval(
        "assert(not CombatLogUpdateFrame.refiltering, 'refilter is complete'); return ShownHits()",
    )
    .expect("read the shown hits")
}

/// Records in the 3.3.5 layout of `CombatLog_OnEvent`: my hit, a hit on me, a hit between others.
const SUPPLIED_HISTORY_LUA: &str = r#"
    local ME, MOB = UnitGUID('player'), '0xF130000001000001'
    local function swing(time, fromMe, toMe, amount)
        local guid, name, flags = MOB, 'Dummy', 0x10a48
        local toGuid, toName, toFlags = MOB, 'Dummy', 0x10a48
        if fromMe then guid, name, flags = ME, 'Me', 0x511 end
        if toMe then toGuid, toName, toFlags = ME, 'Me', 0x511 end
        return {time, 'SWING_DAMAGE', guid, name, flags, toGuid, toName, toFlags, amount, 0, 1, 0, 0, 0}
    end
    A_Admin.SetCombatLogEntries({
        swing(1, true, false, 41), swing(2, false, true, 52), swing(3, false, false, 63),
    })
    function ShownHits()
        local hits = {}
        for index = 1, ChatFrame2:GetNumMessages() do
            local text = ChatFrame2:GetMessageInfo(index)
            text = text:gsub('|c%x%x%x%x%x%x%x%x', ''):gsub('|r', '')
            hits[index] = text:match('for %D*(%d+)') or text
        end
        table.sort(hits)
        return table.concat(hits, ',')
    end
"#;

const HISTORY_CURSOR_LUA: &str = r#"
    CombatLogResetFilter()
    CombatLogSetCurrentEntry(0)
    assert(CombatLogGetCurrentEntry() == 3, 'newest first')
    assert(CombatLogAdvanceEntry(-1) and CombatLogGetCurrentEntry() == 2, 'then the older one')
    assert(not CombatLogAdvanceEntry(-2) and CombatLogGetCurrentEntry() == nil, 'end of the history')
"#;
