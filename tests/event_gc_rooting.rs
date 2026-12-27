//! Payload roots must outlive a failed callback and its Lua error handler.
use rilua::Val;
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn native_aura_event_payload_survives_collection_in_error_handler() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        errors = 0
        deliveries = 0
        seterrorhandler(function()
            errors = errors + 1
            collectgarbage('collect')
        end)
        local first = CreateFrame('Frame')
        first:RegisterEvent('UNIT_AURA')
        first:SetScript('OnEvent', function() error('audit native first listener') end)
        local second = CreateFrame('Frame')
        second:RegisterEvent('UNIT_AURA')
        second:SetScript('OnEvent', function(_, event, unit, info)
            assert(event == 'UNIT_AURA' and unit == 'player' and info.isFullUpdate == true)
            deliveries = deliveries + 1
        end)
        A_Admin.AddBuff(19750, 'Audit Aura', 136243, 60, 1)
        assert(deliveries == 1 and errors == 1)
    "#,
    )
    .unwrap();
}

#[test]
fn host_event_payload_survives_collection_in_error_handler() {
    assert_host_event_payload(false);
}

#[test]
fn loader_event_payload_survives_collection_in_error_handler() {
    assert_host_event_payload(true);
}

fn assert_host_event_payload(loader: bool) {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        errors = 0
        deliveries = 0
        seterrorhandler(function()
            errors = errors + 1
            collectgarbage('collect')
        end)
        local first = CreateFrame('Frame')
        first:RegisterEvent('UNIT_AURA')
        first:SetScript('OnEvent', function() error('audit first listener') end)
        local second = CreateFrame('Frame')
        second:RegisterEvent('UNIT_AURA')
        second:SetScript('OnEvent', function(_, event, unit, info)
            assert(event == 'UNIT_AURA' and unit == 'audit-unit')
            assert(info.marker == 41 and info.child.text == 'audit-child')
            deliveries = deliveries + 1
        end)
    "#,
    )
    .unwrap();
    let payload: Val = env
        .eval("return {marker=41, child={text='audit-child'}}")
        .unwrap();
    let args = [env.lua_string("audit-unit"), payload];
    if loader {
        env.loader_env()
            .fire_event_with_args("UNIT_AURA", &args)
            .unwrap();
    } else {
        env.fire_event_with_args("UNIT_AURA", &args).unwrap();
    }
    env.exec("assert(deliveries == 1 and errors == 1)").unwrap();
}

/// The Wrath client sends no power event here.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn power_arguments_survive_a_collection_between_two_events() {
    let env = WowLuaEnv::new().unwrap();
    // The full token as a constant would itself keep the interned string alive.
    env.exec(
        r#"
        deliveries = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('UNIT_POWER_UPDATE')
        listener:RegisterEvent('UNIT_POWER_FREQUENT')
        listener:SetScript('OnEvent', function(_, event, unit, token)
            assert(unit == 'player')
            deliveries[#deliveries + 1] = token:sub(1, 6)..'|'..token:sub(7)
            token = nil
            collectgarbage('collect')
        end)
        A_Admin.SetPlayerPower(40, 100, 4)
        assert(#deliveries == 2, #deliveries)
        for _, text in ipairs(deliveries) do assert(text == 'COMBO_|POINTS', text) end
    "#,
    )
    .unwrap();
}

/// Lua code of the tests below: free the unreferenced objects, then take their memory again.
const COLLECT_LUA: &str = r#"
    function CollectAndReuse()
        collectgarbage('collect')
        reused = {}
        for i = 1, 200 do reused[i] = { function() return i end, 'reused ' .. i } end
    end
"#;

fn collecting_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(COLLECT_LUA).unwrap();
    env
}

/// The template `GcPrecall`: the precall of `script` removes the normal script, which has no
/// other reference, and collects garbage.
fn env_with_collecting_precall(script: &str) -> WowLuaEnv {
    let env = collecting_env();
    let root = tempfile::tempdir().unwrap();
    let toc = root.path().join("GcPrecall.toc");
    std::fs::write(&toc, "## Title: GC precall probe\nGcPrecall.xml\n").unwrap();
    let xml = format!(
        r#"
<Ui>
    <Frame name="GcPrecall" intrinsic="true">
        <Scripts>
            <{script} intrinsicOrder="precall">RemoveNormalScript(self)</{script}>
        </Scripts>
    </Frame>
</Ui>
"#
    );
    std::fs::write(root.path().join("GcPrecall.xml"), xml).unwrap();
    env.exec(&format!(
        r#"
        runs = 0
        function RemoveNormalScript(self)
            if not armed then return end
            armed = false
            self:SetScript('{script}', nil)
            CollectAndReuse()
        end
        "#
    ))
    .unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    env
}

