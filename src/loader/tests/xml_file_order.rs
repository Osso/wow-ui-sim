//! A node loads its Layers and Frames in file order, after its inherited
//! templates. See docs/specs/xml-load-order.md.

use super::*;

#[test]
fn frames_written_first_resolve_at_region_creation() {
    let t = load_test_xml(
        "file-order-frames-first",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="OrderFramesFirst" parent="UIParent">
                <Frames>
                    <Frame parentKey="FramesFirstChild"/>
                </Frames>
                <Layers>
                    <Layer>
                        <FontString parentKey="Label">
                            <Anchors>
                                <Anchor point="LEFT" relativeKey="$parent.FramesFirstChild"/>
                            </Anchors>
                        </FontString>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    );

    t.assert_lua_true(
        "select(2, OrderFramesFirst.Label:GetPoint(1)) == OrderFramesFirst.FramesFirstChild",
        "the region anchors to the child",
    );
}

#[test]
fn layers_written_first_anchor_to_the_parent_for_good() {
    let t = load_test_xml(
        "file-order-layers-first",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="OrderLayersFirst" parent="UIParent">
                <Layers>
                    <Layer>
                        <FontString parentKey="Label">
                            <Anchors>
                                <Anchor point="LEFT" relativeKey="$parent.LayersFirstChild"/>
                            </Anchors>
                        </FontString>
                    </Layer>
                </Layers>
                <Frames>
                    <Frame parentKey="LayersFirstChild"/>
                </Frames>
            </Frame>
        </Ui>
        "#,
    );

    t.env.state().borrow_mut().widgets.rebuild_anchor_index();
    t.assert_lua_true(
        "OrderLayersFirst.LayersFirstChild ~= nil \
         and select(2, OrderLayersFirst.Label:GetPoint(1)) == OrderLayersFirst",
        "the later child does not change the anchor",
    );
}

#[test]
fn region_resolves_an_earlier_region_of_the_same_section() {
    let t = load_test_xml(
        "file-order-earlier-region",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="OrderEarlierRegion" parent="UIParent">
                <Layers>
                    <Layer>
                        <Texture parentKey="EarlierRegion"/>
                        <FontString parentKey="Label">
                            <Anchors>
                                <Anchor point="LEFT" relativeKey="$parent.EarlierRegion"/>
                            </Anchors>
                        </FontString>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    );

    t.assert_lua_true(
        "select(2, OrderEarlierRegion.Label:GetPoint(1)) == OrderEarlierRegion.EarlierRegion",
        "the second region anchors to the first",
    );
}

const INHERITED_ORDER_XML: &str = r#"
    <Ui xmlns="http://www.blizzard.com/wow/ui/">
        <Frame name="OrderBaseChildTemplate" virtual="true">
            <Frames>
                <Frame parentKey="BaseChild"/>
            </Frames>
        </Frame>
        <Frame name="OrderDerivedRegionTemplate" inherits="OrderBaseChildTemplate" virtual="true">
            <Layers>
                <Layer>
                    <Texture parentKey="DerivedRegion">
                        <Anchors>
                            <Anchor point="LEFT" relativeKey="$parent.BaseChild"/>
                        </Anchors>
                    </Texture>
                </Layer>
            </Layers>
        </Frame>
        <Frame name="OrderBaseRegionTemplate" virtual="true">
            <Layers>
                <Layer>
                    <Texture parentKey="BaseRegion">
                        <Anchors>
                            <Anchor point="LEFT" relativeKey="$parent.DerivedChild"/>
                        </Anchors>
                    </Texture>
                </Layer>
            </Layers>
        </Frame>
        <Frame name="OrderDerivedChildTemplate" inherits="OrderBaseRegionTemplate" virtual="true">
            <Frames>
                <Frame parentKey="DerivedChild"/>
            </Frames>
        </Frame>
        <Frame name="OrderXmlDerivedRegion" parent="UIParent" inherits="OrderDerivedRegionTemplate"/>
    </Ui>
"#;

