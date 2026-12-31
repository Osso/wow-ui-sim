//! Scripts run under the source stored at their installation, not under the
//! taint of the code whose call fires them (requests 78 and 80). `Click`,
//! `EditBox:SetText` and `Slider:SetValue` pass a tainted caller on (request 81).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with_helpers() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        Seen = {}
        function record(key) Seen[key] = debug.getstacktaint() or 'secure' end
        function as_addon(name, body)
            local function run() body(); Seen.after = debug.getstacktaint() or 'secure' end
            debug.setobjecttaint(run, name)
            assert(securecall(pcall, run))
        end
        "#,
    )
    .unwrap();
    env
}

fn seen(env: &WowLuaEnv, key: &str) -> String {
    env.eval(&format!("return Seen.{key} or 'not run'"))
        .unwrap()
}

#[test]
fn secure_scripts_stay_secure_when_an_addon_fires_them() {
    let env = env_with_helpers();
    env.exec(
        r#"
        local button = CreateFrame('Button')
        button:Hide()
        button:SetScript('OnShow', function() record('show') end)
        button:SetScript('OnHide', function() record('hide') end)
        button:SetScript('OnAttributeChanged', function() record('attribute') end)
        as_addon('CallerAddon', function()
            button:Show()
            button:SetAttribute('probe', 1)
            button:Hide()
        end)
        "#,
    )
    .unwrap();
    for key in ["show", "hide", "attribute"] {
        assert_eq!(seen(&env, key), "secure", "{key}");
    }
    assert_eq!(seen(&env, "after"), "CallerAddon", "caller restored");
}

#[test]
fn a_secure_caller_keeps_the_source_of_an_addon_function_but_not_of_a_script() {
    let env = env_with_helpers();
    env.exec(
        r#"
        local function addon() end
        local function failing_addon() error('add-on failure') end
        debug.setobjecttaint(addon, 'CalledAddon')
        debug.setobjecttaint(failing_addon, 'CalledAddon')
        local button = CreateFrame('Button')
        button:Hide()
        button:SetScript('OnShow', addon)
        for key, call in pairs({
            direct = function() addon() end,
            caught = function() pcall(failing_addon) end,
            handled = function() xpcall(failing_addon, function() end) end,
            script = function() button:Show() end,
            securecall = function() securecall(addon) end,
        }) do
            securecall(function() call(); record(key) end)
        end
        "#,
    )
    .unwrap();
    for key in ["direct", "caught", "handled"] {
        assert_eq!(seen(&env, key), "CalledAddon", "{key}");
    }
    for key in ["script", "securecall"] {
        assert_eq!(seen(&env, key), "secure", "{key}");
    }
}

#[test]
fn caller_source_returns_after_a_failing_script() {
    let env = env_with_helpers();
    env.exec(
        r#"
        seterrorhandler(function() record('handler') end)
        local frame = CreateFrame('Frame')
        frame:Hide()
        frame:SetScript('OnShow', function() error('script failure') end)
        as_addon('CallerAddon', function() frame:Show() end)
        "#,
    )
    .unwrap();
    assert_eq!(seen(&env, "after"), "CallerAddon");
}

#[test]
fn untagged_function_installed_by_an_addon_runs_under_that_addon() {
    let env = env_with_helpers();
    env.exec(
        r#"
        SourceFrame = CreateFrame('Frame')
        SourceFrame:Hide()
        SharedHandler = function() record('shared') end
        as_addon('InstallingAddon', function()
            SourceFrame:SetScript('OnShow', SharedHandler)
        end)
        SourceFrame:Show()
        "#,
    )
    .unwrap();
    assert_eq!(seen(&env, "shared"), "InstallingAddon");
    env.exec("SharedHandler(); assert(Seen.shared == 'secure', 'the function is not stamped')")
        .unwrap();

    env.exec(
        r#"
        SourceFrame:SetScript('OnShow', nil)
        SourceFrame:SetScript('OnShow', SharedHandler)
        SourceFrame:Hide()
        as_addon('CallerAddon', function() SourceFrame:Show() end)
        "#,
    )
    .unwrap();
    assert_eq!(seen(&env, "shared"), "secure", "no old source remains");
}

#[test]
fn hook_runs_under_its_hooker_and_the_original_keeps_its_source() {
    let env = env_with_helpers();
    env.exec(
        r#"
        local frame = CreateFrame('Frame')
        frame:Hide()
        frame:SetScript('OnShow', function() record('original') end)
        local sharedHook = function() record('addonHook') end
        as_addon('HookingAddon', function() frame:HookScript('OnShow', sharedHook) end)
        frame:HookScript('OnShow', function() record('secureHook') end)
        as_addon('CallerAddon', function() frame:Show() end)
        "#,
    )
    .unwrap();
    assert_eq!(seen(&env, "original"), "secure");
    assert_eq!(seen(&env, "addonHook"), "HookingAddon");
    assert_eq!(seen(&env, "secureHook"), "secure", "hook source leaked");
    assert_eq!(seen(&env, "after"), "CallerAddon");
}

