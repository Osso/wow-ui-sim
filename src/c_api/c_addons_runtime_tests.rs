use crate::lua_api::{AddonInfo, WowLuaEnv};
use crate::saved_variables::SavedVariablesManager;
use rilua::LuaApiMut;
use std::fs;
use std::path::PathBuf;
use tempfile::{TempDir, tempdir};

struct Fixture {
    root: TempDir,
    env: WowLuaEnv,
    manager: Option<SavedVariablesManager>,
}

impl Fixture {
    fn new(toc_extra: &str, source: &str) -> Self {
        let root = tempdir().unwrap();
        let addon = root.path().join("RuntimeProbe");
        fs::create_dir(&addon).unwrap();
        fs::write(
            addon.join("RuntimeProbe.toc"),
            format!("## Title: RuntimeProbe\n{toc_extra}\nRuntimeProbe.lua\n"),
        )
        .unwrap();
        fs::write(addon.join("RuntimeProbe.lua"), source).unwrap();
        let env = WowLuaEnv::new().unwrap();
        env.state().borrow_mut().addon_base_paths = vec![root.path().to_path_buf()];
        let mut manager = SavedVariablesManager::with_storage_dir(root.path().join("saved"));
        manager
            .init_for_addon(
                env.rilua_mut().state_mut(),
                "RuntimeProbe",
                &["ProbeDB".into()],
                &[],
            )
            .unwrap();
        manager
            .init_for_addon(
                env.rilua_mut().state_mut(),
                "HealthyProbe",
                &["HealthyDB".into()],
                &[],
            )
            .unwrap();
        env.exec(
            "ProbeDB = { value = 'preceding save' }; HealthyDB = { value = 'healthy baseline' }",
        )
        .unwrap();
        manager.save_all(env.rilua_mut().state_mut()).unwrap();
        Self {
            root,
            env,
            manager: Some(manager),
        }
    }

    fn saved_path(&self) -> PathBuf {
        self.root.path().join("saved/RuntimeProbe.lua")
    }

    fn load(&self) -> (bool, Option<String>) {
        self.env
            .eval("return C_AddOns.LoadAddOn('RuntimeProbe')")
            .unwrap()
    }

    fn assert_failed_owner_recovers(&mut self, expected: &str) {
        let saved = fs::read(self.saved_path()).unwrap();
        self.env
            .exec("ProbeDB.value = 'must not save'; HealthyDB.value = 'healthy unsaved edit'")
            .unwrap();
        let failures = self
            .env
            .state()
            .borrow()
            .addon_initialization_failures
            .clone();
        let error = failures.get("RuntimeProbe").expect("failed owner");
        assert!(error.contains(expected), "{error}");

        fs::write(
            self.root.path().join("RuntimeProbe/RuntimeProbe.toc"),
            "## Title: RuntimeProbe\nRuntimeProbe.lua\n",
        )
        .unwrap();
        fs::write(
            self.root.path().join("RuntimeProbe/RuntimeProbe.lua"),
            "ProbeDB.value = 'recovered edit'",
        )
        .unwrap();
        self.env.set_reload_loader(|env, manager| {
            let manager = manager.as_mut().unwrap();
            for (addon, variable) in [("RuntimeProbe", "ProbeDB"), ("HealthyProbe", "HealthyDB")] {
                manager.init_for_addon(
                    env.rilua_mut().state_mut(),
                    addon,
                    &[variable.into()],
                    &[],
                )?;
            }
            env.exec("assert(C_AddOns.LoadAddOn('RuntimeProbe'))")
        });
        self.env.exec("ReloadUI()").unwrap();
        assert!(self.env.service_reload(&mut self.manager).unwrap());
        self.env
            .exec("assert(ProbeDB.value == 'recovered edit' and HealthyDB.value == 'healthy unsaved edit')")
            .unwrap();
        assert_eq!(fs::read(self.saved_path()).unwrap(), saved);
        self.env.finalize_session(&mut self.manager).unwrap();
        let mut restored = rilua::Lua::new().unwrap();
        restored
            .exec(&fs::read_to_string(self.saved_path()).unwrap())
            .unwrap();
        restored
            .exec(&fs::read_to_string(self.root.path().join("saved/HealthyProbe.lua")).unwrap())
            .unwrap();
        restored.exec("assert(ProbeDB.value == 'recovered edit' and HealthyDB.value == 'healthy unsaved edit')").unwrap();
    }
}

