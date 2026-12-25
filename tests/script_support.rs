//! Scripts that an object does not take. Contract: docs/specs/script-support.md.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const PROBE: &str = r#"
    Named = CreateFrame("Frame", "ScriptOwner")
    Plain = CreateFrame("Frame")
    function Failure(object, method, script)
        local ok, message = pcall(object[method], object, script, function() end)
        assert(not ok, method .. " accepted " .. script)
        return message
    end
    function ExpectFailure(object, method, script, text)
        local message = Failure(object, method, script)
        assert(message:find(text, 1, true), message)
    end
"#;

const TYPES: &str = r#"
    local button, check = CreateFrame("Button"), CreateFrame("CheckButton")
    for _, script in ipairs({ "OnClick", "PreClick", "PostClick", "OnDoubleClick" }) do
        assert(button:HasScript(script) and check:HasScript(script), script)
        assert(Plain:HasScript(script) == false, script)
    end
    local group = Plain:CreateAnimationGroup()
    local fade = group:CreateAnimation("Alpha")
    assert(group:HasScript("OnLoop") and not fade:HasScript("OnLoop"))
    assert(fade:HasScript("OnFinished") and not fade:HasScript("OnEvent"))
    assert(not Plain:HasScript("OnFinished"))
    assert(not Plain:HasScript("OnEnterPressed"))
    assert(CreateFrame("EditBox"):HasScript("OnEnterPressed"))
    assert(Plain:HasScript("OnNoSuchScript") == false)
"#;

const ANY_CASE: &str = r#"
    local function handler() end
    Plain:SetScript("ONSHOW", handler)
    assert(Plain:GetScript("OnShow") == handler and Plain:GetScript("onshow") == handler)
    Plain:SetScript("onshow", nil)
    assert(Plain:GetScript("OnShow") == nil)
"#;

const RETAIL_ERRORS: &str = r##"
    for _, method in ipairs({ "SetScript", "HookScript" }) do
        ExpectFailure(Named, method, "OnClick", "Frame:" .. method
            .. "(): Cannot assign script handler for 'onclick' (script type not supported by this object)")
    end
    assert(select("#", Plain:GetScript("OnClick")) == 0)
    assert(select("#", Plain:GetScript("OnShow")) == 1)
    ExpectFailure(Plain, "SetScript", "OnNoSuchScript",
        "Usage: self:SetScript(scriptTypeName [, script])")
    ExpectFailure(Plain, "HookScript", "OnNoSuchScript",
        "Usage: local success = self:HookScript(scriptTypeName, script [, bindingType])")
    ExpectFailure(Plain, "GetScript", "OnNoSuchScript",
        "Usage: local script = self:GetScript(scriptTypeName [, bindingType])")
"##;

const CLASSIC_ERRORS: &str = r#"
    for _, method in ipairs({ "SetScript", "HookScript", "GetScript" }) do
        for _, script in ipairs({ "OnClick", "OnNoSuchScript" }) do
            local text = "%s:" .. method .. "(): Doesn't have a \"" .. script .. "\" script"
            ExpectFailure(Named, method, script, text:format("ScriptOwner"))
            ExpectFailure(Plain, method, script, text:format("Frame"))
        end
    end
"#;

fn probe_env() -> Option<WowLuaEnv> {
    // Wrath has no native list.
    if ACTIVE == ClientProfile::Wrath {
        return None;
    }
    let env = WowLuaEnv::new().unwrap();
    env.exec(PROBE).unwrap();
    Some(env)
}

#[test]
fn has_script_follows_the_native_list_of_the_type() {
    if let Some(env) = probe_env() {
        env.exec(TYPES).unwrap();
    }
}

#[test]
fn script_names_ignore_case() {
    if let Some(env) = probe_env() {
        env.exec(ANY_CASE).unwrap();
    }
}

#[test]
fn an_unsupported_script_raises_the_error_of_the_client() {
    let Some(env) = probe_env() else { return };
    let errors = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => RETAIL_ERRORS,
        _ => CLASSIC_ERRORS,
    };
    env.exec(errors).unwrap();
}
