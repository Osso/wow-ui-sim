//! An error in a script of a template child does not stop `CreateFrame`.
//! See `docs/specs/xml-create-error-reporting.md`.

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

const SCRIPTS: &str = r#"
Ran = {}
local function ran(what) table.insert(Ran, what) end
FailingChildMixin = {}
function FailingChildMixin:OnLoad() ran("first load"); error("child failed") end
function FailingChildMixin:OnShow() ran("first show"); error("show failed") end
NextChildMixin = {}
function NextChildMixin:OnLoad() ran("next load") end
OuterMixin = {}
function OuterMixin:OnLoad()
    ran("outer load")
    self.sawChildren = self.First ~= nil and self.Next ~= nil
end
"#;

const FRAMES: &str = r#"<Ui>
    <Frame name="ErrorBase" virtual="true">
        <Frames>
            <Frame parentKey="First" mixin="FailingChildMixin">
                <Scripts><OnLoad method="OnLoad"/><OnShow method="OnShow"/></Scripts>
            </Frame>
            <Frame parentKey="Next" mixin="NextChildMixin">
                <Scripts><OnLoad method="OnLoad"/></Scripts>
            </Frame>
        </Frames>
    </Frame>
    <Frame name="ErrorOuter" virtual="true" inherits="ErrorBase" mixin="OuterMixin">
        <Frames><Frame parentKey="Later"/></Frames>
        <Scripts><OnLoad method="OnLoad"/></Scripts>
    </Frame>
</Ui>"#;

const EXPECTED_ORDER: &str = "first load,first show,next load,outer load";

fn env_with_templates() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let directory = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| std::fs::write(directory.path().join(name), text).unwrap();
    write("Errors.toc", "## Title: Errors\nscripts.lua\nframes.xml\n");
    write("scripts.lua", SCRIPTS);
    write("frames.xml", FRAMES);
    let toc = directory.path().join("Errors.toc");
    let loaded = load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    env
}

const CREATE: &str = r#"
    local frame = CreateFrame("Frame", "ErrorProbe", UIParent, "ErrorOuter")
    assert(frame == ErrorProbe and frame.sawChildren and frame.Later)
    assert(frame.First:GetParent() == frame and frame.Next:GetParent() == frame)
"#;

#[test]
fn an_error_of_a_child_goes_to_the_handler_and_the_creation_goes_on() {
    let env = env_with_templates();
    env.exec("Messages = {} seterrorhandler(function(m) table.insert(Messages, m) end)")
        .unwrap();
    env.exec(CREATE).unwrap();
    assert_eq!(
        env.eval::<String>("return table.concat(Ran, ',')").unwrap(),
        EXPECTED_ORDER
    );
    env.exec(
        r#"
        assert(#Messages == 2, #Messages)
        assert(Messages[1]:find("scripts.lua:5: child failed", 1, true), Messages[1])
        assert(Messages[2]:find("scripts.lua:6: show failed", 1, true), Messages[2])
        "#,
    )
    .unwrap();
}

#[test]
fn the_creation_goes_on_without_a_handler() {
    let env = env_with_templates();
    env.exec(CREATE).unwrap();
    assert_eq!(
        env.eval::<String>("return table.concat(Ran, ',')").unwrap(),
        EXPECTED_ORDER
    );
    let state = env.state().borrow();
    assert_eq!(state.lua_errors.len(), 2, "{:?}", state.lua_errors);
}