#[test]
fn runtime_lua_file_failure_prevents_save_without_changing_load_return_values() {
    let mut fixture = Fixture::new("", "error('runtime file failure probe')");
    // The existing loader reports file failures as warnings while returning success.
    assert_eq!(fixture.load(), (true, None));
    fixture.assert_failed_owner_recovers("runtime file failure probe");
}

#[test]
fn runtime_addon_loaded_callback_failure_is_retained_with_a_custom_error_handler() {
    let mut fixture = Fixture::new(
        "",
        r#"
        seterrorhandler(function() end)
        local observer = CreateFrame('Frame')
        observer:RegisterEvent('ADDON_LOADED')
        observer:SetScript('OnEvent', function(_, _, name)
            if name == 'RuntimeProbe' then error('runtime callback failure probe') end
        end)
        "#,
    );
    assert_eq!(fixture.load(), (true, None));
    fixture.assert_failed_owner_recovers("runtime callback failure probe");
}

#[test]
fn runtime_xml_onload_callback_failure_is_retained() {
    let mut fixture = Fixture::new("Frames.xml", "RuntimeProbeCodeRan = true");
    fs::write(
        fixture.root.path().join("RuntimeProbe/Frames.xml"),
        r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="RuntimeOnLoadProbe" parent="UIParent">
                <Scripts><OnLoad>
                    RuntimeOnLoadProbeRan = true
                    self.onLoadProbeRan = true
                    error('runtime OnLoad failure probe')
                </OnLoad></Scripts>
            </Frame>
        </Ui>"#,
    )
    .unwrap();
    assert_eq!(fixture.load(), (true, None));
    fixture
        .env
        .exec(
            "assert(RuntimeOnLoadProbe ~= nil and type(RuntimeOnLoadProbe:GetScript('OnLoad')) == 'function'); \
             assert(RuntimeOnLoadProbeRan == true and RuntimeOnLoadProbe.onLoadProbeRan == true)",
        )
        .unwrap();
    fixture.assert_failed_owner_recovers("runtime OnLoad failure probe");
}

#[test]
fn failed_required_dependency_of_an_enabled_runtime_addon_prevents_save() {
    let mut fixture = Fixture::new(
        "## Dependencies: AbsentRequiredProbe",
        "RuntimeProbeCodeRan = true",
    );
    let (loaded, reason) = fixture.load();
    assert!(!loaded);
    let missing_reason = if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        "DEP_MISSING"
    } else {
        "AbsentRequiredProbe"
    };
    assert!(reason.unwrap().contains(missing_reason));
    assert!(
        fixture
            .env
            .eval::<bool>("return RuntimeProbeCodeRan == nil")
            .unwrap()
    );
    fixture.assert_failed_owner_recovers(missing_reason);
}

#[test]
fn runtime_optional_dependency_loads_before_required_dependency() {
    let root = tempdir().unwrap();
    for (name, metadata, source) in [
        (
            "RuntimeOrderParent",
            "## OptionalDeps: RuntimeOrderOptional\n## Dependencies: RuntimeOrderRequired\n",
            "table.insert(runtimeDependencyOrder, 'parent')",
        ),
        (
            "RuntimeOrderRequired",
            "",
            "table.insert(runtimeDependencyOrder, 'required')",
        ),
        (
            "RuntimeOrderOptional",
            "",
            "table.insert(runtimeDependencyOrder, 'optional')",
        ),
    ] {
        let directory = root.path().join(name);
        fs::create_dir(&directory).unwrap();
        fs::write(
            directory.join(format!("{name}.toc")),
            format!("## Title: {name}\n{metadata}{name}.lua\n"),
        )
        .unwrap();
        fs::write(directory.join(format!("{name}.lua")), source).unwrap();
    }

    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().addon_base_paths = vec![root.path().to_path_buf()];
    env.exec("runtimeDependencyOrder = {}").unwrap();
    env.exec("assert(C_AddOns.LoadAddOn('RuntimeOrderParent'))")
        .unwrap();
    env.exec("assert(table.concat(runtimeDependencyOrder, ',') == 'optional,required,parent')")
        .unwrap();
}

