//! Templates that inherit themselves, and `CreateFrame` with a template that is being applied.
//! See `docs/specs/recursive-template.md`.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const FIXTURE: &str = r#"<Ui>
    <Frame name="LoopDirect" virtual="true" inherits="loopdirect">
        <Scripts><OnLoad inherit="append">LoopLoaded("direct")</OnLoad></Scripts>
    </Frame>
    <Frame name="LoopFirst" virtual="true" inherits="LoopSecond">
        <Frames><Frame parentKey="First"/></Frames>
        <Scripts><OnLoad inherit="append">LoopLoaded("first")</OnLoad></Scripts>
    </Frame>
    <Frame name="LoopSecond" virtual="true" inherits="LoopFirst">
        <Frames><Frame parentKey="Second"/></Frames>
        <Scripts><OnLoad inherit="append">LoopLoaded("second")</OnLoad></Scripts>
    </Frame>
    <Frame name="ChildSelf" virtual="true">
        <KeyValues><KeyValue key="selfMark" value="true" type="boolean"/></KeyValues>
        <Frames>
            <Frame parentKey="Child" inherits="childself">
                <KeyValues><KeyValue key="ownMark" value="true" type="boolean"/></KeyValues>
            </Frame>
        </Frames>
        <Scripts><OnLoad>LoopLoaded("self")</OnLoad></Scripts>
    </Frame>
    <Frame name="ChildFar" virtual="true">
        <KeyValues><KeyValue key="farMark" value="true" type="boolean"/></KeyValues>
        <Frames><Frame parentKey="Near" inherits="ChildNear"/></Frames>
        <Scripts><OnLoad>LoopLoaded("far")</OnLoad></Scripts>
    </Frame>
    <Frame name="ChildNear" virtual="true">
        <KeyValues><KeyValue key="nearMark" value="true" type="boolean"/></KeyValues>
        <Frames><Frame parentKey="Far" inherits="ChildFar"/></Frames>
        <Scripts><OnLoad>LoopLoaded("near")</OnLoad></Scripts>
    </Frame>
    <Frame name="ChildBase" virtual="true">
        <KeyValues><KeyValue key="baseMark" value="true" type="boolean"/></KeyValues>
        <Frames><Frame parentKey="Child" inherits="ChildDerived"/></Frames>
    </Frame>
    <Frame name="ChildDerived" virtual="true" inherits="ChildBase">
        <KeyValues><KeyValue key="derivedMark" value="true" type="boolean"/></KeyValues>
    </Frame>
    <Frame name="NestOther" virtual="true" inherits="NestBase">
        <KeyValues><KeyValue key="other" value="true" type="boolean"/></KeyValues>
    </Frame>
    <Frame name="NestPlain" virtual="true">
        <KeyValues><KeyValue key="plain" value="true" type="boolean"/></KeyValues>
    </Frame>
    <Frame name="NestBase" virtual="true">
        <Frames>
            <Frame parentKey="BaseChild"><Scripts><OnLoad>NestRun("base")</OnLoad></Scripts></Frame>
        </Frames>
    </Frame>
    <Frame name="NestDerived" virtual="true" inherits="NestBase">
        <Frames>
            <Frame parentKey="DerivedChild"><Scripts><OnLoad>NestRun("derived")</OnLoad></Scripts></Frame>
        </Frames>
    </Frame>
    <ScopedModifier forbidden="true">
        <Frame name="NestMarked" virtual="true">
            <Frames>
                <Frame parentKey="MarkedChild"><Scripts><OnLoad>NestRun("marked")</OnLoad></Scripts></Frame>
            </Frames>
        </Frame>
    </ScopedModifier>
    <Frame name="NestPlainOwner" virtual="true" inherits="NestPlain">
        <Frames><Frame parentKey="Child" inherits="NestPlain"/></Frames>
    </Frame>
    <Frame name="NestOwn" virtual="true">
        <Scripts><OnLoad>NestRun("own")</OnLoad></Scripts>
    </Frame>
</Ui>"#;

/// `NestRun` runs the action of a child once, so that a creation from it does not repeat it.
const HELPERS: &str = r#"
    LoopLoads, NestActions = {}, {}
    function LoopLoaded(name) table.insert(LoopLoads, name) end
    function NestRun(where)
        local action = NestActions[where]
        NestActions[where] = nil
        if action then action() end
    end
    function NestCreate(inherits, name)
        local frame = CreateFrame("Frame", name, nil, inherits)
        return frame
    end
    function AssertRecursive(ok, message, name)
        assert(not ok and message:find("CreateFrame(): Recursively inherited node", 1, true),
            tostring(message))
        assert(message:find(name, 1, true), message)
    end
