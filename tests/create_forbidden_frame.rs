//! `CreateForbiddenFrame`: clean-room answer 435.
//! See `docs/specs/set-forbidden-restriction.md`.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const FIXTURE: &str = r#"<Ui>
    <Frame name="BuildTemplate" virtual="true">
        <Layers><Layer><Texture parentKey="Art"/><FontString parentKey="Label"/></Layer></Layers>
        <Frames><Frame parentKey="Child"/></Frames>
        <Scripts><OnLoad function="BuildLoaded"/></Scripts>
    </Frame>
    <Frame name="BuildFailing" virtual="true">
        <Scripts><OnLoad>error("BuildFailing")</OnLoad></Scripts>
    </Frame>
</Ui>"#;

/// The OnLoad of the template creates a frame and a texture below UIParent.
const HELPERS: &str = r#"
    BuildLoads = {}
    function BuildLoaded(self)
        table.insert(BuildLoads, {
            forbidden = self:IsForbidden(),
            frame = CreateFrame("Frame", nil, UIParent),
            texture = UIParent:CreateTexture(),
        })
    end
"#;

fn fixture_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HELPERS).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let toc = directory.path().join("BuildFixture.toc");
    std::fs::write(&toc, "## Title: BuildFixture\nfixture.xml\n").unwrap();
    std::fs::write(directory.path().join("fixture.xml"), FIXTURE).unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    env
}

fn error_has_taint_line() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

#[test]
fn a_tainted_caller_is_refused_and_no_frame_is_made() {
    let env = fixture_env();
    env.exec(
        r#"
        ForbiddenReports = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("ADDON_ACTION_FORBIDDEN")
        listener:RegisterEvent("ADDON_ACTION_BLOCKED")
        listener:SetScript("OnEvent", function(_, event) table.insert(ForbiddenReports, event) end)

        local children = UIParent:GetNumChildren()
        local function create()
            local frame = CreateForbiddenFrame("Frame", "TaintedForbiddenProbe", UIParent, "BuildTemplate")
        end
        debug.setobjecttaint(create, "ForbiddenFixture")
        local ok, message = pcall(create)
        assert(not ok)
        ForbiddenMessage = message
        assert(TaintedForbiddenProbe == nil and UIParent:GetNumChildren() == children)
        assert(#BuildLoads == 0 and #ForbiddenReports == 0)
        "#,
    )
    .unwrap();
    let message: String = env.eval("return ForbiddenMessage").unwrap();
    let text = "CreateFrame(): Cannot create a forbidden frame from a tainted context.";
    if error_has_taint_line() {
        assert_eq!(message, format!("{text}\nLua Taint: ForbiddenFixture"));
    } else {
        let (position, rest) = message.split_at(message.len() - text.len());
        assert_eq!(rest, text);
        assert!(position.ends_with(": "), "{message}");
    }
}

/// VERIFIED: the tests of the arguments and of the parent come before the one of the caller, and
/// the frame type after it.
#[test]
fn the_tests_have_the_order_of_the_client() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r##"
        local usage = 'Usage: CreateFrame("frameType" [, "name"] [, parent] [, "template"] [, id])'
        local wrong = "Wrong object type for function"
        local forbidden = CreateForbiddenFrame("Frame")
        local region = UIParent:CreateTexture()
        local function check(create, taint)
            local function fails(text, ...)
                local arguments, count = {...}, select("#", ...)
                local function call() local frame = create(unpack(arguments, 1, count)) end
                if taint then debug.setobjecttaint(call, taint) end
                local ok, message = pcall(call)
                assert(not ok and message:find(text, 1, true), tostring(message))
                return message
            end
            assert(fails(usage):match("^.+:%d+: Usage"), "the text has the position of the caller")
            fails(usage, {})
            fails(usage, true)
            fails(usage, "Frame", nil, "UIParent")
            fails(usage, "Frame", nil, 5)
            assert(fails(wrong, "Frame", nil, {}):match("^.+:%d+: Wrong"))
            fails(wrong, "Frame", nil, region)
            return fails
        end

        check(CreateFrame)
        check(CreateForbiddenFrame)("Unknown frame type 'NoSuchType'", "NoSuchType")
        local parent = "Attempt to access forbidden object from code tainted by an AddOn"
        local plain = check(CreateFrame, "ForbiddenFixture")
        plain(parent, "Frame", nil, forbidden)
        plain("Unknown frame type 'NoSuchType'", "NoSuchType")
        plain("Unknown frame type '5'", 5)
        local tainted = check(CreateForbiddenFrame, "ForbiddenFixture")
        tainted(parent, "Frame", nil, forbidden)
        tainted("Cannot create a forbidden frame", "NoSuchType")
        "##,
        )
        .unwrap();
}

