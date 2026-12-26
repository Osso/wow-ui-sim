//! The Era and Anniversary string tables have no row `ERR_MOUNT_NO_MOUNTS`.
#![cfg(vanilla_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

/// See `docs/specs/game-error-numbers.md`.
#[test]
fn an_unknown_mount_gives_no_error_message() {
    let env = WowLuaEnv::new().expect("create env");
    env.exec(
        r#"
        local errors = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UI_ERROR_MESSAGE")
        frame:SetScript("OnEvent", function() errors = errors + 1 end)
        assert(ERR_MOUNT_NO_MOUNTS == nil)
        C_MountJournal.SummonByID(999999)
        assert(errors == 0 and not IsMounted())
        "#,
    )
    .expect("summon an unknown mount");
}