"#;

fn recursive_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HELPERS).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let toc = directory.path().join("RecursiveFixture.toc");
    std::fs::write(
        &toc,
        "## Title: RecursiveFixture\n## AllowLoad: Both\nfixture.xml\n",
    )
    .unwrap();
    std::fs::write(directory.path().join("fixture.xml"), FIXTURE).unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    env
}

#[test]
fn a_template_loop_applies_every_template_once() {
    recursive_env()
        .exec(
            r#"
        assert(CreateFrame("Frame", nil, nil, "LoopDirect"):IsObjectType("Frame"))
        assert(table.concat(LoopLoads, ",") == "direct", table.concat(LoopLoads, ","))

        wipe(LoopLoads)
        local frame = CreateFrame("Frame", nil, nil, "LoopFirst")
        assert(frame.First and frame.Second and #{frame:GetChildren()} == 2)
        table.sort(LoopLoads)
        assert(table.concat(LoopLoads, ",") == "first,second", table.concat(LoopLoads, ","))
        "#,
        )
        .unwrap();
}

/// VERIFIED (request 439) on Retail and Mists; an assumption for the other clients.
#[test]
fn a_child_that_inherits_its_own_template_is_made_without_it() {
    recursive_env()
        .exec(
            r#"
        for _ = 1, 2 do
            wipe(LoopLoads)
            local frame = CreateFrame("Frame", nil, nil, "ChildSelf")
            assert(frame.selfMark and #{frame:GetChildren()} == 1)
            assert(frame.Child:GetParent() == frame)
            assert(frame.Child.ownMark and not frame.Child.selfMark and frame.Child:GetNumChildren() == 0)
            assert(table.concat(LoopLoads, ",") == "self", table.concat(LoopLoads, ","))
        end
        "#,
        )
        .unwrap();
}

/// The rule is VERIFIED (request 439) on Retail and Mists; these forms are INFERRED.
#[test]
fn a_child_that_reaches_its_template_through_another_one_is_made_without_it() {
    recursive_env()
        .exec(
            r#"
        local far = CreateFrame("Frame", nil, nil, "ChildFar")
        assert(far.farMark and far:GetNumChildren() == 1)
        assert(far.Near.nearMark and far.Near:GetNumChildren() == 1)
        assert(not far.Near.Far.farMark and far.Near.Far:GetNumChildren() == 0)
        assert(table.concat(LoopLoads, ",") == "near,far", table.concat(LoopLoads, ","))

        local base = CreateFrame("Frame", nil, nil, "ChildBase")
        assert(base.baseMark and base:GetNumChildren() == 1)
        assert(base.Child.derivedMark, "the template that is not in use is applied")
        assert(not base.Child.baseMark and base.Child:GetNumChildren() == 0)

        local other
        NestActions.base = function() other = CreateFrame("Frame", nil, nil, "NestOther") end
        assert(CreateFrame("Frame", nil, nil, "NestBase").BaseChild)
        assert(other.other and not other.BaseChild, "the call names only NestOther")
        "#,
        )
        .unwrap();
}

#[test]
fn a_call_that_names_a_template_in_use_is_refused() {
    recursive_env()
        .exec(
            r#"
        local results = {}
        local function try(name)
            results[name] = {pcall(NestCreate, name, "NestRefused")}
        end
        NestActions.base = function()
            try("NestBase"); try("nestderived"); try("NestPlain, NestBase"); try("NestPlain NestBase")
        end
        local outer = CreateFrame("Frame", nil, nil, "NestDerived")
        assert(outer.BaseChild and outer.DerivedChild)
        assert(NestRefused == nil, "the refused call makes no frame")
        AssertRecursive(results.NestBase[1], results.NestBase[2], "NestBase")
        AssertRecursive(results.nestderived[1], results.nestderived[2], "nestderived")
        for _, list in ipairs({"NestPlain, NestBase", "NestPlain NestBase"}) do
            AssertRecursive(results[list][1], results[list][2], "NestBase")
        end
        "#,
        )
        .unwrap();
}

/// VERIFIED (request 436) on Retail, PTR, Forever and Mists.
#[test]
fn the_first_name_that_fails_gives_the_error() {
    let env = recursive_env();
    for (outer, action, inherits, expected) in [
        (
            "NestBase",
            "base",
            "NestMarked, NestBase",
            "Cannot create a forbidden frame",
        ),
        (
            "NestBase",
            "base",
            "NestBase, NestMarked",
            "Recursively inherited node",
        ),
        (
            "NestMarked",
            "marked",
            "NestMarked",
            "Recursively inherited node",
        ),
    ] {
        env.exec(&format!(
            r#"
        debug.setobjecttaint(NestCreate, "NestAddon")
        local ok, message
        NestActions.{action} = function() ok, message = pcall(NestCreate, "{inherits}") end
        CreateFrame("Frame", nil, nil, "{outer}")
        assert(ok == false and message:find("{expected}", 1, true), tostring(message))
        "#
        ))
        .unwrap();
    }
}

#[test]
fn a_template_that_is_not_in_use_works_from_a_child_script() {
    recursive_env()
        .exec(
            r#"
        local plain, base
        NestActions.derived = function()
            plain = CreateFrame("Frame", nil, nil, "NestPlain")
            base = CreateFrame("Frame", nil, nil, "NestBase")
        end
        CreateFrame("Frame", nil, nil, "NestDerived")
        assert(plain.plain and base.BaseChild, "NestBase was finished before the content of NestDerived")

        local owner = CreateFrame("Frame", nil, nil, "NestPlainOwner")
        assert(owner.plain and owner.Child.plain, "NestPlain was finished before the child")

        local own
        NestActions.own = function() own = CreateFrame("Frame", nil, nil, "NestOwn") end
        CreateFrame("Frame", nil, nil, "NestOwn")
        assert(own, "the OnLoad of the frame itself runs after its templates")
        "#,
        )
        .unwrap();
}

#[test]
fn a_script_error_goes_to_the_handler_and_ends_the_use_of_every_template() {
    recursive_env()
        .exec(
            r#"
        for _, where in ipairs({"base", "derived"}) do
            for i, action in ipairs({
                function() error("script error") end,
                function() CreateFrame("Frame", nil, nil, "NestDerived") end,
            }) do
                local messages = {}
                seterrorhandler(function(message) table.insert(messages, message) end)
                NestActions[where] = action
                local outer = CreateFrame("Frame", nil, nil, "NestDerived")
                assert(outer.BaseChild and outer.DerivedChild, where)
                assert(#messages == 1, #messages)
                local expected = i == 1 and "script error" or "Recursively inherited node"
                assert(messages[1]:find(expected, 1, true), messages[1])
                local frame = CreateFrame("Frame", nil, nil, "NestDerived")
                assert(frame.BaseChild and frame.DerivedChild, where)
                assert(CreateFrame("Frame", nil, nil, "NestBase").BaseChild, where)
            end
        end
        "#,
        )
        .unwrap();
}

/// VERIFIED (request 438) on Retail; PTR and Forever have this form by assumption.
const TEXT_WITH_TAINT_LINE: &str = r#"
    local function nested()
        local message
        NestActions.base = function() message = select(2, pcall(NestCreate, "NestBase")) end
        CreateFrame("Frame", nil, nil, "NestBase")
        return message
    end
    local expected = "CreateFrame(): Recursively inherited node 'NestBase'\n"
    local message = nested()
    assert(message == expected .. "No Lua Taint", message)
    debug.setobjecttaint(NestCreate, "NestAddon")
    message = nested()
    assert(message == expected .. "Lua Taint: NestAddon", message)
"#;

/// VERIFIED (request 438) on Mists; Wrath, Era and Anniversary have this form by assumption.
const TEXT_WITH_POSITION: &str = r#"
    local function fail() error("control") end
    local function create() local frame = CreateFrame("Frame", nil, nil, "NestBase") end
    local _, control = pcall(fail)
    local source, line = control:match("^(.*):(%d+): control$")
    local message
    NestActions.base = function() message = select(2, pcall(create)) end
    CreateFrame("Frame", nil, nil, "NestBase")
    assert(message == source .. ":" .. (line + 1) ..
        ": CreateFrame(): Recursively inherited node \"NestBase\"", message)
"#;

#[test]
fn the_refusal_has_the_text_of_the_client() {
    let assertions = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => {
            TEXT_WITH_TAINT_LINE
        }
        _ => TEXT_WITH_POSITION,
    };
    recursive_env().exec(assertions).unwrap();
}
