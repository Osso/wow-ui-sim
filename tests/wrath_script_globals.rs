//! Wrath: a running script reads its frame, event and values in the globals `this`,
//! `event`, `arg1`, `arg2`, ... (docs/specs/wrath-script-globals.md).
#![cfg(feature = "client-wrath")]

use rilua::Val;
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with_reader() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Wrath environment");
    env.exec(
        r#"
        function read(self) return {self = this == self, event = event, arg1, arg2, arg13} end
        function check(got, self, name, first, second, last)
            assert(got, "the script did not run")
            assert(got.self == self and got.event == name, tostring(got.event))
            assert(got[1] == first and got[2] == second and got[3] == last,
                ("%s,%s,%s"):format(tostring(got[1]), tostring(got[2]), tostring(got[3])))
        end
        "#,
    )
    .unwrap();
    env
}

/// `Inner` gets a Battle.net whisper event while `Outer` runs its own event.
const NESTED_EVENTS: &str = r#"
    Inner = CreateFrame("Frame")
    Inner:RegisterEvent("CHAT_MSG_BN_WHISPER_INFORM")
    Inner:SetScript("OnEvent", function(self)
        inner = read(self)
        collectgarbage("collect")
        if fails then error("inner failure") end
    end)
    Outer = CreateFrame("Frame")
    Outer:RegisterEvent("OUTER_TEST")
    Outer:SetScript("OnEvent", function(self)
        before = read(self)
        BNSendWhisper(100001, "hello")
        after = read(self)
    end)
"#;

#[test]
fn a_nested_event_gives_the_outer_values_back() {
    for fails in [false, true] {
        let env = env_with_reader();
        env.exec(NESTED_EVENTS).unwrap();
        env.exec(&format!(
            r#"
            fails = {fails}
            errors = 0
            seterrorhandler(function() errors = errors + 1 end)
            -- Only the globals hold these two values.
            this, arg1 = {{"kept"}}, ("earlier"):rep(3)
            "#
        ))
        .unwrap();
        env.fire_event_with_args("OUTER_TEST", &[Val::Num(7.0), Val::Num(8.0)])
            .unwrap();
        env.exec(
            r#"
            check(before, true, "OUTER_TEST", 7, 8, nil)
            check(inner, true, "CHAT_MSG_BN_WHISPER_INFORM", "hello", "Uther", 100001)
            check(after, true, "OUTER_TEST", 7, 8, nil)
            assert(errors == (fails and 1 or 0), errors)
            assert(this[1] == "kept" and arg1 == "earlierearlierearlier")
            assert(event == nil and arg2 == nil and arg13 == nil)
            "#,
        )
        .unwrap();
    }
}

#[test]
fn other_scripts_have_their_values_and_no_event() {
    let env = env_with_reader();
    env.exec(
        r#"
        local button = CreateFrame("Button", nil, UIParent)
        button:SetScript("OnClick", function(self) click = read(self) end)
        button:SetScript("OnUpdate", function(self) update = read(self) end)
        button:Click("RightButton")
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        assert(click.self and click.event == nil and click[1] == "RightButton")
        check(update, true, nil, 0.5, nil, nil)
        assert(this == nil and arg1 == nil)
        "#,
    )
    .unwrap();
}

#[test]
fn an_inline_xml_script_reads_this() {
    let env = env_with_reader();
    let directory = tempfile::tempdir().unwrap();
    let toc = directory.path().join("ThisReader.toc");
    std::fs::write(&toc, "## Title: ThisReader\nframes.xml\n").unwrap();
    std::fs::write(
        directory.path().join("frames.xml"),
        r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="ThisReaderFrame">
                <Scripts><OnLoad>loadedName = this:GetName()</OnLoad></Scripts>
            </Frame>
        </Ui>"#,
    )
    .unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    env.exec("assert(loadedName == 'ThisReaderFrame' and this == nil, tostring(loadedName))")
        .unwrap();
}

/// An addon global with one of the names must not taint a stock reader.
#[test]
fn a_stock_script_reads_the_values_without_the_taint_of_an_addon_global() {
    let env = env_with_reader();
    env.exec(
        r#"
        local function addon() arg1 = "addon value" end
        debug.setobjecttaint(addon, "TestAddon")
        addon()
        assert(select(2, issecurevariable("arg1")) == "TestAddon")
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("STOCK_TEST")
        frame:SetScript("OnEvent", function()
            value = arg1
            source = debug.getstacktaint() or "secure"
        end)
        "#,
    )
    .unwrap();
    env.fire_event_with_args("STOCK_TEST", &[Val::Num(7.0)])
        .unwrap();
    env.exec(
        r#"
        assert(value == 7 and source == "secure", source)
        assert(select(2, issecurevariable("arg1")) == "TestAddon")
        assert(arg1 == "addon value")
        "#,
    )
    .unwrap();
}