#[test]
fn hook_without_a_script_is_a_plain_installation() {
    let env = env_with_helpers();
    let (returned, same): (bool, bool) = env
        .eval(
            r#"
            local frame = CreateFrame('Frame')
            frame:Hide()
            local hook = function() record('hook') end
            local returned
            as_addon('HookingAddon', function() returned = frame:HookScript('OnShow', hook) end)
            frame:Show()
            return returned, frame:GetScript('OnShow') == hook
            "#,
        )
        .unwrap();
    assert!(returned && same);
    assert_eq!(seen(&env, "hook"), "HookingAddon");
}

/// The simulator creates these values on first read. The client has them before
/// any addon runs, so the read must not taint them.
#[test]
fn values_created_on_first_read_do_not_take_the_reader_taint() {
    let env = env_with_helpers();
    let secure: (bool, bool) = env
        .eval(
            r#"
            as_addon('ReadingAddon', function()
                local _ = { ERR_FIRST_READ_PROBE, Constants.FirstReadProbe }
            end)
            return (issecurevariable(_G, 'ERR_FIRST_READ_PROBE')),
                (issecurevariable(Constants, 'FirstReadProbe'))
            "#,
        )
        .unwrap();
    assert_eq!(secure, (true, true));
}

#[test]
fn a_color_constant_does_not_take_the_reader_taint() {
    let env = env_with_helpers();
    crate::common::load_color_globals(&env);
    let secure: (bool, bool) = env
        .eval(
            r#"
            as_addon('ReadingAddon', function() local _ = NORMAL_FONT_COLOR end)
            return (issecurevariable(_G, 'NORMAL_FONT_COLOR')),
                (issecurevariable(NORMAL_FONT_COLOR, 'r'))
            "#,
        )
        .unwrap();
    assert_eq!(secure, (true, true));
}