/// A dispatch copies its scripts at the start, so the removed script still runs once.
#[test]
fn edit_box_scripts_survive_a_collection_in_the_precall() {
    for (script, prepare, action) in [
        ("OnTextSet", "", "box:SetText('typed')"),
        ("OnEditFocusGained", "", "box:SetFocus()"),
        ("OnEditFocusLost", "box:SetFocus()", "box:ClearFocus()"),
    ] {
        let env = env_with_collecting_precall(script);
        let result: String = env
            .eval(&format!(
                r#"
                local box = CreateFrame('EditBox', nil, UIParent, 'GcPrecall')
                box:SetAutoFocus(false)
                box:ClearFocus()
                box:SetScript('{script}', function(self)
                    assert(self == box)
                    runs = runs + 1
                end)
                {prepare}
                assert(runs == 0)
                armed = true
                {action}
                return runs .. ' ' .. tostring(armed)
                "#
            ))
            .unwrap();
        assert_eq!(result, "1 false", "{script}");
    }
}

#[test]
fn cursor_script_of_a_spell_book_pickup_survives_a_collection_in_the_precall() {
    let env = env_with_collecting_precall("OnEvent");
    let result: String = env
        .eval(
            r#"
            local listener = CreateFrame('Frame', nil, UIParent, 'GcPrecall')
            listener:RegisterEvent('CURSOR_CHANGED')
            listener:SetScript('OnEvent', function(_, event)
                assert(event == 'CURSOR_CHANGED')
                runs = runs + 1
            end)
            armed = true
            C_SpellBook.PickupSpellBookItem(1)
            return runs .. ' ' .. tostring(armed)
            "#,
        )
        .unwrap();
    assert_eq!(result, "1 false");
}

/// The first callback removes the second one, whose entry then has no other reference.
/// Non-native names, visible on Wrath only through the hand-written filter.
#[cfg(feature = "client-wrath")]
#[test]
fn later_callbacks_survive_a_collection_in_the_first_callback() {
    for (event, action) in [
        (
            "GcProbe.Changed",
            "registry:TriggerEvent('GcProbe.Changed')",
        ),
        ("UNIT_HEALTH", "A_Admin.SetPlayerHealth(40, 100)"),
    ] {
        let env = collecting_env();
        let runs: i32 = env
            .eval(&format!(
                r#"
                runs = 0
                local registry, owner = CreateFrame('Frame'), {{}}
                if '{event}' == 'UNIT_HEALTH' then registry:RegisterEvent('{event}') end
                registry:RegisterCallback('{event}', function()
                    registry:UnregisterCallback('{event}', owner)
                    CollectAndReuse()
                end, {{}})
                registry:RegisterCallback('{event}', function() runs = runs + 1 end, owner)
                {action}
                return runs
                "#
            ))
            .unwrap();
        assert_eq!(runs, 1, "{event}");
    }
}

/// The text has two parts: the full text as a constant would itself stay alive.
/// Non-native names, visible on Wrath only through the hand-written filter.
#[cfg(feature = "client-wrath")]
#[test]
fn default_selection_text_survives_a_collection_in_the_selection_function() {
    let env = collecting_env();
    env.exec(
        r#"
        local menu = CreateFrame('Frame')
        local function reset()
            menu:SetDefaultText('gc default ' .. 987654)
            menu:SetSelectionText(function()
                menu.defaultText = nil
                CollectAndReuse()
            end)
        end
        local function check(text)
            assert(text:sub(1, 11) == 'gc default ' and tonumber(text:sub(12)) == 987654)
        end
        reset()
        check(menu:GetSelectionText())
        reset()
        local shown = 0
        function menu:SetText(text)
            check(text)
            shown = shown + 1
        end
        menu:UpdateToMenuSelections(nil, {})
        assert(shown == 1)
        "#,
    )
    .unwrap();
}

/// Non-native names, visible on Wrath only through the hand-written filter.
#[cfg(feature = "client-wrath")]
#[test]
fn later_timers_survive_a_collection_in_the_first_timer() {
    let env = collecting_env();
    let runs: i32 = env
        .eval(
            r#"
            runs = 0
            local container = CreateFrame('Frame')
            local function update()
                runs = runs + 1
                container.activeTimers = {}
                CollectAndReuse()
            end
            container.activeTimers = {
                one = { OnUpdate = update },
                two = { OnUpdate = update },
                three = { OnUpdate = update },
            }
            container:ForceUpdateTimers()
            return runs
            "#,
        )
        .unwrap();
    assert_eq!(runs, 3);
}