#[test]
fn inherited_template_loads_completely_before_the_next_entry() {
    let t = load_test_xml("file-order-inherited", INHERITED_ORDER_XML);
    t.env
        .exec(r#"CreateFrame("Frame", "OrderLuaDerivedRegion", UIParent, "OrderDerivedRegionTemplate")"#)
        .unwrap();

    for name in ["OrderXmlDerivedRegion", "OrderLuaDerivedRegion"] {
        t.assert_lua_true(
            &format!("select(2, {name}.DerivedRegion:GetPoint(1)) == {name}.BaseChild"),
            "the derived region anchors to the base child",
        );
    }

    t.env
        .exec(r#"CreateFrame("Frame", "OrderBaseRegion", UIParent, "OrderDerivedChildTemplate")"#)
        .unwrap();
    t.assert_lua_true(
        "OrderBaseRegion.DerivedChild ~= nil \
         and select(2, OrderBaseRegion.BaseRegion:GetPoint(1)) == OrderBaseRegion",
        "the base region does not see the derived child",
    );
}

#[test]
fn child_on_load_runs_before_later_sections_and_the_parent_on_load() {
    let t = load_test_xml(
        "file-order-on-load",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="OrderOnLoad" parent="UIParent">
                <Frames>
                    <Frame parentKey="Child">
                        <Scripts>
                            <OnLoad>
                                OrderOnLoadTrace = (OrderOnLoadTrace or "")
                                    .. "child:" .. tostring(self:GetParent().Later) .. " "
                            </OnLoad>
                        </Scripts>
                    </Frame>
                </Frames>
                <Layers>
                    <Layer>
                        <Texture parentKey="Later"/>
                    </Layer>
                </Layers>
                <Scripts>
                    <OnLoad>OrderOnLoadTrace = OrderOnLoadTrace .. "parent"</OnLoad>
                </Scripts>
            </Frame>
        </Ui>
        "#,
    );

    t.assert_lua_true(
        r#"OrderOnLoadTrace == "child:nil parent""#,
        "child first, without the later region",
    );
}

#[test]
fn button_texture_slot_follows_the_child_on_load() {
    let t = load_test_xml(
        "file-order-button-slot",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Button name="OrderSlotTemplate" virtual="true">
                <NormalTexture file="Interface\Buttons\UI-Panel-Button-Up"/>
                <Frames>
                    <Frame parentKey="Child">
                        <Scripts>
                            <OnLoad>
                                OrderSlotAtChildLoad = tostring(self:GetParent():GetNormalTexture())
                            </OnLoad>
                        </Scripts>
                    </Frame>
                </Frames>
            </Button>
        </Ui>
        "#,
    );
    t.env
        .exec(r#"CreateFrame("Button", "OrderSlotButton", UIParent, "OrderSlotTemplate")"#)
        .unwrap();

    t.assert_lua_true(
        r#"OrderSlotAtChildLoad == "nil" and OrderSlotButton:GetNormalTexture() ~= nil"#,
        "the slot exists only after the whole load",
    );
}

/// Creation place of a named region field, as the draw sort reads it.
fn region_order(t: &TestCtx, expr: &str) -> u64 {
    let region: Val = t.env.eval(&format!("return {expr}")).unwrap();
    let id = crate::lua_api::methods::extract_frame_id(t.env.rilua_mut().state_mut(), region)
        .expect("region id");
    let state = t.env.state().borrow();
    state.widgets.get(id).expect("region").region_order
}

const SLOT_ORDER_XML: &str = r#"
    <Ui xmlns="http://www.blizzard.com/wow/ui/">
        <Button name="OrderSlotBaseTemplate" virtual="true">
            <Layers>
                <Layer><Texture parentKey="SameNode"/></Layer>
            </Layers>
            <NormalTexture file="Interface\Buttons\UI-Panel-Button-Up"/>
            <ButtonText parentKey="Text"/>
        </Button>
        <Button name="OrderSlotDerivedTemplate" inherits="OrderSlotBaseTemplate" virtual="true">
            <Layers>
                <Layer>
                    <Texture parentKey="Derived">
                        <Anchors>
                            <Anchor point="LEFT" relativeKey="$parent.Text"/>
                        </Anchors>
                    </Texture>
                </Layer>
            </Layers>
        </Button>
    </Ui>
"#;

#[test]
fn base_slot_and_button_text_load_before_the_derived_regions() {
    let t = load_test_xml("file-order-slot-order", SLOT_ORDER_XML);
    t.env
        .exec(r#"CreateFrame("Button", "OrderSlotDraw", UIParent, "OrderSlotDerivedTemplate")"#)
        .unwrap();

    let slot = region_order(&t, "OrderSlotDraw:GetNormalTexture()");
    assert!(
        slot < region_order(&t, "OrderSlotDraw.SameNode"),
        "region above its slot"
    );
    assert!(
        slot < region_order(&t, "OrderSlotDraw.Derived"),
        "base slot below derived art"
    );
    t.assert_lua_true(
        "select(2, OrderSlotDraw.Derived:GetPoint(1)) == OrderSlotDraw.Text",
        "the derived region anchors to the button text",
    );
}

/// The slot order of `ClassTrainerSkillButtonTemplate` on the Classic clients.
#[test]
fn button_text_anchors_to_an_earlier_named_slot() {
    let t = load_test_xml(
        "file-order-named-slot",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Button name="OrderNamedSlotTemplate" virtual="true">
                <HighlightTexture name="$parentHighlight" file="Interface\Buttons\UI-PlusButton-Hilight"/>
                <ButtonText name="$parentText" parentKey="text">
                    <Anchors>
                        <Anchor point="LEFT" relativeTo="$parentHighlight" relativePoint="RIGHT"/>
                    </Anchors>
                </ButtonText>
            </Button>
            <Button name="OrderNamedSlotXml" parent="UIParent" inherits="OrderNamedSlotTemplate"/>
        </Ui>
        "#,
    );
    t.env
        .exec(r#"CreateFrame("Button", "OrderNamedSlotLua", UIParent, "OrderNamedSlotTemplate")"#)
        .unwrap();

    for button in ["OrderNamedSlotXml", "OrderNamedSlotLua"] {
        t.assert_lua_true(
            &format!("select(2, {button}.text:GetPoint(1)) == {button}:GetHighlightTexture()"),
            "the text anchors to the slot, not to the button",
        );
    }
}

#[test]
fn tagged_mixin_field_does_not_taint_the_rest_of_a_secure_load() {
    let t = load_test_xml(
        "file-order-mixin-taint",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Script>
                OrderTaintedMixin = {}
                local function addon() OrderTaintedMixin.Ping = function() end end
                debug.setobjecttaint(addon, 'OrderAddon')
                addon()
            </Script>
            <Frame name="OrderTaintHost" parent="UIParent">
                <Frames>
                    <Frame parentKey="Leaf" mixin="OrderTaintedMixin"/>
                </Frames>
            </Frame>
            <Script>OrderAfterMixin = 1</Script>
        </Ui>
        "#,
    );

    t.assert_lua_true(
        "not issecurevariable(OrderTaintHost.Leaf, 'Ping')",
        "the field keeps the addon tag",
    );
    t.assert_lua_true(
        "issecurevariable('OrderAfterMixin')",
        "the later chunk of the load stays secure",
    );
}