#[test]
fn layout_update_does_not_take_the_source_of_a_child_change() {
    let env = env_with_helpers();
    env.exec(
        r#"
        local function layoutFrame(key)
            local layout = CreateFrame('Frame', nil, UIParent)
            layout:SetSize(10, 10)
            layout.IsLayoutFrame, layout.OnUpdate = function() return true end, function() record(key) end
            layout.MarkDirty = function(self) self:SetScript('OnUpdate', self.OnUpdate) end
            return layout
        end
        local shown, resized, retexted = layoutFrame('show'), layoutFrame('width'), layoutFrame('text')
        local shownChild, resizedChild = CreateFrame('Frame', nil, shown), CreateFrame('Frame', nil, resized)
        shownChild:Hide()
        local text = retexted:CreateFontString(nil, 'ARTWORK', 'GameFontNormal')
        for _, layout in ipairs({ shown, resized, retexted }) do layout:SetScript('OnUpdate', nil) end
        as_addon('CallerAddon', function()
            shownChild:Show()
            resizedChild:SetWidth(25)
            text:SetText('changed')
        end)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    for key in ["show", "width", "text"] {
        assert_eq!(seen(&env, key), "secure", "{key}");
    }
    assert_eq!(seen(&env, "after"), "CallerAddon", "caller restored");
}

#[test]
fn click_from_an_addon_keeps_its_source_and_a_host_click_does_not() {
    let env = env_with_helpers();
    env.exec(
        r#"
        ClickProbe = CreateFrame('Button', 'ClickProbe', UIParent)
        for _, script in ipairs({ 'PreClick', 'OnClick', 'PostClick' }) do
            ClickProbe:SetScript(script, function() record(script) end)
        end
        as_addon('CallerAddon', function() ClickProbe:Click() end)
        "#,
    )
    .unwrap();
    for key in ["PreClick", "OnClick", "PostClick", "after"] {
        assert_eq!(seen(&env, key), "CallerAddon", "{key}");
    }

    env.exec("ClickProbe:Click()").unwrap();
    assert_eq!(seen(&env, "OnClick"), "secure", "secure caller");

    env.exec("Seen = {}").unwrap();
    let id = env.state().borrow().widgets.get_id_by_name("ClickProbe");
    env.send_click(id.expect("probe button")).unwrap();
    assert_eq!(seen(&env, "OnClick"), "secure", "host click");
}

#[test]
fn value_and_text_scripts_take_the_source_of_a_tainted_caller() {
    let env = env_with_helpers();
    env.exec(
        r#"
        local slider = CreateFrame('Slider')
        slider:SetMinMaxValues(0, 10)
        local box = CreateFrame('EditBox')
        slider:SetScript('OnValueChanged', function() record('value') end)
        box:SetScript('OnTextSet', function() record('text') end)
        as_addon('CallerAddon', function() slider:SetValue(5); box:SetText('addon') end)
        CallerSeen, Seen = Seen, {}
        slider:SetValue(6)
        box:SetText('secure')
        "#,
    )
    .unwrap();
    for key in ["value", "text", "after"] {
        let caller: String = env.eval(&format!("return CallerSeen.{key}")).unwrap();
        assert_eq!(caller, "CallerAddon", "{key}");
    }
    for key in ["value", "text"] {
        assert_eq!(seen(&env, key), "secure", "{key} from a secure caller");
    }
}

#[test]
fn secure_click_runs_an_addon_script_under_that_addon_and_a_tag_wins_over_the_caller() {
    let env = env_with_helpers();
    env.exec(
        r#"
        local button = CreateFrame('Button')
        local installed = function() record('installed') end
        as_addon('InstallingAddon', function() button:SetScript('OnClick', installed) end)
        button:Click()

        local tagged = function() record('tagged') end
        debug.setobjecttaint(tagged, 'HandlerAddon')
        button:SetScript('OnClick', tagged)
        as_addon('CallerAddon', function() button:Click() end)
        "#,
    )
    .unwrap();
    assert_eq!(seen(&env, "installed"), "InstallingAddon");
    assert_eq!(seen(&env, "tagged"), "HandlerAddon");
    assert_eq!(seen(&env, "after"), "CallerAddon", "caller restored");
}

#[test]
fn enable_and_animation_scripts_keep_the_stored_source() {
    let env = env_with_helpers();
    env.exec(
        r#"
        local button = CreateFrame('Button')
        button:SetScript('OnDisable', function() record('disable') end)
        button:SetScript('OnEnable', function() record('enable') end)
        local group = CreateFrame('Frame'):CreateAnimationGroup()
        group:CreateAnimation('Alpha'):SetDuration(1)
        group:SetScript('OnPlay', function() record('play') end)
        group:SetScript('OnStop', function() record('stop') end)
        as_addon('CallerAddon', function()
            button:Disable()
            button:Enable()
            group:Play()
            group:Stop()
        end)
        "#,
    )
    .unwrap();
    for key in ["disable", "enable", "play", "stop"] {
        assert_eq!(seen(&env, key), "secure", "{key}");
    }
}

#[test]
fn click_by_another_addon_follows_the_client_order_of_installer_and_caller() {
    let env = env_with_helpers();
    env.exec(
        r#"
        local button = CreateFrame('Button')
        local installed = function() record('installed') end
        as_addon('InstallingAddon', function() button:SetScript('OnClick', installed) end)
        as_addon('CallerAddon', function() button:Click() end)
        "#,
    )
    .unwrap();
    let retail_family = wow_ui_sim::client_profile::ACTIVE.shares_retail_12_api();
    let expected = if retail_family {
        "InstallingAddon"
    } else {
        "CallerAddon"
    };
    assert_eq!(seen(&env, "installed"), expected);
    assert_eq!(seen(&env, "after"), "CallerAddon", "caller restored");
}

#[test]
fn closure_taint_wins_over_the_installer_and_the_caller_of_a_click() {
    let env = env_with_helpers();
    env.exec(
        r#"
        local button = CreateFrame('Button')
        local handler
        as_addon('CreatorAddon', function() handler = function() record('created') end end)
        as_addon('InstallingAddon', function() button:SetScript('OnClick', handler) end)
        button:Click()
        FromSecure = Seen.created
        as_addon('CallerAddon', function() button:Click() end)
        "#,
    )
    .unwrap();
    let from_secure: String = env.eval("return tostring(FromSecure)").unwrap();
    assert_eq!(from_secure, "CreatorAddon", "secure caller");
    assert_eq!(seen(&env, "created"), "CreatorAddon", "addon caller");
}

#[test]
fn rawset_installed_by_an_addon_taints_the_slot_it_writes() {
    let env = env_with_helpers();
    let (secure, source): (bool, Option<String>) = env
        .eval(
            r#"
            local observer = CreateFrame('Frame')
            observer:RegisterEvent('PLAYER_LOGIN')
            as_addon('InstallingAddon', function() observer:SetScript('OnEvent', rawset) end)
            A_Admin.FireEvent('PLAYER_LOGIN', 1)
            return issecurevariable(observer, 'PLAYER_LOGIN')
            "#,
        )
        .unwrap();
    assert!(!secure);
    assert_eq!(source.as_deref(), Some("InstallingAddon"));
}
