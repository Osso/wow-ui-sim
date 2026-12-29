#![cfg(feature = "client-mists")]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;
use wow_ui_sim::c_api::reputation_model::ReputationFaction;
use wow_ui_sim::loader::{discover_blizzard_startup_addons_for_screen, load_startup_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

fn friendly_row(faction_id: i32, slot: i32, name: &str, standing: i32) -> ReputationFaction {
    ReputationFaction {
        faction_id,
        name: Some(name.to_owned()),
        reaction: 5,
        bottom: 3_000,
        top: 9_000,
        standing,
        reputation_index: Some(slot),
        ..Default::default()
    }
}

fn started_env() -> WowLuaEnv {
    let ui = wow_ui_sim::paths::default_blizzard_ui_addons_path().unwrap();
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    wow_ui_sim::xml::register_intrinsic_templates();
    let addons = discover_blizzard_startup_addons_for_screen(&ui, ScreenKind::Game);
    assert!(
        addons
            .iter()
            .any(|addon| addon.toc_path.ends_with("Blizzard_ActionBar_Classic.toc"))
    );
    for addon in addons {
        load_startup_addon(&env.loader_env(), &addon.toc_path, addon.kind, None).unwrap();
    }
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

#[test]
fn mists_reputation_bar_follows_the_watched_row_of_the_legacy_list() {
    let env = started_env();
    env.state().borrow_mut().reputation.factions = vec![
        friendly_row(1269, 167, "Golden Lotus", 4_250),
        friendly_row(1270, 182, "Shado-Pan", 8_100),
    ];
    env.exec(
        r#"
        bar = CreateFrame('Frame', nil, UIParent, 'ReputationStatusBarTemplate')
        local info = debug.getinfo(bar.Update, 'S')
        assert(info.source:gsub('\\', '/'):match('Blizzard_ActionBar/Shared/ReputationBar.lua$'))
        assert(REPUTATION_STATUS_BAR_LABEL_ACCOUNT_WIDE == nil, 'Mists has no such label')
        function check(id, value, text)
            bar:Update()
            assert(bar.factionID == id and bar.value == value and bar.max == 6000,
                ('id=%s value=%s max=%s'):format(tostring(bar.factionID), tostring(bar.value), tostring(bar.max)))
            assert(bar.name == text .. ' %d / %d', tostring(bar.name))
        end
        "#,
    )
    .unwrap();
    for (index, shown) in [
        (1, "1269, 1250, 'Golden Lotus'"),
        (2, "1270, 5100, 'Shado-Pan'"),
    ] {
        env.exec(&format!("SetWatchedFactionIndex({index})"))
            .unwrap();
        env.process_timers().unwrap();
        env.exec(&format!("check({shown})")).unwrap();
    }
}

#[test]
fn mists_character_and_reputation_panels_have_backing_data() {
    let lua = r#"
        ToggleCharacter("PaperDollFrame")
        local head = CharacterHeadSlot
        if not head or head:GetID() ~= 1 then
            error("CharacterHeadSlot was not wired to inventory slot 1")
        end
        if not head.icon or not head.icon:GetTexture() then
            error("CharacterHeadSlot has no icon texture")
        end

        ToggleCharacter("ReputationFrame")
        if ReputationFrame_Update then
            ReputationFrame_Update()
        end
        if not ReputationBar1 or not ReputationBar1:IsShown() then
            error("ReputationBar1 was not shown")
        end
        local name = ReputationBar1FactionName and ReputationBar1FactionName:GetText()
        if type(name) ~= "string" or name == "" then
            error("ReputationBar1 has no faction name")
        end
    "#;

    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path())
            .env("WOW_SIM_NO_SAVED_VARS", "1")
            .env("WOW_SIM_NO_ADDONS", "1")
            .arg("--exec-lua")
            .arg(lua)
            .arg("dump-tree"),
    )
    .expect("wow-sim dump-tree should run");

    assert!(
        output.status.success(),
        "Mists character/reputation probe failed with status {:?}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    lua_error_output::assert_no_lua_sink_errors(
        "Mists character/reputation probe",
        &stdout,
        &stderr,
    );
}
