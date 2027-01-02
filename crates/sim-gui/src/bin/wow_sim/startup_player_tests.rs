use super::*;
use clap::Parser;
use wow_ui_sim::config::SimConfig;
use wow_ui_sim::lua_api::state::RACE_DATA;

fn player_class_and_race(env: &WowLuaEnv) -> (String, String) {
    env.eval(
        "local _, class = UnitClass('player'); \
         local _, race = UnitRace('player'); return class, race",
    )
    .unwrap()
}

fn mage_orc_config() -> SimConfig {
    let mut config = SimConfig::default();
    config.player_class = "Mage".to_string();
    config.player_race = "Orc".to_string();
    config
}

/// docs/specs/help-tips.md
#[test]
fn the_help_tip_choice_comes_from_the_config_or_an_older_cvar() {
    let session = tempfile::tempdir().unwrap();
    for (older, chosen, shown) in [
        ("{}", None, false),
        (r#"{"hidehelptips": "1"}"#, None, false),
        (r#"{"hidehelptips": "0"}"#, None, true),
        (r#"{"hidehelptips": "0"}"#, Some(false), false),
        ("{}", Some(true), true),
    ] {
        let path = session.path().join("cvars.json");
        std::fs::write(&path, older).unwrap();
        let env = WowLuaEnv::with_session_wtf_path(session.path().to_path_buf()).unwrap();
        let mut config = SimConfig::default_for_session(session.path());
        config.show_help_tips = chosen;
        apply_help_tip_setting(&env, &config);
        assert_eq!(
            env.state().borrow().show_help_tips,
            shown,
            "{older} {chosen:?}"
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), older);
    }
}

fn load_initial_player_probe(env: &WowLuaEnv) -> (String, String) {
    let fixture = tempfile::tempdir().unwrap();
    let addon = fixture.path().join("InitialPlayerProbe");
    std::fs::create_dir(&addon).unwrap();
    std::fs::write(
        addon.join("InitialPlayerProbe.toc"),
        format!(
            "## Interface: {}\nCore.lua\n",
            wow_ui_sim::toc::ACTIVE_INTERFACE_VERSION,
        ),
    )
    .unwrap();
    std::fs::write(
        addon.join("Core.lua"),
        "local _, class = UnitClass('player'); local _, race = UnitRace('player'); \
         INITIAL_PLAYER_CLASS = class; INITIAL_PLAYER_RACE = race; \
         if C_SpecializationInfo and C_SpecializationInfo.GetSpecialization then \
             INITIAL_PLAYER_SPEC = C_SpecializationInfo.GetSpecialization() \
         end \
         local config = C_ClassTalents and C_ClassTalents.GetActiveConfigID(); \
         local info = config and C_Traits.GetConfigInfo(config); \
         INITIAL_TALENT_TREE = info and info.treeIDs[1]",
    )
    .unwrap();
    let loaded =
        wow_ui_sim::loader::load_addon(&env.loader_env(), &addon.join("InitialPlayerProbe.toc"))
            .unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert_eq!(loaded.lua_files, 1);
    env.eval("return INITIAL_PLAYER_CLASS, INITIAL_PLAYER_RACE")
        .unwrap()
}

fn observe_selection_events(env: &WowLuaEnv) {
    env.exec(
        "selection_events = {}; world_events = 0; local frame = CreateFrame('Frame'); \
         frame:RegisterEvent('PLAYER_SPECIALIZATION_CHANGED'); \
         frame:RegisterEvent('UNIT_PORTRAIT_UPDATE'); \
         frame:RegisterEvent('PLAYER_ENTERING_WORLD'); \
         frame:SetScript('OnEvent', function(_, event, unit) \
             if event == 'PLAYER_ENTERING_WORLD' then \
                 world_events = world_events + 1 \
             else \
                 table.insert(selection_events, event .. ':' .. tostring(unit) .. ':' .. \
                     select(2, UnitClass('player')) .. ':' .. select(2, UnitRace('player'))) \
             end \
         end)",
    )
    .unwrap();
}

#[test]
fn saved_and_default_class_and_race_reach_addon_initialization() {
    for (config, expected) in [
        (SimConfig::default(), ("PALADIN".into(), "Human".into())),
        (mage_orc_config(), ("MAGE".into(), "Orc".into())),
    ] {
        let env = WowLuaEnv::new().unwrap();
        apply_initial_player_settings(&env, &config, None).unwrap();
        assert_eq!(load_initial_player_probe(&env), expected);
    }
}

/// The probe add-on reads the tree of the active config while it loads.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn talent_tree_at_addon_load(class: &str, spec: Option<&str>) -> u32 {
    let env = WowLuaEnv::new().unwrap();
    let selection = crate::class_spec::parse_selection(Some(class), spec, None).unwrap();
    apply_initial_player_settings(&env, &SimConfig::default(), selection.as_ref()).unwrap();
    load_initial_player_probe(&env);
    env.eval("return INITIAL_TALENT_TREE").unwrap()
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn addons_load_with_the_talent_tree_of_the_cli_class() {
    let trees = [
        850, 790, 774, 852, 795, 750, 786, 658, 720, 1000, 793, 854, 872,
    ];
    for (index, tree) in trees.into_iter().enumerate() {
        let class = (index + 1).to_string();
        assert_eq!(talent_tree_at_addon_load(&class, None), tree, "{class}");
    }
    assert_eq!(talent_tree_at_addon_load("12", Some("Devourer")), 854);
}

/// The class is set before the add-ons load and again after the start.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_cli_class_sends_no_talent_config_event_after_the_start() {
    let env = WowLuaEnv::new().unwrap();
    let selection = crate::class_spec::parse_selection(Some("Mage"), None, None).unwrap();
    apply_initial_player_settings(&env, &SimConfig::default(), selection.as_ref()).unwrap();
    env.exec(
        "config_events = 0; local frame = CreateFrame('Frame'); \
         frame:RegisterEvent('ACTIVE_COMBAT_CONFIG_CHANGED'); \
         frame:SetScript('OnEvent', function() config_events = config_events + 1 end)",
    )
    .unwrap();
    env.fire_event("PLAYER_ENTERING_WORLD").unwrap();
    crate::class_spec::schedule_selection(&env, selection.unwrap());
    env.exec_maybe_secure("", false).unwrap();
    assert_eq!(player_class_and_race(&env).0, "MAGE");
    assert_eq!(env.eval::<i32>("return config_events").unwrap(), 0);
    env.exec("A_Admin.SetPlayerClass(2)").unwrap();
    assert_eq!(env.eval::<i32>("return config_events").unwrap(), 1);
}

#[test]
fn cli_class_and_race_seed_addons_and_late_hook_preserves_final_selection() {
    let mut env = WowLuaEnv::new().unwrap();
    let args = Args::try_parse_from([
        "wow-sim",
        "--class",
        "Druid",
        "--race",
        "NightElf",
        "dump-tree",
    ])
    .unwrap();
    let selection = crate::class_spec::parse_selection(
        args.class.as_deref(),
        args.spec.as_deref(),
        args.race.as_deref(),
    )
    .unwrap()
    .unwrap();
    apply_initial_player_settings(&env, &mage_orc_config(), Some(&selection)).unwrap();
    assert_eq!(
        load_initial_player_probe(&env),
        ("DRUID".into(), "NightElf".into())
    );
    observe_selection_events(&env);
    env.exec(
        "local frame = CreateFrame('Frame'); frame:RegisterEvent('PLAYER_ENTERING_WORLD'); \
         frame:SetScript('OnEvent', function() \
             A_Admin.SetPlayerClass(8); A_Admin.SetPlayerRace(1) \
         end)",
    )
    .unwrap();
    env.fire_event("PLAYER_ENTERING_WORLD").unwrap();
    assert_eq!(player_class_and_race(&env), ("MAGE".into(), "Orc".into()));
    assert_eq!(
        env.eval::<String>("return table.concat(selection_events, ',')")
            .unwrap(),
        if cfg!(feature = "client-wowforever") {
            "PLAYER_SPECIALIZATION_CHANGED:player:MAGE:NightElf,UNIT_PORTRAIT_UPDATE:player:MAGE:NightElf"
        } else {
            "UNIT_PORTRAIT_UPDATE:player:MAGE:NightElf"
        }
    );
    env.exec("selection_events = {}").unwrap();
    crate::class_spec::schedule_selection(&env, selection);
    assert_eq!(env.eval::<i32>("return #selection_events").unwrap(), 0);

    env.exec_maybe_secure("", false).unwrap();
    assert_eq!(
        player_class_and_race(&env),
        ("DRUID".into(), "NightElf".into())
    );
    assert_eq!(
        env.eval::<String>("return table.concat(selection_events, ',')")
            .unwrap(),
        if cfg!(feature = "client-wowforever") {
            "PLAYER_SPECIALIZATION_CHANGED:player:DRUID:NightElf,UNIT_PORTRAIT_UPDATE:player:DRUID:NightElf"
        } else {
            "UNIT_PORTRAIT_UPDATE:player:DRUID:NightElf,PLAYER_SPECIALIZATION_CHANGED:player:DRUID:NightElf"
        }
    );
    env.exec_maybe_secure("", false).unwrap();
    assert_eq!(env.eval::<i32>("return #selection_events").unwrap(), 2);
    assert_eq!(env.eval::<i32>("return world_events").unwrap(), 1);

    let troll = RACE_DATA
        .iter()
        .position(|(name, _, _)| *name == "Troll")
        .unwrap();
    env.exec(&format!(
        "A_Admin.SetPlayerClass(4); A_Admin.SetPlayerRace({troll})"
    ))
    .unwrap();
    let observed = Rc::new(RefCell::new(None));
    let on_reload = Rc::clone(&observed);
    env.set_reload_loader(move |env, _| {
        *on_reload.borrow_mut() = Some(player_class_and_race(env));
        Ok(())
    });
    env.exec("ReloadUI()").unwrap();
    assert!(env.service_reload(&mut None).unwrap());
    let expected = ("ROGUE".into(), "Troll".into());
    assert_eq!(*observed.borrow(), Some(expected.clone()));
    assert_eq!(player_class_and_race(&env), expected);
}

#[test]
fn invalid_cli_class_or_race_does_not_change_player_state() {
    let env = WowLuaEnv::new().unwrap();
    let original = player_class_and_race(&env);
    for (class, race) in [(Some("Unknown Class"), None), (None, Some("NotARace"))] {
        assert!(crate::class_spec::parse_selection(class, None, race).is_err());
        assert_eq!(player_class_and_race(&env), original);
    }
}

/// The class list is that of `ChrClasses`; 6, 10, 12 and 13 are not in Forever.
#[test]
fn only_the_classes_of_the_client_can_be_selected() {
    let is_forever = cfg!(feature = "client-wowforever");
    let is_retail = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    for (index, name) in [
        (6, "Death Knight"),
        (10, "Monk"),
        (12, "Demon Hunter"),
        (13, "Evoker"),
    ] {
        for value in [index.to_string(), name.to_lowercase()] {
            let class = crate::class_spec::resolve_class(&value);
            if is_retail {
                assert_eq!(class, Ok(index));
            } else if is_forever {
                assert_eq!(
                    class.unwrap_err(),
                    format!(
                        "unknown class '{value}' for this client; valid classes: Warrior, Paladin, \
                         Hunter, Rogue, Priest, Shaman, Mage, Warlock, Druid"
                    )
                );
            }
        }
        let expected = if is_retail { index } else { 2 };
        if is_retail || is_forever {
            assert_eq!(saved_class_index(name), expected, "a saved {name}");
        }
    }
    assert_eq!(crate::class_spec::resolve_class("mage"), Ok(8));
    assert!(
        crate::class_spec::resolve_class("14").is_err(),
        "no playable class"
    );
    assert_eq!(saved_class_index("Mage"), 8);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wowforever"
))]
mod modern_specs {
    use super::*;

