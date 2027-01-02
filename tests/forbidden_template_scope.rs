//! `CreateFrame` with templates of a `ScopedModifier`.
//! See `docs/specs/forbidden-template-scope.md`.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const FIXTURE: &str = r#"<Ui>
    <ScopedModifier forbidden="true">
        <Frame name="ScopeForbidden" virtual="true">
            <Frames><Frame parentKey="Child"/></Frames>
            <Scripts><OnLoad function="ScopeLoaded"/></Scripts>
        </Frame>
        <Frame name="ScopeXmlInside" inherits="ScopeForbidden"/>
    </ScopedModifier>
    <ScopedModifier fullLockdown="true">
        <Frame name="ScopeLocked" virtual="true">
            <Frames><Frame parentKey="Child"/></Frames>
            <Scripts><OnLoad function="ScopeLoaded"/></Scripts>
        </Frame>
        <EditBox name="ScopeLockedEditBox" virtual="true"/>
    </ScopedModifier>
    <ScopedModifier addToSecureEnv="true">
        <Frame name="ScopeSecureName" virtual="true">
            <Frames><Frame name="$parentChild"/></Frames>
        </Frame>
    </ScopedModifier>
    <ScopedModifier hideFromGlobalEnv="true">
        <Frame name="ScopeHiddenName" virtual="true">
            <Frames><Frame name="$parentChild"/></Frames>
        </Frame>
    </ScopedModifier>
    <Frame name="ScopeControl" virtual="true">
        <KeyValues><KeyValue key="control" value="true" type="boolean"/></KeyValues>
        <Scripts><OnLoad function="ScopeLoaded"/></Scripts>
    </Frame>
    <Frame name="ScopeIndirect" virtual="true" inherits="ScopeForbidden"/>
    <Frame name="ScopeXmlOutside" inherits="ScopeForbidden"/>
    <Frame name="ScopeXmlOutsideParented" parent="UIParent" inherits="ScopeForbidden"/>
</Ui>"#;

/// `ScopeLoads` records what each OnLoad reads. `ScopeCreate` runs as the addon `ScopeAddon`.
const HELPERS: &str = r#"
    ScopeLoads, ScopeReports = {}, {}
    function ScopeLoaded(self) table.insert(ScopeLoads, tostring(self:IsForbidden())) end
    local listener = CreateFrame("Frame")
    listener:RegisterEvent("ADDON_ACTION_FORBIDDEN")
    listener:RegisterEvent("ADDON_ACTION_BLOCKED")
    listener:SetScript("OnEvent", function(_, event) table.insert(ScopeReports, event) end)
    function ScopeCreate(inherits, name)
        local frame = CreateFrame("Frame", name, nil, inherits)
        return frame
    end
    debug.setobjecttaint(ScopeCreate, "ScopeAddon")
"#;

fn load_fixture(env: &WowLuaEnv) {
    env.exec(HELPERS).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let toc = directory.path().join("ScopeFixture.toc");
    std::fs::write(
        &toc,
        "## Title: ScopeFixture\n## AllowLoad: Both\nfixture.xml\n",
    )
    .unwrap();
    std::fs::write(directory.path().join("fixture.xml"), FIXTURE).unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    env.exec("wipe(ScopeLoads)").unwrap();
}

fn scope_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    load_fixture(&env);
    env
}

fn error_has_taint_line() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

const SECURE_FRAME_IS_FORBIDDEN: &str = r#"
    local frame = CreateFrame("Frame", nil, nil, "ScopeForbidden")
    assert(frame:IsForbidden() and frame.Child:IsForbidden())
    assert(frame:CreateFontString(), "forbidden is not full lockdown")
    local control = CreateFrame("Frame", nil, nil, "ScopeControl")
    assert(control.control and not control:IsForbidden())
    assert(table.concat(ScopeLoads, ",") == "true,false", table.concat(ScopeLoads, ","))
"#;

#[test]
fn a_secure_caller_gets_a_forbidden_frame_before_on_load() {
    scope_env().exec(SECURE_FRAME_IS_FORBIDDEN).unwrap();
}

#[test]
fn a_secure_caller_gets_a_fully_locked_down_frame() {
    scope_env()
        .exec(
            r#"
        local function assertLocked(frame)
            local ok, message = pcall(frame.CreateFontString, frame)
            assert(not ok and message:find("fully locked-down object", 1, true), tostring(message))
        end
        local frame = CreateFrame("Frame", nil, nil, "ScopeLocked")
        assertLocked(frame)
        assertLocked(frame.Child)
        assert(table.concat(ScopeLoads, ",") == "true")
        local editBox = CreateFrame("EditBox", nil, nil, "ScopeLockedEditBox")
        assert(editBox:GetRegions():IsForbidden(), "a default child has the state of its parent")
        "#,
        )
        .unwrap();
}

