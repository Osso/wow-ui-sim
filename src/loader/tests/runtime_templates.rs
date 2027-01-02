use super::*;
use crate::loader::xml_lifecycle::{LifecycleScripts, fire_lifecycle_scripts};

#[test]
fn lifecycle_scripts_use_passed_frame_id_instead_of_name_lookup() {
    let t = load_test_xml(
        "lifecycle-frame-id",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="LifecycleRefFrame" parent="UIParent">
                <Scripts>
                    <OnLoad>LIFECYCLE_REF_ONLOAD = (LIFECYCLE_REF_ONLOAD or 0) + 1</OnLoad>
                    <OnShow>LIFECYCLE_REF_ONSHOW = (LIFECYCLE_REF_ONSHOW or 0) + 1</OnShow>
                </Scripts>
            </Frame>
        </Ui>
        "#,
    );

    let frame_id = t
        .env
        .state()
        .borrow()
        .widgets
        .get_id_by_name("LifecycleRefFrame")
        .expect("LifecycleRefFrame should exist");

    fire_lifecycle_scripts(
        &t.env.loader_env(),
        frame_id,
        "DefinitelyNotTheFrameName",
        LifecycleScripts {
            on_load: true,
            on_show: true,
        },
    );

    let (on_load_count, on_show_count): (i32, i32) = t
        .env
        .eval("return LIFECYCLE_REF_ONLOAD or 0, LIFECYCLE_REF_ONSHOW or 0")
        .unwrap();

    assert_eq!(
        on_load_count, 2,
        "OnLoad should fire again via direct frame id"
    );
    assert_eq!(
        on_show_count, 2,
        "OnShow should fire again via direct frame id"
    );
}

#[test]
fn test_hidden_runtime_parent_does_not_hide_shown_template_children() {
    let t = load_test_xml(
        "runtime-hidden-parent-template-children",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="RuntimeVisibleChildTemplate" virtual="true">
                <Frames>
                    <Frame parentKey="ShownChild">
                        <Size x="10" y="10"/>
                    </Frame>
                </Frames>
            </Frame>
        </Ui>
        "#,
    );

    t.env
        .exec(
            r#"
            local parent = CreateFrame("Frame", "RuntimeHiddenTemplateParent", UIParent, "RuntimeVisibleChildTemplate")
            parent:Hide()
            assert(parent.ShownChild ~= nil, "template child should exist")
            assert(parent.ShownChild:IsShown(), "template child should keep its own shown flag while parent is hidden")
            assert(not parent.ShownChild:IsVisible(), "template child should not be effectively visible while parent is hidden")

            parent:Show()
            assert(parent.ShownChild:IsShown(), "template child shown flag should survive parent show")
            assert(parent.ShownChild:IsVisible(), "template child should become visible once parent is shown")
        "#,
        )
        .unwrap();
}

#[test]
fn runtime_child_key_values_exist_before_inherited_onload() {
    let t = load_test_xml(
        "runtime-child-key-values-before-inherited-onload",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Button name="NeedsInstanceValueTemplate" virtual="true">
                <Scripts>
                    <OnLoad>
                        if self.slotName == nil then
                            error("missing slotName")
                        end
                        self.loadedSlotName = self.slotName
                    </OnLoad>
                </Scripts>
            </Button>

            <Frame name="RuntimeChildKeyValueParentTemplate" virtual="true">
                <Frames>
                    <ItemButton parentKey="Child" inherits="NeedsInstanceValueTemplate">
                        <KeyValues>
                            <KeyValue key="slotName" value="Prof0ToolSlot" type="string"/>
                        </KeyValues>
                    </ItemButton>
                    <ItemButton parentKey="SecondChild" inherits="NeedsInstanceValueTemplate">
                        <KeyValues>
                            <KeyValue key="slotName" value="Prof0Gear0Slot" type="string"/>
                        </KeyValues>
                    </ItemButton>
                    <DropdownButton parentKey="LinkButton"/>
                </Frames>
            </Frame>
        </Ui>
        "#,
    );

    t.env
        .exec(
            r#"
            local parent = CreateFrame("Frame", "RuntimeChildKeyValueParent", UIParent, "RuntimeChildKeyValueParentTemplate")
            assert(parent.Child ~= nil, "template child should exist")
            assert(parent.SecondChild ~= nil, "second template child should exist")
            assert(parent.LinkButton ~= nil, "dropdown template child should exist")
            assert(parent.Child:GetName() == nil, "anonymous template child GetName should be nil")
            assert(parent.Child.loadedSlotName == "Prof0ToolSlot", "inherited OnLoad should see child KeyValues")
            assert(parent.SecondChild.loadedSlotName == "Prof0Gear0Slot", "second inherited OnLoad should see child KeyValues")
        "#,
        )
        .unwrap();
}