#[test]
fn absent_disabled_optional_probes_and_nil_observations_do_not_reject_a_complete_save() {
    let mut fixture = Fixture::new(
        "## OptionalDeps: AbsentOptionalProbe",
        "local _ = OptionalRuntimeGlobalProbe; RuntimeProbeCodeRan = true",
    );
    fixture.env.register_addon(AddonInfo {
        folder_name: "DisabledRuntimeProbe".into(),
        enabled: false,
        ..Default::default()
    });
    fixture
        .env
        .exec(
            "local loaded, reason = C_AddOns.LoadAddOn('AbsentOptionalProbe'); \
             assert(loaded == false and reason == 'MISSING'); \
             loaded, reason = C_AddOns.LoadAddOn('DisabledRuntimeProbe'); \
             assert(loaded == false and reason == 'DISABLED')",
        )
        .unwrap();
    assert_eq!(fixture.load(), (true, None));
    assert!(
        fixture
            .env
            .eval::<bool>("return RuntimeProbeCodeRan == true")
            .unwrap()
    );
    fixture.env.exec("ProbeDB.value = 'complete save'").unwrap();
    fixture.env.finalize_session(&mut fixture.manager).unwrap();
    let saved = fs::read_to_string(fixture.saved_path()).unwrap();
    assert!(saved.contains("complete save"), "{saved}");
}

struct ScreenDependencyFixture {
    _root: TempDir,
    env: WowLuaEnv,
}

impl ScreenDependencyFixture {
    fn new(probe_toc_extra: &str) -> Self {
        let root = tempdir().unwrap();
        let probe = root.path().join("RuntimeScreenProbe");
        fs::create_dir(&probe).unwrap();
        fs::write(
            probe.join("RuntimeScreenProbe.toc"),
            format!("## Title: RuntimeScreenProbe\n{probe_toc_extra}\nRuntimeScreenProbe.lua\n"),
        )
        .unwrap();
        fs::write(
            probe.join("RuntimeScreenProbe.lua"),
            "RuntimeScreenProbeRan = true",
        )
        .unwrap();

        let glue_only = root.path().join("Blizzard_GlueOnlyProbe");
        fs::create_dir(&glue_only).unwrap();
        fs::write(
            glue_only.join("Blizzard_GlueOnlyProbe.toc"),
            "## Title: Blizzard_GlueOnlyProbe\n## AllowLoad: Glue\nBlizzard_GlueOnlyProbe.lua\n",
        )
        .unwrap();
        fs::write(
            glue_only.join("Blizzard_GlueOnlyProbe.lua"),
            "Blizzard_GlueOnlyProbeRan = true",
        )
        .unwrap();

        let env = WowLuaEnv::new().unwrap();
        env.state().borrow_mut().addon_base_paths = vec![root.path().to_path_buf()];
        Self { _root: root, env }
    }

    fn load(&self) -> (bool, Option<String>) {
        self.env
            .eval("return C_AddOns.LoadAddOn('RuntimeScreenProbe')")
            .unwrap()
    }

    fn probe_ran(&self) -> bool {
        self.env
            .eval("return RuntimeScreenProbeRan == true")
            .unwrap()
    }

    fn glue_only_loaded(&self) -> bool {
        self.env
            .eval("return Blizzard_GlueOnlyProbeRan == true")
            .unwrap()
    }
}

#[test]
fn runtime_required_dependency_for_another_screen_still_blocks_load() {
    let fixture = ScreenDependencyFixture::new("## Dependencies: Blizzard_GlueOnlyProbe");
    let (loaded, reason) = fixture.load();
    assert!(
        !loaded,
        "a required Glue-only dependency must still block a Game-screen runtime load"
    );
    let reason = reason.expect("a blocked load should report a reason");
    assert_eq!(reason, "DEP_WRONG_ACTIVE_INTERFACE");
    assert!(!fixture.probe_ran(), "blocked addon files must not run");
    assert!(!fixture.glue_only_loaded());
}

#[test]
fn runtime_optional_dependency_for_another_screen_is_skipped() {
    let fixture = ScreenDependencyFixture::new("## OptionalDeps: Blizzard_GlueOnlyProbe");
    assert_eq!(fixture.load(), (true, None));
    assert!(fixture.probe_ran());
    assert!(!fixture.glue_only_loaded());
}

