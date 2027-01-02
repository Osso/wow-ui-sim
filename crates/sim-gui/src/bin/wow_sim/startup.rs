use std::cell::RefCell;
use std::error::Error;
use std::rc::Rc;
use std::time::Instant;

use wow_ui_sim::c_api::c_login::character_roster;
use wow_ui_sim::config::SimConfig;
use wow_ui_sim::font::WowFontSystem;
use wow_ui_sim::logging;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::saved_variables::SavedVariablesManager;
use wow_ui_sim::screen::ScreenKind;

use super::{
    Args, Commands, addon_loading, init_environment, restart_gc_after_bootstrap, saved_var_config,
    startup_trace,
};

type InitResult = Result<
    (
        WowLuaEnv,
        Rc<RefCell<WowFontSystem>>,
        Option<SavedVariablesManager>,
    ),
    Box<dyn Error>,
>;

pub(super) fn init_and_load(
    args: &Args,
    screen: ScreenKind,
    session_wtf_path: std::path::PathBuf,
) -> InitResult {
    let env = WowLuaEnv::with_session_wtf_path_for_screen(session_wtf_path, screen)
        .expect("failed to create Lua env");
    initialize_and_load_env(args, screen, env)
}

fn initialize_and_load_env(args: &Args, screen: ScreenKind, mut env: WowLuaEnv) -> InitResult {
    let font_system = prepare_startup_env(args, screen, &env)?;
    let (mut saved_vars, edit_mode_cache_vars) = configure_startup_state(args, &env)?;
    load_startup_addons(
        args,
        screen,
        &env,
        &mut saved_vars,
        edit_mode_cache_vars.as_ref(),
    )?;
    // The saved bindings come after the `default` keys of the binding files (request 185).
    startup_trace::time_load_step("load keybindings", || {
        saved_var_config::load_keybindings_from_wtf(&env, saved_vars.as_ref())
    });
    restart_gc_after_bootstrap(&env);
    install_reload_loader(
        &mut env,
        args,
        saved_vars.as_ref().or(edit_mode_cache_vars.as_ref()),
    );
    Ok((env, font_system, saved_vars))
}

fn prepare_startup_env(
    args: &Args,
    screen: ScreenKind,
    env: &WowLuaEnv,
) -> Result<Rc<RefCell<WowFontSystem>>, Box<dyn Error>> {
    configure_screen_size(env, args)?;
    let selection = super::class_spec::parse_selection(
        args.class.as_deref(),
        args.spec.as_deref(),
        args.race.as_deref(),
    )
    .map_err(wow_ui_sim::Error::Other)?;
    let config = startup_player_config(args, &env.state().borrow().session_wtf_path);
    apply_initial_player_settings(env, &config, selection.as_ref())?;
    apply_help_tip_setting(env, &config);
    if screen == ScreenKind::Game {
        env.state().borrow_mut().populate_shipped_scenario();
    }
    let font_system = create_font_system(args);
    init_environment(args, env, &font_system)?;
    #[cfg(feature = "gui")]
    if args.window_size.is_some() && args.session_wtf_path.is_some() {
        saved_var_config::configure_imported_ui_scale(env);
    }
    if screen == ScreenKind::Login {
        character_roster::supply_shipped_characters(&mut env.state().borrow_mut());
    }
    env.set_screen_mode(screen);
    Ok(font_system)
}

fn install_reload_loader(
    env: &mut WowLuaEnv,
    args: &Args,
    cache_source: Option<&SavedVariablesManager>,
) {
    let cache_config = cache_source
        .and_then(SavedVariablesManager::wtf_config)
        .cloned();
    let edit_mode_cache = cache_config.map(|config| {
        let mut cache = SavedVariablesManager::with_storage_dir(
            wow_ui_sim::saved_variables::saved_variables_storage_dir(
                &env.state().borrow().session_wtf_path,
                args.session_wtf_path.is_some(),
            ),
        );
        cache.set_wtf_config(config);
        cache
    });
    let reload_args = args.clone();
    env.set_reload_loader(move |env, saved_vars| {
        run_reload_load(env, &reload_args, saved_vars, edit_mode_cache.as_ref())
    });
}