#[test]
fn a_tainted_caller_is_refused_and_no_frame_is_made() {
    scope_env()
        .exec(
            r#"
        for _, inherits in ipairs({"ScopeForbidden", "scopeforbidden", "ScopeLocked",
            "ScopeControl, ScopeForbidden", "ScopeForbidden,ScopeControl",
            "ScopeControl ScopeLocked", "ScopeLocked ScopeControl"}) do
            local ok, message = pcall(ScopeCreate, inherits, "ScopeTainted")
            assert(not ok, inherits)
            assert(message:find("CreateFrame(): Cannot create a forbidden frame", 1, true), message)
            assert(ScopeTainted == nil, inherits)
        end
        assert(#ScopeLoads == 0 and #ScopeReports == 0)

        local control = ScopeCreate("ScopeControl", "ScopeTainted")
        assert(control == ScopeTainted and control.control and not control:IsForbidden())
        assert(table.concat(ScopeLoads, ",") == "false")
        "#,
        )
        .unwrap();
}

const TEXT_WITH_TAINT_LINE: &str = r#"
    local _, message = pcall(ScopeCreate, "ScopeForbidden")
    assert(message == "CreateFrame(): Cannot create a forbidden frame from a tainted context."
        .. "\nLua Taint: ScopeAddon", message)
"#;

/// `pcall` has no position, so a direct call from it adds none.
const TEXT_WITH_POSITION: &str = r#"
    local function fail() error("control") end
    local function create() local frame = CreateFrame("Frame", nil, nil, "ScopeForbidden") end
    debug.setobjecttaint(create, "ScopeAddon")
    local _, control = pcall(fail)
    local _, message = pcall(create)
    local source, line = control:match("^(.*):(%d+): control$")
    assert(message == source .. ":" .. (line + 1) ..
        ": CreateFrame(): Cannot create a forbidden frame from a tainted context.", message)

    local direct = function() return pcall(CreateFrame, "Frame", nil, nil, "ScopeForbidden") end
    debug.setobjecttaint(direct, "ScopeAddon")
    local _, unplaced = direct()
    assert(unplaced ==
        "CreateFrame(): Cannot create a forbidden frame from a tainted context.", unplaced)
"#;

/// VERIFIED (request 436) on Retail, PTR, Forever and Mists. The other clients use the Mists form
/// by assumption.
#[test]
fn the_refusal_has_the_text_of_the_client() {
    let assertions = if error_has_taint_line() {
        TEXT_WITH_TAINT_LINE
    } else {
        TEXT_WITH_POSITION
    };
    scope_env().exec(assertions).unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn create_frame_with_options_refuses_the_same_templates() {
    scope_env()
        .exec(
            r#"
        local function create(inherits)
            local frame = CreateFrameWithOptions({frameType="Frame", inherits=inherits})
            return frame
        end
        assert(create({"ScopeControl", "ScopeForbidden"}):IsForbidden())
        debug.setobjecttaint(create, "ScopeAddon")
        local ok, message = pcall(create, {"ScopeControl", "ScopeForbidden"})
        assert(not ok and message == "CreateFrameWithOptions(): Cannot create a forbidden frame "
            .. "from a tainted context.\nLua Taint: ScopeAddon", tostring(message))
        assert(not create({"ScopeControl"}):IsForbidden())
        "#,
        )
        .unwrap();
}

#[test]
fn a_secure_list_applies_every_template_and_combines_the_marks() {
    scope_env()
        .exec(
            r#"
        for _, inherits in ipairs({"ScopeControl ScopeForbidden", "ScopeForbidden , ScopeControl"}) do
            local frame = CreateFrame("Frame", nil, nil, inherits)
            assert(frame.control and frame.Child, inherits)
            assert(frame:IsForbidden() and frame.Child:IsForbidden(), inherits)
        end
        "#,
        )
        .unwrap();
}

/// INFERRED (request 436): only the templates that the call names count.
#[test]
fn a_template_that_inherits_a_scoped_one_is_normal() {
    scope_env()
        .exec(
            r#"
        for _, create in ipairs({ScopeCreate, function(inherits)
            return CreateFrame("Frame", nil, nil, inherits)
        end}) do
            local frame = create("ScopeIndirect")
            assert(frame.Child and not frame:IsForbidden() and not frame.Child:IsForbidden())
        end
        "#,
        )
        .unwrap();
}

#[test]
fn an_xml_frame_has_the_state_of_its_own_scope() {
    scope_env()
        .exec(
            r#"
        assert(ScopeXmlInside.Child and ScopeXmlInside:IsForbidden())
        assert(ScopeXmlOutside.Child and not ScopeXmlOutside:IsForbidden())
        assert(ScopeXmlOutsideParented.Child and not ScopeXmlOutsideParented:IsForbidden())
        "#,
        )
        .unwrap();
}

#[test]
fn a_ui_reload_reads_the_scopes_again() {
    let mut env = scope_env();
    env.exec("ReloadUI()").unwrap();
    assert!(env.service_reload(&mut None).unwrap());
    load_fixture(&env);
    env.exec(SECURE_FRAME_IS_FORBIDDEN).unwrap();
}

/// The name marks of a template say where the name of a frame that Lua creates goes.
#[test]
fn a_template_keeps_the_name_marks_of_its_scope() {
    let env = WowLuaEnv::new().unwrap();
    load_fixture(&env);
    env.exec(
        r#"
        local function places(name)
            return tostring(rawget(_G, name) ~= nil) .. " " .. tostring(rawget(__secureenv, name) ~= nil)
        end
        local function check(template, name, expected)
            local frame = CreateFrame("Frame", name, nil, template)
            assert(frame:GetName() == name)
            assert(places(name) == expected, name .. ": " .. places(name))
            local child = name .. "Child"
            if template ~= "ScopeControl" then
                assert(places(child) == expected, child .. ": " .. places(child))
            end
        end
        check("ScopeControl", "PlacedBefore", "true false")
        check("ScopeSecureName", "PlacedBoth", "true true")
        check("ScopeHiddenName", "PlacedNowhere", "false false")
        check("ScopeSecureName, ScopeHiddenName", "PlacedSecure", "false true")
        check("ScopeControl", "PlacedAfter", "true false")
        "#,
    )
    .unwrap();
}