#[test]
fn runtime_screen_annotated_dependency_is_skipped_outside_its_screen() {
    let fixture = ScreenDependencyFixture::new("## Dep: Blizzard_GlueOnlyProbe [AllowLoad glue]");
    assert_eq!(fixture.load(), (true, None));
    assert!(fixture.probe_ran());
    assert!(!fixture.glue_only_loaded());
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn write_load_probe(
    root: &std::path::Path,
    name: &str,
    version: impl std::fmt::Display,
    script: &str,
) -> PathBuf {
    let dir = root.join(name);
    fs::create_dir(&dir).unwrap();
    let toc = dir.join(format!("{name}.toc"));
    fs::write(
        &toc,
        format!("## Interface: {version}\n## Title: {name}\nProbe.lua\n"),
    )
    .unwrap();
    fs::write(dir.join("Probe.lua"), script).unwrap();
    toc
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn addon_metadata_and_load_errors_follow_real_toc_loads() {
    let root = tempdir().unwrap();
    let env = WowLuaEnv::new().unwrap();
    let version = crate::client_profile::ACTIVE_INTERFACE_VERSION;
    let healthy = write_load_probe(root.path(), "HealthyProbe", version, "HealthyLoaded=true");
    let failing = write_load_probe(
        root.path(),
        "FailingProbe",
        version - 1,
        "error('fixture initialization failure')",
    );
    crate::loader::load_addon(&env.loader_env(), &healthy).unwrap();
    let first_record = env.state().borrow().lua_error_records.len();
    let _result = crate::loader::load_addon(&env.loader_env(), &failing);
    env.record_addon_initialization_errors_since(first_record);
    env.exec(&format!(
        r#"
        assert(C_AddOns.GetAddOnInterfaceVersion('HealthyProbe')=={version})
        assert(C_AddOns.GetAddOnInterfaceVersion('FailingProbe')=={older})
        assert(not C_AddOns.DoesAddOnHaveLoadError('HealthyProbe'))
        assert(C_AddOns.DoesAddOnHaveLoadError('FailingProbe'))
    "#,
        older = version - 1
    ))
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn addon_interface_version_prefers_highest_compatible_declaration() {
    let root = tempdir().unwrap();
    let env = WowLuaEnv::new().unwrap();
    let version = crate::client_profile::ACTIVE_INTERFACE_VERSION;
    let mixed = write_load_probe(
        root.path(),
        "MixedProbe",
        format!("{}, {}, {}", version - 2, version + 1, version - 3),
        "MixedProbeValue = 1",
    );
    crate::loader::load_addon(&env.loader_env(), &mixed).unwrap();
    env.exec(&format!(
        "assert(C_AddOns.GetAddOnInterfaceVersion('MixedProbe') == {})",
        version - 2
    ))
    .unwrap();
    let exact = write_load_probe(
        root.path(),
        "ExactProbe",
        format!("{}, {}", version + 5, version),
        "ExactProbeValue=1",
    );
    crate::loader::load_addon(&env.loader_env(), &exact).unwrap();
    env.exec(&format!(
        "assert(C_AddOns.GetAddOnInterfaceVersion('ExactProbe') == {version})"
    ))
    .unwrap();
}

/// Longer than the 200 ms runtime limit, far below the 19000 ms load limit.
const SLOW: &str =
    "local start = debugprofilestop(); while debugprofilestop() - start < 300 do end";

/// A tainted frame handler that runs `body` on `PLAYER_MONEY`.
fn money_handler(body: &str) -> String {
    format!(
        "local frame = CreateFrame('Frame'); frame:RegisterEvent('PLAYER_MONEY')
         frame:SetScript('OnEvent', function() {body} end)"
    )
}

fn write_runtime_addon(root: &std::path::Path, name: &str, toc_extra: &str, files: &[&str]) {
    let directory = root.join(name);
    fs::create_dir(&directory).unwrap();
    let mut toc = format!("{toc_extra}\n");
    for (index, source) in files.iter().enumerate() {
        fs::write(directory.join(format!("{index}.lua")), source).unwrap();
        toc.push_str(&format!("{index}.lua\n"));
    }
    fs::write(directory.join(format!("{name}.toc")), toc).unwrap();
}

/// A session after world entry, where the runtime limit applies outside a load.
fn session_after_world_entry(root: &std::path::Path) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().addon_base_paths = vec![root.to_path_buf()];
    env.state().borrow_mut().startup_script_watchdog_phase = false;
    env
}

#[test]
fn files_load_under_the_long_limit_until_the_load_depth_is_zero_again() {
    let root = tempdir().unwrap();
    let handler = money_handler(&format!("{SLOW}; HandlerDone = true"));
    write_runtime_addon(root.path(), "HandlerProbe", "", &[&handler]);
    let slow_outer = format!("{SLOW}; OuterDone = true");
    let outer = ["C_AddOns.LoadAddOn('InnerProbe')", &slow_outer];
    write_runtime_addon(root.path(), "OuterProbe", "", &outer);
    let slow_inner = format!("{SLOW}; InnerDone = true");
    let inner = ["error('broken file')", &slow_inner];
    write_runtime_addon(root.path(), "InnerProbe", "", &inner);
    let env = session_after_world_entry(root.path());

    env.exec("C_AddOns.LoadAddOn('HandlerProbe'); C_AddOns.LoadAddOn('OuterProbe')")
        .unwrap();
    env.exec("assert(InnerDone and OuterDone)").unwrap();

    env.fire_event("PLAYER_MONEY").unwrap();
    env.exec("assert(HandlerDone == nil, 'the runtime limit is back')")
        .unwrap();
}

/// Files of a probe whose `ADDON_LOADED` handler is slow.
fn slow_addon_loaded(name: &str, done: &str) -> String {
    format!(
        "local frame = CreateFrame('Frame'); frame:RegisterEvent('ADDON_LOADED')
         frame:SetScript('OnEvent', function(_, _, loaded)
             if loaded == '{name}' then {done}Started = true; {SLOW}; {done} = true end
         end)"
    )
}

#[test]
fn a_load_on_demand_addon_has_the_short_limit_again_at_addon_loaded() {
    let root = tempdir().unwrap();
    let handler = slow_addon_loaded("LodProbe", "LoadedDone");
    write_runtime_addon(
        root.path(),
        "LodProbe",
        "## LoadOnDemand: 1\nProbe.xml",
        &[&handler],
    );
    fs::write(
        root.path().join("LodProbe/Probe.xml"),
        format!(
            "<Ui><Frame name=\"LodProbeFrame\"><Scripts><OnLoad>{}; OnLoadDone = true</OnLoad>\
             </Scripts></Frame></Ui>",
            SLOW.replace('<', "&lt;")
        ),
    )
    .unwrap();
    let env = session_after_world_entry(root.path());

    env.exec("C_AddOns.LoadAddOn('LodProbe')").unwrap();

    env.exec("assert(OnLoadDone, 'OnLoad runs under the long limit')")
        .unwrap();
    env.exec("assert(LoadedDoneStarted and LoadedDone == nil, 'the handler is too slow')")
        .unwrap();
}

#[test]
fn an_enclosing_load_keeps_the_long_limit_at_the_addon_loaded_of_a_nested_load() {
    let root = tempdir().unwrap();
    let handler = slow_addon_loaded("NestedProbe", "NestedDone");
    write_runtime_addon(root.path(), "NestedProbe", "", &[&handler]);
    let outer = ["C_AddOns.LoadAddOn('NestedProbe')"];
    write_runtime_addon(root.path(), "EnclosingProbe", "", &outer);
    let env = session_after_world_entry(root.path());

    env.exec("C_AddOns.LoadAddOn('EnclosingProbe')").unwrap();

    env.exec("assert(NestedDone)").unwrap();
}

#[test]
fn a_running_handler_does_not_time_the_files_of_a_load() {
    let root = tempdir().unwrap();
    let slow = format!("{SLOW}; SlowFileDone = true");
    write_runtime_addon(root.path(), "SlowProbe", "## AllowLoad: 1", &[&slow]);
    let handler = money_handler("C_AddOns.LoadAddOn('SlowProbe'); LoadReturned = true");
    write_runtime_addon(root.path(), "CallerProbe", "", &[&handler]);
    let env = session_after_world_entry(root.path());

    env.exec("C_AddOns.LoadAddOn('CallerProbe')").unwrap();
    env.fire_event("PLAYER_MONEY").unwrap();

    env.exec("assert(SlowFileDone and LoadReturned)").unwrap();
}
