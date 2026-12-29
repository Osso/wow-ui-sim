//! Options-constructor behavior; lifecycle/validation choices are simulator assumptions.
use crate::lua_api::WowLuaEnv;

const OPTIONS_TRACED_CONTENT: &str = r#"
            <Frames>
                <Frame><Scripts>
                    <OnLoad>table.insert(OptionsTrace, "child load")</OnLoad>
                    <OnShow>table.insert(OptionsTrace, "child show")</OnShow>
                    <OnHide>table.insert(OptionsTrace, "child hide")</OnHide>
                </Scripts></Frame>
            </Frames>
            <Scripts>
                <OnLoad>table.insert(OptionsTrace, "parent load")</OnLoad>
                <OnShow>table.insert(OptionsTrace, "parent show")</OnShow>
                <OnHide>table.insert(OptionsTrace, "parent hide")</OnHide>
            </Scripts>
"#;

fn options_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        OptionsTrace = {}
        OptionsFirst = { marker = "first" }
        OptionsSecond = { marker = "second" }
        function OptionsLoaded(self)
            table.insert(OptionsTrace, "load:" .. tostring(self:IsShown()) .. ":" .. tostring(self:IsForbidden()))
        end
        function OptionsShown(self)
            table.insert(OptionsTrace, "show:" .. self.marker)
        end
    "#).unwrap();
    let ui = crate::xml::parse_xml(&format!(
        r#"<Ui>
        <Frame name="OptionsFirstTemplate" virtual="true" mixin="OptionsFirst">
            <Scripts><OnLoad function="OptionsLoaded"/><OnShow function="OptionsShown"/></Scripts>
        </Frame>
        <Frame name="OptionsSecondTemplate" virtual="true" mixin="OptionsSecond"/>
        <Frame name="OptionsSetIDTemplate" virtual="true">
            <Scripts><OnLoad>OptionsLoadID = self:GetID(); self:SetID(5)</OnLoad></Scripts>
        </Frame>
        <Frame name="OptionsVisibleTemplate" virtual="true">
            {OPTIONS_TRACED_CONTENT}
        </Frame>
        <Frame name="OptionsHiddenTemplate" virtual="true" hidden="true">
            {OPTIONS_TRACED_CONTENT}
        </Frame>
    </Ui>"#
    ))
    .unwrap();
    for element in ui.elements {
        if let crate::xml::XmlElement::Frame(frame) = element {
            let name = frame.name.clone().unwrap();
            crate::xml::register_template(&name, "Frame", frame);
        }
    }
    env
}