#[test]
fn a_secure_caller_gets_a_frame_that_is_forbidden_before_its_templates_run() {
    fixture_env()
        .exec(
            r#"
        local parent = CreateFrame("Frame", "ForbiddenParentProbe", UIParent)
        local frame = CreateForbiddenFrame("Button", "$parentButton", parent, "BuildTemplate", 7)
        assert(frame:GetObjectType() == "Button" and frame:GetID() == 7)
        assert(frame:GetName() == "ForbiddenParentProbeButton" and frame:GetParent() == parent)
        assert(ForbiddenParentProbeButton == frame, "the name holds the frame that the call returns")
        assert(frame:IsShown() and frame:IsForbidden() and not parent:IsForbidden())
        assert(#BuildLoads == 1 and BuildLoads[1].forbidden)
        for _, key in ipairs({"Child", "Art", "Label"}) do
            assert(frame[key]:IsForbidden(), key)
        end
        assert(BuildLoads[1].frame:IsForbidden(), "a frame that OnLoad creates")
        assert(BuildLoads[1].texture:IsForbidden(), "a region that OnLoad creates")
        "#,
        )
        .unwrap();
}

#[test]
fn the_creation_state_ends_with_the_call() {
    fixture_env()
        .exec(
            r#"
        CreateForbiddenFrame("Frame", nil, nil, "BuildTemplate")
        assert(not CreateFrame("Frame"):IsForbidden())
        pcall(CreateForbiddenFrame, "Frame", nil, nil, "BuildFailing")
        pcall(CreateForbiddenFrame, "NoSuchType")
        local normal = CreateFrame("Frame", nil, UIParent, "BuildTemplate")
        assert(not normal:IsForbidden() and not normal.Child:IsForbidden())
        assert(not normal.Art:IsForbidden() and not BuildLoads[2].frame:IsForbidden())
        "#,
        )
        .unwrap();
}

/// The creator sets one bit and `SetForbidden` another: only the second one passes on to frames.
#[test]
fn only_set_forbidden_passes_the_state_on_to_later_frames() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local created = CreateForbiddenFrame("Frame")
        assert(created:CreateTexture():IsForbidden() and created:CreateFontString():IsForbidden())
        assert(not CreateFrame("Frame", nil, created):IsForbidden())
        local moved = CreateFrame("Frame")
        moved:SetParent(created)
        assert(not moved:IsForbidden())

        local set = CreateFrame("Frame")
        set:SetForbidden()
        assert(set:CreateTexture():IsForbidden())
        local child = CreateFrame("Frame", nil, set)
        assert(child:IsForbidden() and CreateFrame("Frame", nil, child):IsForbidden())
        moved:SetParent(set)
        assert(moved:IsForbidden())
        "#,
        )
        .unwrap();
}

#[test]
fn both_environments_have_the_function() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        assert(type(CreateForbiddenFrame) == "function")
        assert(type(rawget(__secureenv, "CreateForbiddenFrame")) == "function")
        CreateForbiddenFrame = nil
        assert(__secureenv.CreateForbiddenFrame("Frame"):IsForbidden())
        "#,
        )
        .unwrap();
}