    #[test]
    fn cli_class_race_and_spec_are_visible_during_addon_initialization() {
        let env = WowLuaEnv::new().unwrap();
        observe_selection_events(&env);
        let args = Args::try_parse_from([
            "wow-sim",
            "--class",
            "Mage",
            "--spec",
            if cfg!(feature = "client-wowforever") {
                "Mage"
            } else {
                "Frost"
            },
            "--race",
            "Night Elf",
            "dump-tree",
        ])
        .unwrap();
        let selection = crate::class_spec::parse_selection(
            args.class.as_deref(),
            args.spec.as_deref(),
            args.race.as_deref(),
        )
        .unwrap()
        .unwrap();
        apply_initial_player_settings(&env, &SimConfig::default(), Some(&selection)).unwrap();
        assert_eq!(
            load_initial_player_probe(&env),
            ("MAGE".into(), "NightElf".into())
        );
        let expected_index = if cfg!(feature = "client-wowforever") {
            1
        } else {
            3
        };
        assert_eq!(
            env.eval::<i32>("return INITIAL_PLAYER_SPEC").unwrap(),
            expected_index
        );
        if cfg!(feature = "client-wowforever") {
            assert_eq!(
                env.eval::<i32>("return C_SpecializationInfo.GetSpecializationInfo(1)")
                    .unwrap(),
                1482
            );
        }
        assert_eq!(env.eval::<i32>("return #selection_events").unwrap(), 0);
    }