#[test]
fn test_runtime_action_button_template_avoids_lua_layer_and_button_texture_methods() {
    let t = load_test_xml(
        "runtime-action-button-template-direct-layers",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <CheckButton name="ActionButtonTemplate" virtual="true">
                <Layers>
                    <Layer level="BACKGROUND">
                        <Texture name="$parentIcon" parentKey="icon" atlas="UI-HUD-ActionBar-IconFrame-Background">
                            <Anchors>
                                <Anchor point="CENTER"/>
                            </Anchors>
                        </Texture>
                    </Layer>
                    <Layer level="OVERLAY">
                        <FontString name="$parentName" parentKey="Name" inherits="GameFontHighlightSmallOutline" justifyH="RIGHT">
                            <Size x="36" y="10"/>
                            <Anchors>
                                <Anchor point="BOTTOM" x="0" y="2"/>
                            </Anchors>
                        </FontString>
                    </Layer>
                </Layers>
                <NormalTexture name="$parentNormalTexture" parentKey="NormalTexture" atlas="UI-HUD-ActionBar-IconFrame">
                    <Size x="46" y="45"/>
                    <Anchors>
                        <Anchor point="TOPLEFT"/>
                    </Anchors>
                </NormalTexture>
                <PushedTexture parentKey="PushedTexture" atlas="UI-HUD-ActionBar-IconFrame-Down">
                    <Size x="46" y="45"/>
                    <Anchors>
                        <Anchor point="TOPLEFT"/>
                    </Anchors>
                </PushedTexture>
            </CheckButton>
        </Ui>
        "#,
    );

    t.env
        .exec(
            r#"
            local methods = getmetatable(CreateFrame("CheckButton", nil, UIParent)).__index
            local calls = {}
            for _, name in ipairs({"CreateTexture", "CreateFontString", "SetNormalTexture", "SetPushedTexture"}) do
                local original = assert(methods[name], name)
                methods[name] = function(...)
                    calls[#calls + 1] = name
                    return original(...)
                end
            end
            local button = CreateFrame("CheckButton", "ActionButtonDirectLayerFastPath", UIParent, "ActionButtonTemplate")
            assert(button.icon ~= nil, "layer texture parentKey should exist")
            assert(button.Name ~= nil, "layer fontstring parentKey should exist")
            assert(button:GetNormalTexture() ~= nil, "normal texture should exist")
            assert(button:GetPushedTexture() ~= nil, "pushed texture should exist")
            assert(ActionButtonDirectLayerFastPathIcon == button.icon, "named layer texture global should resolve")
            assert(ActionButtonDirectLayerFastPathNormalTexture == button:GetNormalTexture(), "named button texture global should resolve")
            assert(button.icon:GetParent() == button, "layer texture parent should match")
            assert(button.Name:GetParent() == button, "layer fontstring parent should match")
            assert(button:GetNormalTexture():GetParent() == button, "normal texture parent should match")
            assert(button:GetPushedTexture():GetParent() == button, "pushed texture parent should match")
            assert(#calls == 0, "template regions should not use Lua creation methods: " .. table.concat(calls, ","))
            button:CreateTexture()
            assert(calls[1] == "CreateTexture", "the call recorder should see Lua creation methods")
        "#,
        )
        .unwrap();
}

#[test]
fn test_runtime_template_nested_anonymous_layers_keep_outer_parent_name() {
    let t = load_test_xml(
        "runtime-anon-wrapper-layer-names",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Button name="NestedLayerTemplate" virtual="true">
                <Frames>
                    <Frame>
                        <Frames>
                            <Frame>
                                <Layers>
                                    <Layer level="OVERLAY">
                                        <Texture name="$parentGlow"/>
                                    </Layer>
                                </Layers>
                            </Frame>
                        </Frames>
                    </Frame>
                </Frames>
            </Button>
        </Ui>
        "#,
    );

    t.env
        .exec(
            r#"
            local frame = CreateFrame("Button", "NestedLayerRuntimeProbe", UIParent, "NestedLayerTemplate")
            assert(NestedLayerRuntimeProbeGlow ~= nil, "nested layer child should keep the outer $parent name through anonymous wrappers")
            "#,
        )
        .unwrap();
}

#[test]
fn test_anonymous_runtime_template_mixin_and_key_values_apply() {
    let t = load_test_xml(
        "runtime-anon-template-mixin-keyvalues",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="AnonymousRuntimeTemplateTest" virtual="true" mixin="AnonymousRuntimeTemplateMixin">
                <KeyValues>
                    <KeyValue key="myString" value="hello"/>
                    <KeyValue key="myNumber" value="42" type="number"/>
                    <KeyValue key="myBool" value="true" type="boolean"/>
                    <KeyValue key="myGlobal" value="AnonymousRuntimeTemplateGlobals.Token" type="global"/>
                </KeyValues>
            </Frame>
        </Ui>
        "#,
    );

    t.env
        .exec(
            r#"
            AnonymousRuntimeTemplateGlobals = { Token = "ready" }
            AnonymousRuntimeTemplateMixin = {
                Describe = function(self)
                    return self.myString .. ":" .. tostring(self.myNumber) .. ":" .. tostring(self.myBool) .. ":" .. self.myGlobal
                end,
            }

            local frame = CreateFrame("Frame", nil, UIParent, "AnonymousRuntimeTemplateTest")
            assert(frame.myString == "hello", "anonymous string key value should apply")
            assert(frame.myNumber == 42, "anonymous numeric key value should apply")
            assert(frame.myBool == true, "anonymous boolean key value should apply")
            assert(frame.myGlobal == "ready", "anonymous dotted global key value should resolve")
            assert(frame:Describe() == "hello:42:true:ready", "anonymous mixin method should apply")
        "#,
        )
        .unwrap();
}

#[test]
fn test_runtime_template_local_mixin_and_key_value_apply() {
    let env = WowLuaEnv::new().unwrap();
    preload_shared_templates(&env);
    let temp_dir = std::env::temp_dir().join("wow-sim-runtime-template-local-source");
    std::fs::create_dir_all(&temp_dir).unwrap();
    let lua_path = temp_dir.join("test.lua");
    let xml_path = temp_dir.join("test.xml");
    std::fs::write(
        &lua_path,
        r#"
        local _addonName, addon = ...
        addon.localToken = "from-local-keyvalue"
        addon.Nested = {}
        addon.Nested.LocalMixin = {
            DescribeLocal = function(self)
                return self.localToken
            end,
        }
        "#,
    )
    .unwrap();
    std::fs::write(
        &xml_path,
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="RuntimeTemplateLocalSource" virtual="true">
                <Mixins>
                    <Mixin key="Nested.LocalMixin" source="local"/>
                </Mixins>
                <KeyValues>
                    <KeyValue key="localToken" value="localToken" type="local"/>
                </KeyValues>
            </Frame>
        </Ui>
        "#,
    )
    .unwrap();

    register_loading_test_addon(&env);
    let addon_table = env.create_addon_table().unwrap();
    let ctx = AddonContext {
        name: "TestAddon",
        table: addon_table,
        addon_root: &temp_dir,
        use_secure_env: false,
        taint: false,
    };
    load_lua_file(
        &env.loader_env(),
        &lua_path,
        &ctx,
        &mut LoadTiming::default(),
    )
    .unwrap();
    load_xml_file(
        &env.loader_env(),
        &xml_path,
        &ctx,
        &mut LoadTiming::default(),
        &mut Vec::new(),
    )
    .unwrap();

    let result: String = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", "RuntimeTemplateLocalSourceInstance", UIParent, "RuntimeTemplateLocalSource")
            return frame:DescribeLocal()
            "#,
        )
        .unwrap();
    // Only the modern clients know the type "local"; elsewhere the text is the value (answer 386).
    let expected = if cfg!(modern_retail_api) {
        "from-local-keyvalue"
    } else {
        "localToken"
    };
    assert_eq!(result, expected);

    let _ = std::fs::remove_dir_all(&temp_dir);
}

/// The factory applies the mixins of all template nodes before it processes any
/// node (clean-room item 57, VERIFIED on Retail and Forever; PTR and Mists: item 66b), and `method=` binds
/// the composed method. So the base node also binds the child mixin's `OnLoad`.
#[test]
fn test_runtime_template_inherited_method_onload_append_chain_runs() {
    let t = load_test_xml(
        "runtime-template-inherited-method-onload-chain",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="RuntimeMethodScriptBaseTemplate" virtual="true" mixin="RuntimeMethodScriptBaseMixin">
                <Scripts>
                    <OnLoad method="OnLoad"/>
                </Scripts>
            </Frame>
            <Frame name="RuntimeMethodScriptChildTemplate" virtual="true" inherits="RuntimeMethodScriptBaseTemplate" mixin="RuntimeMethodScriptChildMixin">
                <Scripts>
                    <OnLoad method="OnLoad" inherit="append"/>
                </Scripts>
            </Frame>
        </Ui>
        "#,
    );

    t.env
        .exec(
            r#"
            RuntimeMethodScriptOrder = {}
            RuntimeMethodScriptBaseMixin = {
                OnLoad = function(self)
                    table.insert(RuntimeMethodScriptOrder, "base")
                end,
            }
            RuntimeMethodScriptChildMixin = {
                OnLoad = function(self)
                    table.insert(RuntimeMethodScriptOrder, "child")
                end,
            }

            local frame = CreateFrame("Frame", "RuntimeMethodScriptChainedFrame", UIParent, "RuntimeMethodScriptChildTemplate")
            collectgarbage("collect")
            local onLoad = frame:GetScript("OnLoad")
            assert(type(onLoad) == "function", "runtime template OnLoad handler should stay callable")
            onLoad(frame)
            local order = table.concat(RuntimeMethodScriptOrder, ",")
            assert(order == "child,child,child,child", "both chained handlers should bind the composed OnLoad: " .. order)
        "#,
        )
        .unwrap();
}

#[test]
fn template_hidden_parent_delays_child_on_show() {
    let t = load_test_xml(
        "runtime-template-hidden-parent-on-show",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="HiddenParentTemplate" virtual="true" hidden="true">
                <Frames>
                    <Frame parentKey="Child">
                        <Scripts>
                            <OnLoad>self.loads = (self.loads or 0) + 1</OnLoad>
                            <OnShow>self.shows = (self.shows or 0) + 1</OnShow>
                        </Scripts>
                    </Frame>
                </Frames>
            </Frame>
        </Ui>
        "#,
    );

    t.env
        .exec(
            r#"
            local parent = CreateFrame("Frame", nil, UIParent, "HiddenParentTemplate")
            assert(not parent:IsShown() and parent.Child:IsShown())
            assert(parent.Child.loads == 1, "child OnLoad should run during creation")
            assert(parent.Child.shows == nil, "child OnShow should not run under a hidden parent")
            parent:Show()
            assert(parent.Child.shows == 1, "child OnShow should run when the parent is shown")
            "#,
        )
        .unwrap();
}

/// Mixins and KeyValues of all templates come first. Then each template applies its
/// size and creates its children before the next template.
#[test]
fn templates_apply_in_order_with_their_children() {
    let t = load_test_xml(
        "runtime-template-node-order",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="OrderTemplateA" virtual="true">
                <Size x="20" y="20"/>
                <Frames>
                    <Frame>
                        <Scripts>
                            <OnLoad>RecordTemplateOrder("A load", self:GetParent())</OnLoad>
                            <OnShow>RecordTemplateOrder("A show", self:GetParent())</OnShow>
                        </Scripts>
                    </Frame>
                </Frames>
            </Frame>
            <Frame name="OrderTemplateB" virtual="true">
                <Size x="40" y="40"/>
                <KeyValues>
                    <KeyValue key="token" value="ready"/>
                </KeyValues>
                <Frames>
                    <Frame>
                        <Scripts>
                            <OnLoad>RecordTemplateOrder("B load", self:GetParent())</OnLoad>
                            <OnShow>RecordTemplateOrder("B show", self:GetParent())</OnShow>
                        </Scripts>
                    </Frame>
                </Frames>
                <Scripts>
                    <OnLoad>RecordTemplateOrder("parent load", self)</OnLoad>
                </Scripts>
            </Frame>
        </Ui>
        "#,
    );

    let order: String = t
        .env
        .eval(
            r#"
            local order = {}
            function RecordTemplateOrder(step, parent)
                order[#order + 1] = step .. " " .. parent:GetWidth() .. " " .. tostring(parent.token)
            end
            CreateFrame("Frame", nil, UIParent, "OrderTemplateA, OrderTemplateB")
            return table.concat(order, ", ")
            "#,
        )
        .unwrap();
    assert_eq!(
        order,
        "A load 20 ready, A show 20 ready, B load 40 ready, B show 40 ready, parent load 40 ready"
    );
}

/// A child sees the strata, the level, the attributes, the input flags and the scripts of its own
/// template and of the templates before it, and the KeyValues of all (clean-room answers 57, 58 and 439).
#[test]
fn a_child_of_a_template_does_not_see_the_properties_of_a_later_template() {
    let child = |step: &str| {
        format!(
            r#"<Frames><Frame><Scripts>
                <OnLoad>RecordParent("{step}", self:GetParent())</OnLoad>
            </Scripts></Frame></Frames>"#
        )
    };
    let xml = format!(
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="SeenTemplateA" virtual="true" frameStrata="LOW" frameLevel="5">
                <Attributes><Attribute name="first" value="a"/></Attributes>
                {}
            </Frame>
            <Frame name="SeenTemplateB" virtual="true" enableMouse="true" frameStrata="HIGH" frameLevel="9">
                <KeyValues><KeyValue key="token" value="ready"/></KeyValues>
                <Attributes><Attribute name="second" value="b"/></Attributes>
                {}
                <Scripts><OnEvent>return</OnEvent></Scripts>
            </Frame>
        </Ui>
        "#,
        child("A"),
        child("B")
    );
    let t = load_test_xml("runtime-template-node-properties", &xml);
    let seen: String = t
        .env
        .eval(
            r#"
            local seen = {}
            function RecordParent(step, parent)
                seen[#seen + 1] = table.concat({step, parent.token, tostring(parent:GetAttribute("first")),
                    tostring(parent:GetAttribute("second")), tostring(parent:IsMouseEnabled()),
                    tostring(parent:GetScript("OnEvent") ~= nil), parent:GetFrameStrata(),
                    parent:GetFrameLevel()}, " ")
            end
            CreateFrame("Frame", nil, UIParent, "SeenTemplateA, SeenTemplateB")
            return table.concat(seen, ", ")
            "#,
        )
        .unwrap();
    assert_eq!(
        seen,
        "A ready a nil false false LOW 5, B ready a b true true HIGH 9"
    );
}

const SHOW_TRANSITION_TEMPLATES: &str = r#"
    <Script>
        ShowOrder = {}
        function RecordShowOrder(step) ShowOrder[#ShowOrder + 1] = step end
    </Script>
    <Frame name="HiddenNodeTemplate" virtual="true" hidden="true">
        <Frames>
            <Frame parentKey="Child">
                <Scripts>
                    <OnLoad>RecordShowOrder("child load")</OnLoad>
                    <OnShow>RecordShowOrder("child show")</OnShow>
                    <OnHide>RecordShowOrder("child hide")</OnHide>
                </Scripts>
            </Frame>
            <Frame parentKey="HiddenChild" hidden="true">
                <Scripts><OnShow>RecordShowOrder("hidden child show")</OnShow></Scripts>
            </Frame>
        </Frames>
        <Scripts>
            <OnLoad>RecordShowOrder("parent load")</OnLoad>
            <OnShow>RecordShowOrder("parent show")</OnShow>
        </Scripts>
    </Frame>
    <Frame name="PlainNodeTemplate" virtual="true">
        <Frames>
            <Frame parentKey="PlainChild">
                <Scripts>
                    <OnLoad>RecordShowOrder("plain child load")</OnLoad>
                    <OnShow>RecordShowOrder("plain child show")</OnShow>
                    <OnHide>RecordShowOrder("plain child hide")</OnHide>
                </Scripts>
            </Frame>
        </Frames>
        <Scripts>
            <OnLoad>RecordShowOrder("plain parent load")</OnLoad>
            <OnShow>RecordShowOrder("plain parent show")</OnShow>
            <OnHide>RecordShowOrder("plain parent hide")</OnHide>
        </Scripts>
    </Frame>
    <Frame name="ShownNodeTemplate" virtual="true" hidden="false">
        <Frames>
            <Frame parentKey="SecondChild">
                <Scripts>
                    <OnShow>RecordShowOrder("second child show")</OnShow>
                    <OnHide>RecordShowOrder("second child hide")</OnHide>
                </Scripts>
            </Frame>
        </Frames>
    </Frame>
"#;

fn load_show_transition_xml(name: &str, instances: &str) -> TestCtx {
    load_test_xml(
        name,
        &format!(
            r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">{SHOW_TRANSITION_TEMPLATES}{instances}</Ui>"#
        ),
    )
}

fn show_order(t: &TestCtx) -> String {
    t.env
        .eval(r#"return table.concat(ShowOrder, ", ")"#)
        .unwrap()
}

#[test]
fn instance_shown_over_hidden_template_sends_child_on_show_once() {
    let t = load_show_transition_xml(
        "show-transition-instance",
        r#"<Frame name="ShownInstance" parent="UIParent" hidden="false" inherits="HiddenNodeTemplate"/>"#,
    );
    assert_eq!(
        show_order(&t),
        "child load, child show, parent load, parent show"
    );
    let visible: bool = t
        .env
        .eval("return ShownInstance:IsVisible() and ShownInstance.Child:IsVisible()")
        .unwrap();
    assert!(visible);
}

#[test]
fn later_template_shows_children_of_hidden_template_once() {
    let t = load_show_transition_xml("show-transition-two-templates", "");
    t.env
        .exec(r#"CreateFrame("Frame", nil, UIParent, "HiddenNodeTemplate, ShownNodeTemplate")"#)
        .unwrap();
    assert_eq!(
        show_order(&t),
        "child load, child show, second child show, parent load, parent show"
    );
}

#[test]
fn nested_child_shown_over_hidden_template_sends_on_show_once() {
    let t = load_show_transition_xml(
        "show-transition-nested",
        r#"
        <Frame name="OuterTemplate" virtual="true" hidden="true">
            <Frames><Frame parentKey="Inner" hidden="false" inherits="HiddenNodeTemplate"/></Frames>
        </Frame>
        "#,
    );
    t.env
        .exec(r#"ShowTransitionOuter = CreateFrame("Frame", nil, UIParent, "OuterTemplate")"#)
        .unwrap();
    assert_eq!(show_order(&t), "child load, parent load");
    t.env.exec("ShowTransitionOuter:Show()").unwrap();
    assert_eq!(
        show_order(&t),
        "child load, parent load, child show, parent show"
    );
}

/// VERIFIED on Mists and Retail (item 75.4): the frame itself gets no OnShow and no OnHide.
#[test]
fn instance_hidden_over_shown_template_shows_and_hides_the_child() {
    let t = load_show_transition_xml(
        "show-transition-reverse",
        r#"<Frame name="HiddenInstance" parent="UIParent" hidden="true" inherits="PlainNodeTemplate"/>"#,
    );
    assert_eq!(
        show_order(&t),
        "plain child load, plain child show, plain child hide, plain parent load"
    );
    let shown: bool = t.env.eval("return HiddenInstance:IsShown()").unwrap();
    assert!(!shown);
}

/// Clean-room answer 475, Q7: the raise belongs to the walk, before every handler.
#[test]
fn child_sees_the_raise_of_a_node_that_shows_the_frame() {
    let t = load_show_transition_xml(
        "show-transition-raise",
        r#"
        <Frame name="RaisedNodeTemplate" virtual="true" toplevel="true" hidden="true">
            <Frames><Frame><Scripts><OnShow>
                local raised = self:GetParent():GetRaisedFrameLevel() ~= 0
                RecordShowOrder(raised and "raised" or "not raised")
            </OnShow></Scripts></Frame></Frames>
        </Frame>
        <Frame name="RaisedNode" parent="UIParent" hidden="false" inherits="RaisedNodeTemplate"/>
        "#,
    );
    assert_eq!(show_order(&t), "raised");
}

/// Clean-room answer 476, Q4: the first OnShow does not wait for the queue.
#[test]
fn frame_created_in_a_queued_handler_shows_inside_create_frame() {
    let t = load_show_transition_xml("show-transition-in-handler", "");
    t.env
        .exec(
            r#"
            local owner = CreateFrame("Frame", nil, UIParent)
            owner:Hide()
            owner:SetScript("OnShow", function()
                CreateFrame("Frame", nil, UIParent, "PlainNodeTemplate")
                RecordShowOrder("owner end")
            end)
            owner:Show()
            "#,
        )
        .unwrap();
    assert_eq!(
        show_order(&t),
        "plain child load, plain child show, plain parent load, plain parent show, owner end"
    );
}

const HIDES_BASE_TEMPLATE: &str = r#"<Frame name="HidesBaseTemplate" virtual="true" hidden="true" inherits="PlainNodeTemplate"/>"#;

/// VERIFIED on Retail, INFERRED on Mists (item 75.3).
#[test]
fn instance_shown_over_hidden_template_shows_the_child_of_a_shown_base_again() {
    let t = load_show_transition_xml(
        "show-transition-shown-over-hidden-over-base",
        &format!(
            r#"{HIDES_BASE_TEMPLATE}<Frame name="ShownAgain" parent="UIParent" hidden="false" inherits="HidesBaseTemplate"/>"#
        ),
    );
    assert_eq!(
        show_order(&t),
        "plain child load, plain child show, plain child hide, plain child show, \
         plain parent load, plain parent show"
    );
}

/// VERIFIED on Retail, INFERRED on Mists (item 75.3).
#[test]
fn template_hidden_over_shown_base_shows_and_hides_the_child() {
    let t = load_show_transition_xml("show-transition-hidden-over-base", HIDES_BASE_TEMPLATE);
    t.env
        .exec(r#"CreateFrame("Frame", nil, UIParent, "HidesBaseTemplate")"#)
        .unwrap();
    assert_eq!(
        show_order(&t),
        "plain child load, plain child show, plain child hide, plain parent load"
    );
}

/// VERIFIED on Mists and Retail (item 75.6): each child of the instance loads and shows before the next.
#[test]
fn instance_children_load_and_show_one_by_one_before_the_parent() {
    let t = load_show_transition_xml(
        "show-transition-instance-children",
        r#"
        <Frame name="ParentOfTwo" parent="UIParent" hidden="false" inherits="HiddenNodeTemplate">
            <Frames>
                <Frame><Scripts>
                    <OnLoad>RecordShowOrder("first load")</OnLoad>
                    <OnShow>RecordShowOrder("first show")</OnShow>
                </Scripts></Frame>
                <Frame><Scripts>
                    <OnLoad>RecordShowOrder("second load")</OnLoad>
                    <OnShow>RecordShowOrder("second show")</OnShow>
                </Scripts></Frame>
            </Frames>
        </Frame>
        "#,
    );
    assert_eq!(
        show_order(&t),
        "child load, child show, first load, first show, second load, second show, \
         parent load, parent show"
    );
}

/// `Show()` in OnLoad sends OnShow, and the frame gets its OnShow after OnLoad too. VERIFIED on
/// Mists and Retail for `hidden="false"`, INFERRED for the two other cases (item 75.7, Forever).
#[test]
fn hide_and_show_in_on_load_send_a_second_on_show() {
    let cases = [
        (
            r#"hidden="false" inherits="HiddenNodeTemplate""#,
            "child load, child show, parent load, child hide, parent hide, child show, \
             parent show, parent show",
        ),
        (
            r#"inherits="HiddenNodeTemplate""#,
            "child load, parent load, child show, parent show, parent show",
        ),
        (
            r#"inherits="PlainNodeTemplate""#,
            "plain child load, plain child show, parent load, plain child hide, parent hide, \
             plain child show, plain parent show, plain parent show",
        ),
    ];
    for (attributes, expected) in cases {
        let t = load_show_transition_xml(
            "show-transition-toggle-in-load",
            &format!(
                r#"
                <Frame name="TogglesInLoad" parent="UIParent" {attributes}>
                    <Scripts>
                        <OnLoad>RecordShowOrder("parent load"); self:Hide(); self:Show()</OnLoad>
                        <OnHide>RecordShowOrder("parent hide")</OnHide>
                    </Scripts>
                </Frame>
                "#
            ),
        );
        assert_eq!(show_order(&t), expected, "{attributes}");
    }
}

/// VERIFIED on Retail, INFERRED on Mists (item 75.7): the client reads the visibility for the
/// OnShow of the frame after OnLoad.
#[test]
fn on_load_decides_whether_the_frame_gets_on_show() {
    let instance = |hidden, call| {
        format!(
            r#"
            <Frame name="ChangesInLoad" parent="UIParent" hidden="{hidden}" inherits="HiddenNodeTemplate">
                <Scripts>
                    <OnLoad>RecordShowOrder("parent load"); self:{call}()</OnLoad>
                    <OnHide>RecordShowOrder("parent hide")</OnHide>
                </Scripts>
            </Frame>
            "#
        )
    };
    let hides = load_show_transition_xml("show-transition-hide-in-load", &instance(false, "Hide"));
    assert_eq!(
        show_order(&hides),
        "child load, child show, parent load, child hide, parent hide"
    );
    let shows = load_show_transition_xml("show-transition-show-in-load", &instance(true, "Show"));
    assert_eq!(
        show_order(&shows),
        "child load, parent load, child show, parent show, parent show"
    );
}

/// VERIFIED on Retail, PTR and Forever (item 79), INFERRED on the other clients.
#[test]
fn create_frame_id_argument_wins_over_set_id_in_on_load() {
    let t = load_test_xml(
        "create-frame-id-argument",
        r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="SetsIDTemplate" virtual="true">
                <Scripts><OnLoad>SetsIDLoadID = self:GetID(); self:SetID(5)</OnLoad></Scripts>
            </Frame>
        </Ui>"#,
    );
    t.env
        .exec(
            r#"
            assert(CreateFrame("Frame", nil, UIParent, "SetsIDTemplate", 37):GetID() == 37)
            assert(SetsIDLoadID == 37)
            assert(CreateFrame("Frame", nil, UIParent, "SetsIDTemplate", 0):GetID() == 0)
            assert(CreateFrame("Frame", nil, UIParent, "SetsIDTemplate"):GetID() == 5)
            "#,
        )
        .unwrap();
}

/// The form of ArenaEnemyMatchFrame1 and its pet frame. The KeyValues make the loader create
/// the instance with generated Lua code.
#[test]
fn template_child_on_load_reads_the_xml_id_of_its_parent() {
    let t = load_test_xml(
        "xml-id-before-template-children",
        r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="ParentIDTemplate" virtual="true">
                <Frames><Frame parentKey="child"><Scripts>
                    <OnLoad>self.parentID = self:GetParent():GetID()</OnLoad>
                </Scripts></Frame></Frames>
            </Frame>
            <Frame name="ParentIDHolder"><Frames>
                <Frame name="ParentIDInstance" inherits="ParentIDTemplate" id="3">
                    <KeyValues><KeyValue key="layoutIndex" value="5" type="number"/></KeyValues>
                </Frame>
            </Frames></Frame>
        </Ui>"#,
    );
    t.env
        .exec(
            r#"
            assert(ParentIDInstance.child.parentID == 3, ParentIDInstance.child.parentID)
            assert(ParentIDInstance:GetID() == 3 and ParentIDInstance.layoutIndex == 5)
            "#,
        )
        .unwrap();
}

/// The form of BarberShopFrame. The frame has no parent from the start, so its children see no
/// hidden ancestor and its own scripts wait for OnLoad.
#[test]
fn parentless_hidden_instance_under_hidden_ui_parent_gets_no_on_show_before_on_load() {
    let t = load_show_transition_xml(
        "show-transition-parentless",
        r#"
        <Script>UIParent:Hide()</Script>
        <Frame name="TopLevelParentScaleFrameTemplate" virtual="true"/>
        <Frame name="ParentlessInstance" toplevel="true" setAllPoints="true" hidden="true"
            inherits="PlainNodeTemplate, TopLevelParentScaleFrameTemplate"/>
        "#,
    );
    let loaded = "plain child load, plain child show, plain child hide, plain parent load";
    assert_eq!(show_order(&t), loaded);
    t.env
        .exec("assert(ParentlessInstance:GetParent() == nil); ParentlessInstance:Show()")
        .unwrap();
    assert_eq!(
        show_order(&t),
        format!("{loaded}, plain child show, plain parent show")
    );
}

#[test]
fn child_on_show_error_does_not_stop_the_shown_instance() {
    let t = load_show_transition_xml(
        "show-transition-error",
        r#"
        <Frame name="FailingChildTemplate" virtual="true" hidden="true">
            <Frames>
                <Frame><Scripts><OnShow>error("first child failed")</OnShow></Scripts></Frame>
                <Frame><Scripts><OnShow>RecordShowOrder("second child show")</OnShow></Scripts></Frame>
            </Frames>
            <Scripts>
                <OnLoad>RecordShowOrder("parent load")</OnLoad>
                <OnShow>RecordShowOrder("parent show")</OnShow>
            </Scripts>
        </Frame>
        <Frame name="FailingInstance" parent="UIParent" hidden="false" inherits="FailingChildTemplate"/>
        "#,
    );
    assert_eq!(
        show_order(&t),
        "second child show, parent load, parent show"
    );
    let sim = t.env.state().borrow();
    let errors: Vec<_> = sim
        .lua_errors
        .iter()
        .filter(|error| error.contains("first child failed"))
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
}

#[test]
fn named_descendant_does_not_create_a_suffix_field_on_the_ancestor() {
    let t = load_test_xml(
        "descendant-name",
        r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="SuffixTemplate" virtual="true"><Frames>
                <Frame parentKey="Group"><Frames>
                    <Frame name="$parentDetail" parentKey="Entry"/>
                </Frames></Frame>
            </Frames></Frame>
        </Ui>"#,
    );
    t.env
        .exec(
            r#"
        local outer = CreateFrame("Frame", "SuffixOwner", UIParent, "SuffixTemplate")
        assert(outer.Group.Entry == SuffixOwnerDetail and SuffixOwnerDetail ~= nil)
        assert(outer.detail == nil)
    "#,
        )
        .unwrap();
}