#[test]
fn create_frame_options_identity_and_types() {
    let env = options_env();
    env.exec(r#"
        assert(type(CreateFrameWithOptions) == "function")
        assert(CreateFrameOptions == nil)
        for _, kind in ipairs({"Frame", "Button", "CheckButton", "EditBox", "Slider", "Cooldown"}) do
            local f = CreateFrameWithOptions({frameType=kind})
            assert(f:GetObjectType() == kind)
            assert(f:GetParent() == nil)
            assert(f:GetName() == nil)
            assert(f:IsShown() and not f:IsForbidden())
        end
        local parent = CreateFrame("Frame", "OptionsParent")
        local child = CreateFrameWithOptions({frameType="Frame", name="$parentChild", parent=parent, id=37})
        assert(child:GetParent() == parent)
        assert(child:GetName() == "OptionsParentChild")
        assert(OptionsParentChild == child and child:GetID() == 37)
        local positional = CreateFrame("Button", "OptionsLegacy", parent, nil, 19)
        assert(positional:GetParent() == parent and positional:GetID() == 19)
    "#).unwrap();
}

#[test]
fn create_frame_options_template_order_and_lifecycle() {
    let env = options_env();
    env.exec(
        r#"
        local f = CreateFrameWithOptions({frameType="Frame", parent=UIParent,
            inherits={"OptionsFirstTemplate", "OptionsSecondTemplate"}})
        assert(f.marker == "second")
        assert(table.concat(OptionsTrace, ",") == "load:true:false,show:second")
        OptionsTrace = {}
        local reversed = CreateFrameWithOptions({frameType="Frame", parent=UIParent,
            inherits={"OptionsSecondTemplate", "OptionsFirstTemplate"}})
        assert(reversed.marker == "first")
        assert(table.concat(OptionsTrace, ",") == "load:true:false,show:first")
        OptionsTrace = {}
        local hidden = CreateFrameWithOptions({frameType="Frame", parent=UIParent,
            inherits={"OptionsFirstTemplate"}, hidden=true, forbidden=true})
        assert(not hidden:IsShown() and hidden:IsForbidden())
        assert(table.concat(OptionsTrace, ",") == "load:false:true")
        hidden:Show()
        assert(table.concat(OptionsTrace, ",") == "load:false:true,show:first")
    "#,
    )
    .unwrap();
}

/// VERIFIED on Retail and PTR, INFERRED on Forever (item 77): false and nil leave the visibility to the
/// templates.
#[test]
fn create_frame_options_hidden_false_leaves_visibility_to_the_template() {
    let env = options_env();
    env.exec(
        r#"
        for _, hidden in ipairs({"false", "nil"}) do
            local options = {frameType="Frame", parent=UIParent, inherits={"OptionsHiddenTemplate"}}
            if hidden == "false" then options.hidden = false end
            OptionsTrace = {}
            local f = CreateFrameWithOptions(options)
            assert(not f:IsShown() and not f:IsForbidden(), hidden)
            assert(table.concat(OptionsTrace, ",") == "child load,parent load", hidden)
            f:Show()
            assert(table.concat(OptionsTrace, ",")
                == "child load,parent load,child show,parent show", hidden)

            options.inherits = {"OptionsVisibleTemplate"}
            OptionsTrace = {}
            assert(CreateFrameWithOptions(options):IsShown(), hidden)
            assert(table.concat(OptionsTrace, ",")
                == "child load,child show,parent load,parent show", hidden)
        end
    "#,
    )
    .unwrap();
}

/// INFERRED (item 77.3): the option hides the frame after all templates and before OnLoad.
#[test]
fn create_frame_options_hidden_true_hides_the_children_of_a_shown_template() {
    let env = options_env();
    env.exec(
        r#"
        local f = CreateFrameWithOptions({frameType="Frame", parent=UIParent, hidden=true,
            inherits={"OptionsVisibleTemplate"}})
        assert(not f:IsShown())
        assert(table.concat(OptionsTrace, ",") == "child load,child show,child hide,parent load")
        for _, hidden in ipairs({true, 0, "false"}) do
            assert(not CreateFrameWithOptions({frameType="Frame", hidden=hidden}):IsShown())
        end
    "#,
    )
    .unwrap();
}

/// VERIFIED (item 79): OnLoad reads the option, and the client writes a given id again afterwards.
#[test]
fn create_frame_options_id_wins_over_set_id_in_on_load() {
    let env = options_env();
    env.exec(
        r#"
        local f = CreateFrameWithOptions({frameType="Frame", id=37,
            inherits={"OptionsSetIDTemplate"}})
        assert(OptionsLoadID == 37 and f:GetID() == 37)
        local zero = CreateFrameWithOptions({frameType="Frame", id=0,
            inherits={"OptionsSetIDTemplate"}})
        assert(zero:GetID() == 0)
        local omitted = CreateFrameWithOptions({frameType="Frame",
            inherits={"OptionsSetIDTemplate"}})
        assert(omitted:GetID() == 5)
    "#,
    )
    .unwrap();
}

/// VERIFIED on Retail (item 79), the text INFERRED on PTR and Forever.
#[test]
fn create_frame_options_forbidden_raises_for_a_tainted_caller() {
    let env = options_env();
    env.exec(
        r#"
        assert(CreateFrameWithOptions({frameType="Frame", forbidden=0}):IsForbidden())
        local function create(forbidden)
            return CreateFrameWithOptions({frameType="Frame", name="OptionsTainted",
                forbidden=forbidden})
        end
        debug.setobjecttaint(create, "OptionsAddon")
        for _, forbidden in ipairs({true, 0}) do
            local ok, err = pcall(create, forbidden)
            assert(not ok and err == "CreateFrameWithOptions(): Cannot create a forbidden " ..
                "frame from a tainted context.\nLua Taint: OptionsAddon", tostring(err))
            assert(OptionsTainted == nil)
        end
        assert(not create(false):IsForbidden())
    "#,
    )
    .unwrap();
}

#[test]
fn create_frame_options_under_hidden_parent_sends_no_on_show() {
    let env = options_env();
    env.exec(
        r#"
        local parent = CreateFrame("Frame")
        parent:Hide()
        OptionsTrace = {}
        local child = CreateFrameWithOptions({frameType="Frame", parent=parent,
            inherits={"OptionsFirstTemplate"}})
        assert(child:IsShown() and not child:IsVisible())
        assert(table.concat(OptionsTrace, ",") == "load:true:false")
    "#,
    )
    .unwrap();
}

#[test]
fn create_frame_options_rejects_malformed_fields_before_creation() {
    let env = options_env();
    env.exec(r#"
        local cases = {
            false, {}, {frameType=12}, {frameType="UnknownWidget"},
            {frameType="Frame", name=7}, {frameType="Frame", parent={}},
            {frameType="Frame", inherits="OptionsFirstTemplate"},
            {frameType="Frame", inherits={"OptionsFirstTemplate", false}},
            {frameType="Frame", inherits={[2]="OptionsFirstTemplate"}},
            {frameType="Frame", inherits={"OptionsFirstTemplate,OptionsSecondTemplate"}},
            {frameType="Frame", id=1.5}, {frameType="Frame", id=0/0},
        }
        for _, options in ipairs(cases) do
            if type(options) == "table" and options.name == nil then options.name = "OptionsInvalid" end
            local ok, err = pcall(CreateFrameWithOptions, options)
            assert(not ok and type(err) == "string")
            assert(OptionsInvalid == nil)
        end
        assert(not pcall(CreateFrameWithOptions))
        local valid = CreateFrameWithOptions({frameType="Frame", name="OptionsAfterInvalid"})
        assert(valid:IsShown() and not valid:IsForbidden())
    "#).unwrap();
}

/// VERIFIED: the globals. INFERRED: the second table of the registration is the secure
/// environment (item 78 C).
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_create_frame_options_exists_in_both_environments() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(type(CreateFrameWithOptions) == "function")
        local secure = rawget(__secureenv, "CreateFrameWithOptions")
        assert(type(secure) == "function")
        assert(secure({frameType="Frame", id=3}):GetID() == 3)
    "#,
    )
    .unwrap();
}