    #[test]
    fn spec_only_uses_initial_class_then_resolves_again_after_startup() {
        let env = WowLuaEnv::new().unwrap();
        let input = if cfg!(feature = "client-wowforever") {
            "1"
        } else {
            "Holy"
        };
        let selection = crate::class_spec::parse_selection(None, Some(input), None)
            .unwrap()
            .unwrap();
        apply_initial_player_settings(&env, &SimConfig::default(), Some(&selection)).unwrap();
        assert_eq!(
            load_initial_player_probe(&env),
            ("PALADIN".into(), "Human".into())
        );
        assert_eq!(env.eval::<i32>("return INITIAL_PLAYER_SPEC").unwrap(), 1);
        observe_selection_events(&env);
        env.exec(
            "local frame = CreateFrame('Frame'); frame:RegisterEvent('PLAYER_ENTERING_WORLD'); \
             frame:SetScript('OnEvent', function() A_Admin.SetPlayerClass(5) end)",
        )
        .unwrap();
        env.fire_event("PLAYER_ENTERING_WORLD").unwrap();
        if cfg!(feature = "client-wowforever") {
            assert_eq!(
                env.eval::<String>("return table.concat(selection_events, ',')")
                    .unwrap(),
                "PLAYER_SPECIALIZATION_CHANGED:player:PRIEST:Human"
            );
            env.exec("selection_events = {}").unwrap();
        }
        crate::class_spec::schedule_selection(&env, selection);
        env.exec_maybe_secure("", false).unwrap();
        assert_eq!(player_class_and_race(&env).0, "PRIEST");
        let expected_index = if cfg!(feature = "client-wowforever") {
            1
        } else {
            2
        };
        assert_eq!(
            env.eval::<i32>("return C_SpecializationInfo.GetSpecialization()")
                .unwrap(),
            expected_index
        );
        assert_eq!(
            env.eval::<String>("return table.concat(selection_events, ',')")
                .unwrap(),
            "PLAYER_SPECIALIZATION_CHANGED:player:PRIEST:Human"
        );
        assert_eq!(env.eval::<i32>("return world_events").unwrap(), 1);
    }