/// Non-native names, visible on Wrath only through the hand-written filter.
#[cfg(feature = "client-wrath")]
#[test]
fn later_display_callbacks_survive_a_collection_in_the_first_callback() {
    let env = collecting_env();
    let runs: i32 = env
        .eval(
            r#"
            runs = 0
            local messages = CreateFrame('ScrollingMessageFrame', nil, UIParent)
            messages:AddOnDisplayRefreshedCallback(function(self)
                self.onDisplayRefreshedCallbacks = nil
                CollectAndReuse()
            end)
            messages:AddOnDisplayRefreshedCallback(function() runs = runs + 1 end)
            messages:MarkDisplayDirty()
            return runs
            "#,
        )
        .unwrap();
    assert_eq!(runs, 1);
}

/// Without the shared UI files, `tFilter` is the function of the simulator.
#[test]
fn filtered_values_survive_a_collection_in_the_predicate() {
    let env = collecting_env();
    let kept: String = env
        .eval(
            r#"
            local values = { { id = 1 }, { id = 2 }, { id = 3 } }
            tFilter(values, function(value)
                local keep = value.id ~= 2
                if value.id == 1 then
                    value = nil
                    for i = 1, 3 do values[i] = nil end
                    CollectAndReuse()
                end
                return keep
            end, true)
            return #values .. ' ' .. tostring(values[1].id) .. ' ' .. tostring(values[2].id)
            "#,
        )
        .unwrap();
    assert_eq!(kept, "2 1 3");
}

#[test]
fn found_aura_survives_a_collection_in_the_predicate() {
    let env = collecting_env();
    env.exec(
        r#"
        A_Admin.AddBuff(19750, 'Audit Aura', 136243, 60, 1)
        local found = AuraUtil.FindAura(function(aura)
            local match = aura.spellId == 19750
            aura = nil
            CollectAndReuse()
            return match
        end, 'player', 'HELPFUL')
        assert(type(found) == 'table' and found.spellId == 19750, tostring(found))
        assert(found.name == 'Audit Aura', tostring(found.name))
        "#,
    )
    .unwrap();
}

/// `MarkDirty` of the inner layout frame replaces the script of its parent, as the stock
/// function does when it goes up the parents. The bridge puts the script back.
#[test]
fn replaced_on_update_script_survives_a_collection_in_mark_dirty() {
    let env = collecting_env();
    let runs: i32 = env
        .eval(
            r#"
            runs = 0
            local outer = CreateFrame('Frame', nil, UIParent)
            local layout = CreateFrame('Frame', nil, outer)
            local content = CreateFrame('Frame', nil, layout)
            outer:SetScript('OnUpdate', function() runs = runs + 1 end)
            local marked = 0
            function layout:IsLayoutFrame() return true end
            function layout:MarkDirty()
                marked = marked + 1
                outer:SetScript('OnUpdate', function() end)
                CollectAndReuse()
            end
            content:SetWidth(10)
            assert(marked > 0, 'the size change marks the layout frame')
            outer:GetScript('OnUpdate')()
            return runs
            "#,
        )
        .unwrap();
    assert_eq!(runs, 1);
}

/// `lua_string_static` is for a button name that one click gives to more than one script.
#[test]
fn static_host_string_survives_a_collection() {
    let env = collecting_env();
    let name = env.lua_string_static("gc-static-button");
    env.exec("CollectAndReuse()").unwrap();
    assert_eq!(name, env.lua_string("gc-static-button"));
    env.exec(
        r#"
        seen = {}
        probe = CreateFrame('Button', 'GcClickProbe', UIParent)
        for _, script in ipairs({ 'OnMouseDown', 'OnClick', 'OnMouseUp' }) do
            probe:SetScript(script, function(_, button)
                seen[#seen + 1] = script .. ':' .. button:sub(1, 4) .. '|' .. button:sub(5)
                button = nil
                CollectAndReuse()
            end)
        end
        "#,
    )
    .unwrap();
    let id = env.state().borrow().widgets.get_id_by_name("GcClickProbe");
    env.send_click(id.unwrap()).unwrap();
    let seen: String = env.eval("return table.concat(seen, ' ')").unwrap();
    assert_eq!(
        seen,
        "OnMouseDown:Left|Button OnClick:Left|Button OnMouseUp:Left|Button"
    );
}