fn run_reload_load(
    env: &WowLuaEnv,
    reload_args: &Args,
    saved_vars: &mut Option<SavedVariablesManager>,
    edit_mode_cache: Option<&SavedVariablesManager>,
) -> wow_ui_sim::Result<()> {
    env.gc_stop();
    #[cfg(feature = "gui")]
    if reload_args.window_size.is_some() && reload_args.session_wtf_path.is_some() {
        saved_var_config::apply_session_ui_scale(env);
    }
    // Host world entry and later reloads reuse the current screen bootstrap.
    let screen = env.state().borrow().screen_kind;
    load_startup_addons(reload_args, screen, env, saved_vars, edit_mode_cache)?;
    restart_gc_after_bootstrap(env);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    include!("../../../../../tests/common/profile_fixtures.rs");

    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    #[test]
    fn shipped_scenario_mail_rows() {
        assert_shipped_scenario(
            r#"
            A_Admin.OpenMailbox()
            assert(MailFrame:IsVisible())
            assert(MailItem1Sender:GetText() == 'Arthax')
            assert(MailItem1Subject:GetText() == 'Crafting materials')
            assert(MailItem2Sender:GetText() == 'Sylvara')
            assert(MailItem2Subject:GetText() == 'Spare supplies')
            assert(MailItem1ButtonIcon:GetTexture() ~= MailItem2ButtonIcon:GetTexture())
        "#,
        );
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn shipped_scenario_reputation_rows() {
        assert_shipped_scenario(
            r#"
            ToggleCharacter('PaperDollFrame')
            CharacterFrameTab2:Click()
            assert(ReputationFrame:IsVisible())
            local function check(id, name, standing)
                local row = assert(ReputationFrame.ScrollBox:FindFrameByPredicate(
                    function(_, entry) return entry.factionID == id end))
                assert(row.Content.Name:GetText() == name)
                assert(row.elementData.currentStanding == standing)
            end
            check(72, 'Stormwind', 13400)
            check(47, 'Ironforge', 6200)
        "#,
        );
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    #[test]
    fn shipped_scenario_guild_rows() {
        assert_shipped_scenario(
            r#"
            ToggleGuildFrame()
            assert(CommunitiesFrame:IsVisible())
            local list = CommunitiesFrame.MemberList.ScrollBox
            local function check(name)
                local row = assert(list:FindFrameByPredicate(function(_, entry)
                    return entry.memberInfo and entry.memberInfo.name == name
                end))
                assert(row.NameFrame.Name:GetText() == name)
            end
            check('Arthax')
            check('Sylvara')
        "#,
        );
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    #[test]
    fn shipped_scenario_friend_provider() {
        assert_shipped_scenario(
            r#"
            ToggleFriendsFrame()
            FriendsList_Update(true)
            assert(FriendsFrame:IsVisible())
            local names = {}
            for _, row in FriendsListFrame.ScrollBox:EnumerateDataProviderEntireRange() do
                if row.buttonType == FRIENDS_BUTTON_TYPE_BNET then
                    local info = C_BattleNet.GetFriendAccountInfo(row.id)
                    names[info.accountName] = true
                end
            end
            assert(names.Eldric and names.Thrall and BNConnected())
        "#,
        );
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    #[test]
    fn shipped_scenario_battle_net_account() {
        assert_shipped_scenario(
            r#"
            assert(BNConnected())
            assert(select('#', BNGetInfo()) == 8)
            local _, battleTag, accountID = BNGetInfo()
            assert(battleTag == 'SimPaladin#1000' and accountID == 100000)
        "#,
        );
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    #[test]
    fn shipped_scenario_guild_button_is_enabled() {
        assert_shipped_scenario(
            r#"
            GuildMicroButton:UpdateMicroButton()
            assert(GuildMicroButton:IsEnabled(), GuildMicroButton.disabledTooltip)
        "#,
        );
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    #[test]
    fn shipped_scenario_repeated_startup() {
        assert_shipped_scenario("assert(BNConnected()); ShippedScenarioStartupProbe = true");
        assert_shipped_scenario("assert(BNConnected() and ShippedScenarioStartupProbe == nil)");
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn shipped_scenario_bank_items() {
        assert_shipped_scenario(
            r#"
            A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Banker)
            assert(BankFrame:IsVisible())
            local panel = BankFrame.BankPanel
            panel:RefreshBankPanel()
            local found = {}
            for button in panel:EnumerateValidItems() do
                if button.itemInfo and button.icon:IsShown() then
                    found[button.itemInfo.itemID] = button.itemInfo.stackCount
                end
            end
            assert(found[2840] == 36 and found[23445] == 24)
        "#,
        );
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn shipped_scenario_retail_catalogs() {
        assert_shipped_scenario(
            r#"
            assert(UnitLevel('player') == 90 and GetMaxPlayerLevel() == 90)
            assert(GetMaxLevelForLatestExpansion() == 90 and GetMaxLevelForPlayerExpansion() == 90)
            assert(GetClientDisplayExpansionLevel() == LE_EXPANSION_LEVEL_CURRENT)
            assert(C_Container.GetBagName(1) == 'Netherweave Bag')
            assert(C_Container.GetContainerItemID(1, 1) == 159)
            assert(C_Container.GetContainerItemID(1, 2) == 2840)
            assert(C_MerchantFrame.GetItemInfo(1).price == 25)
            assert(C_MerchantFrame.GetItemInfo(2).price == 30000)
            assert(C_MajorFactions.GetMajorFactionData(2710).renownLevel == 7)
            assert(C_MajorFactions.GetMajorFactionData(2696).renownLevel == 4)
            assert(C_MythicPlus.GetOwnedKeystoneLevel() == 9)
            assert(C_MythicPlus.GetOwnedKeystoneChallengeMapID() == 399)
            local activities = C_WeeklyRewards.GetActivities(1)
            assert(activities[1].progress == 4 and activities[2].level == 6)
        "#,
        );
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    fn assert_shipped_scenario(script: &str) {
        let session = tempfile::tempdir().unwrap();
        let args = Args::try_parse_from(["wow-sim", "--no-addons", "--no-saved-vars"]).unwrap();
        let (env, _, _) =
            init_and_load(&args, ScreenKind::Game, session.path().to_path_buf()).unwrap();
        wow_ui_sim::startup::fire_startup_events(&env);
        env.exec(script).unwrap();
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn shipped_scenario_uses_selected_class_power() {
        assert_shipped_class_power("Warrior", "RAGE", 0);
        assert_shipped_class_power("Rogue", "ENERGY", 100);
    }

    #[cfg(feature = "client-wowforever")]
    fn assert_shipped_class_power(class: &str, token: &str, current: i32) {
        let session = tempfile::tempdir().unwrap();
        let args = Args::try_parse_from([
            "wow-sim",
            "--no-addons",
            "--no-saved-vars",
            "--class",
            class,
        ])
        .unwrap();
        let (env, _, _) =
            init_and_load(&args, ScreenKind::Game, session.path().to_path_buf()).unwrap();
        wow_ui_sim::startup::fire_startup_events(&env);
        let (power_token, power, max, bar_value, bar_max): (String, i32, i32, i32, i32) = env.eval(
            "local _,token=UnitPowerType('player'); local _,barMax=PlayerFrame.manabar:GetMinMaxValues(); \
             return token,UnitPower('player'),UnitPowerMax('player'),PlayerFrame.manabar:GetValue(),barMax"
        ).unwrap();
        assert_eq!(
            (power_token.as_str(), power, max, bar_value, bar_max),
            (token, current, 100, current, 100)
        );
    }

    #[cfg(feature = "gui")]
    #[test]
    fn window_size_seeds_the_gui_before_addon_loading() {
        let args = Args::try_parse_from(["wow-sim", "--window-size", "1536x864"])
            .expect("GUI window dimensions should parse");
        let env = WowLuaEnv::new().expect("Lua environment should initialize");
        configure_screen_size(&env, &args).unwrap();
        let (physical_width, physical_height, ui_width, ui_height): (f32, f32, f32, f32) = env
            .eval(
                "local w, h = GetPhysicalScreenSize(); return w, h, GetScreenWidth(), GetScreenHeight()",
            )
            .expect("screen globals should return the seeded display and UI sizes");
        assert_eq!((physical_width, physical_height), (1536.0, 864.0));
        assert!((ui_width - 1365.3334).abs() < 0.001);
        assert_eq!(ui_height, 768.0);

        for invalid in ["0x720", "1280x0", "1280", "1280x720x8", "1280x-720"] {
            assert!(Args::try_parse_from(["wow-sim", "--window-size", invalid]).is_err());
        }
    }

    /// A stock saved variable that is a table after startup. The 3.3.5 client has no
    /// `Blizzard_Console`; its combat log saves the filters (`Blizzard_CombatLog.toc:5`).
    #[cfg(feature = "gui")]
    const STOCK_SAVED_TABLE: &str = if cfg!(feature = "client-wrath") {
        "Blizzard_CombatLog_Filters"
    } else {
        "Blizzard_Console_SavedVars"
    };

    #[cfg(feature = "gui")]
    #[test]
    fn reload_ui_rebuilds_the_real_no_addons_startup() {
        let session = tempfile::tempdir().unwrap();
        let args =
            Args::try_parse_from(["wow-sim", "--no-addons"]).expect("reload startup arguments");
        let (env, _font_system, saved_vars) =
            init_and_load(&args, ScreenKind::Game, session.path().to_path_buf())
                .expect("real no-addons startup must load");
        assert!(saved_vars.is_some());
        // The stock Wrath UI loads its combat log at PLAYER_LOGIN (`UIParent.lua:480-482`).
        wow_ui_sim::startup::fire_startup_events(&env);
        assert!(
            env.eval::<bool>("return UIParent ~= nil and PlayerFrame ~= nil")
                .unwrap()
        );
        sim_gui::iced_app::run_headless_named_click_probe(
            env,
            saved_vars,
            iced::Size::new(1024.0, 768.0),
            &format!(
                "reload_sentinel = true; CreateFrame('Frame', 'ReloadOldFrame'); \
                 {STOCK_SAVED_TABLE}.__reload_test = 73; ReloadUI()"
            ),
            &[],
            Some(&format!(
                "assert(reload_sentinel == nil, 'no fresh Lua environment after ReloadUI'); \
                 assert(ReloadOldFrame == nil); assert(UIParent ~= nil and PlayerFrame ~= nil); \
                 assert({STOCK_SAVED_TABLE}.__reload_test == 73, 'SavedVariables lost during reload')"
            )),
        )
        .expect("ReloadUI must reuse real startup without third-party addons");
    }

    /// The names of the characters in the list of the glue screens.
    #[cfg(not(feature = "client-wrath"))]
    fn listed_characters(env: &WowLuaEnv) -> String {
        env.eval(
            r#"local names = {}
            for index = 1, GetNumCharacters() do
                if GetCharacterInfo then
                    names[index] = GetCharacterInfo(index)
                else
                    local info = GetBasicCharacterInfo(GetCharacterGUID(index))
                    names[index] = info.name or info.characterName
                end
            end
            return table.concat(names, ",")"#,
        )
        .expect("character names")
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn an_offline_login_shows_the_characters_of_a_direct_start() {
        let session = tempfile::tempdir().unwrap();
        let start = |screen| {
            let args = Args::try_parse_from(["wow-sim", "--no-addons", "--no-saved-vars"])
                .expect("startup arguments");
            let (env, _fonts, _saved_vars) =
                init_and_load(&args, screen, session.path().to_path_buf())
                    .expect("glue screen must load");
            wow_ui_sim::startup::settle_headless_startup(&env);
            env
        };
        let env = start(ScreenKind::CharacterSelect);
        let direct = listed_characters(&env);
        assert_eq!(direct.split(',').count(), 2, "{direct}");
        assert_selected_character_can_enter(&env, 1);

        let mut env = start(ScreenKind::Login);
        env.exec(
            r#"assert(GlueParent.currentScreen == "login", GlueParent.currentScreen)
            local box = AccountLogin.UI.PasswordEditBox
            box:SetText("any")
            C_Login.Login("any", box)"#,
        )
        .expect("offline login");
        wow_ui_sim::startup::run_extra_update_ticks(&env, 5);
        #[cfg(feature = "client-wowforever")]
        choose_experience_preset(&env);
        let screen: String = env.eval("return GlueParent.currentScreen").unwrap();
        assert_eq!(screen, "charselect");
        assert_eq!(listed_characters(&env), direct);
        assert_selected_character_can_enter(&env, 1);
        assert_character_enters_as_listed(&mut env, 1);

        env.exec("ForceLogout()").unwrap();
        assert!(env.service_headless_ui_transition(&mut None).unwrap());
        wow_ui_sim::startup::run_extra_update_ticks(&env, 5);
        assert_eq!(
            env.eval::<String>("return GlueParent.currentScreen")
                .unwrap(),
            "charselect"
        );
        assert_eq!(listed_characters(&env), direct);
        // The character that was in the world.
        assert_selected_character_can_enter(&env, 2);
        assert_character_enters_as_listed(&mut env, 0);
    }

    #[cfg(not(feature = "client-wrath"))]
    fn assert_selected_character_can_enter(env: &WowLuaEnv, row: i32) {
        let selection: (i32, bool) = env
            .eval("return GetCharacterSelection(), CharSelectEnterWorldButton:IsEnabled()")
            .unwrap();
        assert_eq!(selection, (row, true));
    }

    /// The first login of an account shows this screen before the character list.
    #[cfg(feature = "client-wowforever")]
    fn choose_experience_preset(env: &WowLuaEnv) {
        env.exec(
            r#"assert(GlueParent.currentScreen == "experiencepreset", GlueParent.currentScreen)
            ClassicExperienceButton:Click()
            SelectButton:Click()"#,
        )
        .expect("choose the classic preset");
        wow_ui_sim::startup::run_extra_update_ticks(env, 5);
    }

    /// The level differs from the one of the player before the entry.
    #[cfg(not(feature = "client-wrath"))]
    fn assert_character_enters_as_listed(env: &mut WowLuaEnv, index: usize) {
        let row = env.state().borrow().glue_login.characters[index].clone();
        let row = row.record.expect("listed character").account;
        env.exec(&format!("SelectCharacter({}) EnterWorld()", index + 1))
            .unwrap();
        assert!(env.service_headless_ui_transition(&mut None).unwrap());
        let player: (String, String, String, i32) = env
            .eval(
                r#"return (UnitName("player")), (UnitClass("player")), (UnitRace("player")),
                UnitLevel("player")"#,
            )
            .unwrap();
        let listed = (
            row.character_name,
            row.class_name,
            row.race_name,
            row.character_level,
        );
        assert_eq!(player, listed);
    }

    post_wrath_ui_fixture! {
    #[cfg(feature = "gui")]
    #[test]
    fn reload_ui_preserves_file_backed_edit_mode_layout() {
        const CHILD_ENV: &str = "WOW_SIM_RELOAD_EDIT_MODE_CHILD";
        if std::env::var_os(CHILD_ENV).is_some() {
            run_edit_mode_reload_consumer();
            return;
        }
        let fixture = tempfile::tempdir().unwrap();
        let wtf = write_reload_edit_mode_fixture(&fixture);
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "startup::tests::reload_ui_preserves_file_backed_edit_mode_layout",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(CHILD_ENV, "1")
            .env("WOW_SIM_WTF_PATH", &wtf)
            .env("WOW_SIM_WTF_ACCOUNT", "ReloadAccount")
            .env("WOW_SIM_WTF_REALM", "Test Realm")
            .env("WOW_SIM_WTF_CHARACTER", "ReloadChar")
            .status()
            .unwrap();
        assert!(
            status.success(),
            "original EditMode consumer must retain its active cached layout across ReloadUI"
        );
    }

    #[cfg(feature = "gui")]
    fn write_reload_edit_mode_fixture(fixture: &tempfile::TempDir) -> std::path::PathBuf {
        let wtf = fixture.path().join("WTF");
        let account = wtf.join("Account/ReloadAccount");
        let character = account.join("Test Realm/ReloadChar");
        std::fs::create_dir_all(&character).unwrap();
        let cache = include_bytes!(
            "../../../../../tests/fixtures/frame_position_replay/edit-mode-cache-account.txt"
        );
        // 0-based slot of the first saved layout after the presets (item 55).
        let slots: &[u8] = if cfg!(any(feature = "client-wowforever", feature = "client-ptr")) {
            b"5 3 3 3 3 3 -1 -1 -1 -1 -1\0"
        } else {
            b"2 2 2 2 2 2\0"
        };
        std::fs::write(account.join("edit-mode-cache-account.txt"), cache).unwrap();
        std::fs::write(character.join("edit-mode-cache-character.txt"), slots).unwrap();
        wtf
    }

    #[cfg(feature = "gui")]
    fn open_edit_mode_panel(env: &WowLuaEnv) {
        env.send_key_press("ESCAPE", None).expect("open Game Menu");
        env.exec(
            r#"
            assert(GameMenuFrame:IsShown(), "Game Menu is shown")
            local button
            local pool = GameMenuFrame.buttonPool
            if pool then
                for candidate in pool:EnumerateActive() do
                    if candidate:GetText() == HUD_EDIT_MODE_MENU then button = candidate end
                end
            end
            for _, candidate in ipairs(GameMenuFrame.buttons or {}) do
                if candidate:GetText() == HUD_EDIT_MODE_MENU then button = candidate end
            end
            assert(button, "Edit Mode button")
            button:Click()
            assert(EditModeManagerFrame:IsEditModeActive(), "Edit Mode opens")
            "#,
        )
        .expect("enter Edit Mode through the Game Menu");
    }

    #[cfg(feature = "gui")]
    fn run_edit_mode_reload_consumer() {
        let session = tempfile::tempdir().unwrap();
        let args = Args::try_parse_from(["wow-sim", "--no-addons"]).unwrap();
        let (env, _font_system, saved_vars) =
            init_and_load(&args, ScreenKind::Game, session.path().to_path_buf()).unwrap();
        wow_ui_sim::startup::fire_startup_events(&env);
        open_edit_mode_panel(&env);
        let before: String = env
            .eval("return EditModeManagerFrame:GetActiveLayoutInfo().layoutName")
            .unwrap();
        assert_eq!(before, "Ultrawide", "file-backed layout readiness");
        // The files still select Ultrawide; only the memory holds this selection.
        env.exec(
            "EditModeManagerFrame:SelectLayout(#EditModePresetLayoutManager:GetCopyOfPresetLayouts() + 2)",
        )
        .expect("select the second saved layout");
        sim_gui::iced_app::run_headless_named_click_probe(
            env, saved_vars, iced::Size::new(1024.0, 768.0), "ReloadUI()", &[],
            Some("assert(EditModeManagerFrame:GetActiveLayoutInfo().layoutName == 'Widescreen', 'ReloadUI changed the active EditMode layout')"),
        ).expect("original EditMode layout consumer after ReloadUI");
    }
    }
}

fn configure_screen_size(env: &WowLuaEnv, args: &Args) -> wow_ui_sim::Result<()> {
    #[cfg(feature = "gui")]
    let window_size = args.window_size;
    #[cfg(not(feature = "gui"))]
    let window_size: Option<(u32, u32)> = None;
    let phase_start = Instant::now();
    let (w, h) = if let Some((width, height)) = window_size {
        let (w, h) = (width as f32, height as f32);
        env.set_display_size(w, h)?;
        (w, h)
    } else {
        let (w, h) = command_screen_size(&args.command);
        env.set_screen_size(w, h);
        (w, h)
    };
    logging::eprintln_elapsed(&format!(
        "[Startup] screen size set to {w:.0}x{h:.0} in {:.2?}",
        phase_start.elapsed()
    ));
    Ok(())
}

fn command_screen_size(command: &Option<Commands>) -> (f32, f32) {
    match command {
        #[cfg(feature = "gui")]
        Some(Commands::Screenshot { width, height, .. }) => (*width as f32, *height as f32),
        Some(Commands::DumpTree { width, height, .. }) => (*width as f32, *height as f32),
        None => (1024.0, 768.0),
        _ => (1600.0, 1200.0),
    }
}

fn create_font_system(args: &Args) -> Rc<RefCell<WowFontSystem>> {
    let phase_start = Instant::now();
    let font_system = Rc::new(RefCell::new(startup_trace::font_system_for_command(args)));
    logging::eprintln_elapsed(&format!(
        "[Startup] font system created in {:.2?}",
        phase_start.elapsed()
    ));
    font_system
}

/// Saved GUI class/race preferences apply only to GUI launches; headless
/// commands start from the defaults so their results do not depend on them.
fn startup_player_config(args: &Args, session_wtf_path: &std::path::Path) -> SimConfig {
    if args.command.is_none() {
        SimConfig::load_from_session_wtf(session_wtf_path)
    } else {
        SimConfig::default_for_session(session_wtf_path)
    }
}

/// Older versions had the invented CVar `hideHelptips`; its stored value "0" shows the tips.
fn apply_help_tip_setting(env: &WowLuaEnv, config: &SimConfig) {
    let mut state = env.state().borrow_mut();
    let older_choice = || state.cvars.get_entry("hideHelptips").as_deref() == Some("0");
    state.show_help_tips = config.show_help_tips.unwrap_or_else(older_choice);
}

fn initial_class_index(
    selection: Option<&super::class_spec::Selection>,
    config: &SimConfig,
) -> i32 {
    selection
        .and_then(|selection| selection.class)
        .unwrap_or_else(|| saved_class_index(&config.player_class))
}

/// The class of the preferences. The client can lack it, because all clients share the file.
fn saved_class_index(saved: &str) -> i32 {
    use wow_ui_sim::config::default_class;
    use wow_ui_sim::lua_api::state::client_classes;
    let find = |label: &str| client_classes().find(|(_, name)| *name == label);
    let (index, _) = find(saved).unwrap_or_else(|| {
        let default = default_class();
        logging::eprintln_elapsed(&format!(
            "[Startup] this client has no class '{saved}'; using {default}"
        ));
        find(&default).expect("each client has the default class")
    });
    index
}

fn initial_race_index(
    selection: Option<&super::class_spec::Selection>,
    config: &SimConfig,
) -> usize {
    use wow_ui_sim::lua_api::state::RACE_DATA;
    selection
        .and_then(|selection| selection.race)
        .unwrap_or_else(|| {
            RACE_DATA
                .iter()
                .position(|(name, _, _)| *name == config.player_race)
                .unwrap_or(0)
        })
}

/// Seed launch selections once; ReloadUI retains the current player model.
fn apply_initial_player_settings(
    env: &WowLuaEnv,
    config: &SimConfig,
    selection: Option<&super::class_spec::Selection>,
) -> wow_ui_sim::Result<()> {
    let class_index = initial_class_index(selection, config);
    let race_index = initial_race_index(selection, config);
    let explicit_class = selection.is_some_and(|selection| selection.class.is_some());
    let spec_index = match selection.and_then(|selection| selection.spec.as_deref()) {
        None => None,
        Some(spec) if explicit_class => Some(
            super::class_spec::resolve_spec(class_index, spec).map_err(wow_ui_sim::Error::Other)?,
        ),
        // Without --class the post-startup hook resolves the spec against the
        // class startup handlers leave; seed it only when the initial class has it.
        Some(spec) => super::class_spec::resolve_spec(class_index, spec).ok(),
    };
    let mut state = env.state().borrow_mut();
    state.select_player_class(class_index);
    state.player.race_index = race_index;
    if let Some(index) = spec_index {
        state.player.active_spec_index = index;
    }
    state.refresh_class_kit();
    Ok(())
}

#[cfg(test)]
#[path = "startup_player_tests.rs"]
mod player_tests;

#[cfg(all(test, any(feature = "casc", feature = "client-wrath")))]
#[path = "startup_identity_tests.rs"]
mod identity_tests;

fn configure_startup_state(
    args: &Args,
    env: &WowLuaEnv,
) -> wow_ui_sim::Result<(Option<SavedVariablesManager>, Option<SavedVariablesManager>)> {
    // Pause GC across addon loading — addons allocate monotonically
    // (closures + frame tables + registry entries stay live), and we'd
    // rather walk them once in a final full_gc than mark them on every
    // threshold hit.
    startup_trace::time_load_step("stop GC", || env.gc_stop());
    env.state().borrow_mut().save_failed_addons = saved_var_config::save_failed_addons();
    let mut saved_vars = startup_trace::time_load_step("configure saved variables", || {
        saved_var_config::configure_saved_vars(
            args.no_saved_vars,
            &env.state().borrow().session_wtf_path,
            args.session_wtf_path.is_some(),
        )
    })?;
    if let Some(manager) = &mut saved_vars {
        manager.set_edit_mode_storage(args.edit_mode_storage());
    }
    let edit_mode_cache_vars = configure_edit_mode_cache_vars(args, env, saved_vars.is_none())?;
    Ok((saved_vars, edit_mode_cache_vars))
}

fn configure_edit_mode_cache_vars(
    args: &Args,
    env: &WowLuaEnv,
    saved_vars_missing: bool,
) -> wow_ui_sim::Result<Option<SavedVariablesManager>> {
    if !saved_vars_missing {
        return Ok(None);
    }
    startup_trace::time_load_step("configure edit mode cache", || {
        saved_var_config::configure_edit_mode_cache_vars(
            &env.state().borrow().session_wtf_path,
            args.session_wtf_path.is_some(),
        )
    })
}

fn load_startup_addons(
    args: &Args,
    screen: ScreenKind,
    env: &WowLuaEnv,
    saved_vars: &mut Option<SavedVariablesManager>,
    edit_mode_cache_vars: Option<&SavedVariablesManager>,
) -> wow_ui_sim::Result<()> {
    env.state().borrow_mut().begin_warning_operation();
    let result = load_startup_addons_inner(args, screen, env, saved_vars, edit_mode_cache_vars);
    env.state().borrow_mut().finish_warning_operation();
    result
}

fn load_startup_addons_inner(
    args: &Args,
    screen: ScreenKind,
    env: &WowLuaEnv,
    saved_vars: &mut Option<SavedVariablesManager>,
    edit_mode_cache_vars: Option<&SavedVariablesManager>,
) -> wow_ui_sim::Result<()> {
    saved_var_config::configure_character_identity(
        env,
        saved_vars.as_ref().or(edit_mode_cache_vars),
    )?;
    load_edit_mode_cache_and_initial_snapshot(env, saved_vars, edit_mode_cache_vars);
    startup_trace::time_load_step("load Blizzard addons", || {
        addon_loading::load_blizzard_addons(env, saved_vars, screen)
    });
    load_startup_third_party_addons(args, screen, env, saved_vars);
    Ok(())
}

fn load_startup_third_party_addons(
    args: &Args,
    screen: ScreenKind,
    env: &WowLuaEnv,
    saved_vars: &mut Option<SavedVariablesManager>,
) {
    let skip_addons = args.skip_addons();
    let is_test = args.is_test_command();
    startup_trace::time_load_step("load third-party addons", || {
        addon_loading::load_third_party_addons(
            &args.read_addon_paths(),
            skip_addons,
            is_test,
            args.run_tests_addon(),
            env,
            saved_vars,
            screen,
        )
    });
    startup_trace::time_load_step("sync addon names to Lua", || env.sync_addon_names_to_lua());
}

fn load_edit_mode_cache_and_initial_snapshot(
    env: &WowLuaEnv,
    saved_vars: &mut Option<SavedVariablesManager>,
    edit_mode_cache_vars: Option<&SavedVariablesManager>,
) {
    // A reload keeps the layouts and slots in memory and does not request the
    // files again (VERIFIED item 62c: Forever; Retail keeps the same values).
    if env.state().borrow().ui_reloaded {
        return;
    }
    if let Some(saved_vars) = saved_vars.as_mut()
        && let Err(error) =
            wow_ui_sim::server_snapshot_import::read_edit_mode_layouts(env, saved_vars)
    {
        logging::println_elapsed(&format!("ServerSnapshot Edit Mode import failed: {error}"));
    }
    startup_trace::time_load_step("load edit mode cache", || {
        // Only the SavedVariables manager can save changes; world entry supplies both.
        addon_loading::load_edit_mode_cache(env, saved_vars.as_ref().or(edit_mode_cache_vars))
    });
    // World entry and logout retain the model already imported during the first boot.
    if env.is_initial_bootstrap() {
        load_server_snapshot_state(env, saved_vars);
    }
}

fn load_server_snapshot_state(env: &WowLuaEnv, saved_vars: &mut Option<SavedVariablesManager>) {
    startup_trace::time_load_step("load ServerSnapshot character state", || {
        let Some(saved_vars) = saved_vars.as_mut() else {
            return;
        };
        match wow_ui_sim::server_snapshot_import::load_from_saved_variables(env, saved_vars) {
            Ok(imported) if imported > 0 => logging::println_elapsed(&format!(
                "ServerSnapshot imported {imported} action slot(s)"
            )),
            Ok(_) => {}
            Err(error) => {
                logging::println_elapsed(&format!("ServerSnapshot import failed: {error}"))
            }
        }
    });
}