    #[test]
    fn spec_only_outside_initial_class_defers_to_post_startup_class() {
        let env = WowLuaEnv::new().unwrap();
        let original_spec = env.state().borrow().player.active_spec_index;
        let input = if cfg!(feature = "client-wowforever") {
            "Mage"
        } else {
            "Fire"
        };
        let selection = crate::class_spec::parse_selection(None, Some(input), Some("NightElf"))
            .unwrap()
            .unwrap();
        apply_initial_player_settings(&env, &SimConfig::default(), Some(&selection)).unwrap();
        assert_eq!(
            load_initial_player_probe(&env),
            ("PALADIN".into(), "NightElf".into())
        );
        assert_eq!(env.state().borrow().player.active_spec_index, original_spec);
        env.exec(
            "local frame = CreateFrame('Frame'); frame:RegisterEvent('PLAYER_ENTERING_WORLD'); \
             frame:SetScript('OnEvent', function() A_Admin.SetPlayerClass(8) end)",
        )
        .unwrap();
        env.fire_event("PLAYER_ENTERING_WORLD").unwrap();
        crate::class_spec::schedule_selection(&env, selection);
        env.exec_maybe_secure("", false).unwrap();
        assert_eq!(
            player_class_and_race(&env),
            ("MAGE".into(), "NightElf".into())
        );
        let expected_index = if cfg!(feature = "client-wowforever") {
            1
        } else {
            2
        };
        assert_eq!(
            env.eval::<i32>("return C_SpecializationInfo.GetSpecialization()")
                .unwrap(),
            expected_index
        );
    }
}

#[test]
fn headless_commands_ignore_saved_gui_player_preferences() {
    let session = tempfile::tempdir().unwrap();
    let mut saved = SimConfig::load_from_session_wtf(session.path());
    saved.player_class = "Mage".into();
    saved.player_race = "Orc".into();
    saved.save();
    for argv in [
        vec!["wow-sim", "dump-tree"],
        vec!["wow-sim", "lua-errors"],
        vec!["wow-sim", "run-tests", "Example"],
    ] {
        let args = Args::try_parse_from(argv).unwrap();
        let config = startup_player_config(&args, session.path());
        let defaults = SimConfig::default_for_session(session.path());
        assert_eq!(
            (config.player_class, config.player_race),
            (defaults.player_class, defaults.player_race)
        );
    }
}
