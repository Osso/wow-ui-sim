//! State that does and does not survive `ReloadUI()`.
//!
//! See `docs/specs/reload-ui.md`.

use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Each call of `spin` takes longer than the short limit (200 ms) and much less than the long
/// one (19000 ms).
const SLOW_ADDON: &str = r#"
local function spin()
    local from = debugprofilestop()
    while debugprofilestop() - from < 300 do end
end
spin()
SlowFileRan = true
SlowHandlers = {}
local frame = CreateFrame("Frame")
frame:RegisterEvent("PLAYER_ENTERING_WORLD")
frame:RegisterEvent("PLAYER_REGEN_ENABLED")
frame:SetScript("OnEvent", function(_, event)
    spin()
    SlowHandlers[event] = true
end)
"#;

fn request_reload(env: &WowLuaEnv) {
    env.exec("ReloadUI()").expect("request the reload");
}

#[test]
fn a_reload_uses_the_load_phase_script_limit() {
    let addon = tempfile::tempdir().expect("temporary addon directory");
    let toc = addon.path().join("SlowReload.toc");
    std::fs::write(addon.path().join("main.lua"), SLOW_ADDON).expect("write Lua file");
    std::fs::write(&toc, "## AllowLoad: 1\nmain.lua\n").expect("write TOC");
    let mut env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.set_reload_loader(move |env, _| {
        load_addon(&env.loader_env(), &toc)
            .map(|_| ())
            .map_err(|error| wow_ui_sim::Error::Other(error.to_string()))
    });
    // The session is in the world, so the short limit applies.
    env.fire_event("PLAYER_ENTERING_WORLD")
        .expect("first world entry");

    request_reload(&env);
    assert!(env.service_headless_reload(&mut None).expect("reload"));

    let file_ran: bool = env.eval("return SlowFileRan == true").unwrap();
    assert!(file_ran, "addon files load under the long limit");
    let entered: bool = env
        .eval("return SlowHandlers.PLAYER_ENTERING_WORLD == true")
        .unwrap();
    // Mists, Era, Anniversary and Wrath keep the short limit for this event.
    assert_eq!(entered, ACTIVE.shares_retail_12_api());

    env.fire_event("PLAYER_REGEN_ENABLED")
        .expect("a later event");
    let later: bool = env
        .eval("return SlowHandlers.PLAYER_REGEN_ENABLED == true")
        .unwrap();
    assert!(!later, "the short limit applies after world entry");
}
