use super::load_test_xml;

const FADE_STOPS_XML: &str = r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="GradientTextureHost">
                <Layers>
                    <Layer level="BORDER">
                        <Texture name="$parentGradient" parentKey="gradient">
                            <Size x="100" y="40"/>
                            <Color r="0.306" g="0.133" b="0.031"/>
                            <Gradient orientation="VERTICAL">
                                <MaxColor r="1" g="1" b="1" a="0.8"/>
                                <MinColor r="1" g="1" b="1" a="0.0"/>
                            </Gradient>
                        </Texture>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#;

#[test]
fn test_xml_texture_gradient_sets_fade_stops() {
    let t = load_test_xml("xml-texture-gradient-sets-fade-stops", FADE_STOPS_XML);
    let state = t.env.state().borrow();
    let gradient_id = state
        .widgets
        .get_id_by_name("GradientTextureHostGradient")
        .expect("gradient texture should exist");
    let gradient_frame = state.widgets.get(gradient_id).unwrap();
    let gradient = gradient_frame
        .gradient
        .expect("XML Gradient should be applied to the texture");

    assert!(gradient.vertical, "orientation should be vertical");
    assert_eq!(gradient.min_color.a, 0.0);
    assert_eq!(
        gradient.max_color.a,
        crate::widget::texture_alpha_from_byte(204)
    );
}

#[test]
fn test_anonymous_layer_relative_to_uses_substituted_parent_name() {
    let t = load_test_xml(
        "anonymous-layer-relative-to-substituted-parent",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="AnonymousLayerAnchorHost">
                <Frames>
                    <Frame setAllPoints="true">
                        <Layers>
                            <Layer level="OVERLAY">
                                <Texture name="$parentBLCorner">
                                    <Size x="64" y="64"/>
                                    <Anchors>
                                        <Anchor point="BOTTOMLEFT" x="3" y="3"/>
                                    </Anchors>
                                </Texture>
                                <Texture name="$parentBottomLine">
                                    <Size x="80" y="43"/>
                                    <Anchors>
                                        <Anchor point="BOTTOMLEFT" relativeTo="$parentBLCorner" relativePoint="BOTTOMRIGHT" x="0" y="0"/>
                                    </Anchors>
                                </Texture>
                            </Layer>
                        </Layers>
                    </Frame>
                </Frames>
            </Frame>
        </Ui>
        "#,
    );

    t.env
        .exec(
            r#"
            assert(AnonymousLayerAnchorHostBLCorner ~= nil, "expected substituted corner global")
            assert(AnonymousLayerAnchorHostBottomLine ~= nil, "expected substituted bottom line global")
            local point, relativeTo, relativePoint, x, y = AnonymousLayerAnchorHostBottomLine:GetPoint(1)
            assert(point == "BOTTOMLEFT", "point=" .. tostring(point))
            assert(relativeTo == AnonymousLayerAnchorHostBLCorner, "bottom line should anchor to substituted corner texture")
            assert(relativePoint == "BOTTOMRIGHT", "relativePoint=" .. tostring(relativePoint))
            assert(x == 0, "x=" .. tostring(x))
            assert(y == 0, "y=" .. tostring(y))
        "#,
        )
        .unwrap();
}

#[test]
fn test_parent_anchor_skips_unnamed_xml_frames() {
    // Mists `Blizzard_InspectUI/Mists/InspectTalentFrame.xml:185-219`.
    let t = load_test_xml(
        "parent-anchor-skips-unnamed-xml-frames",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="UnnamedRowsHost">
                <Frames>
                    <Frame parentKey="Rows">
                        <Frames>
                            <Frame name="$parentRow1"/>
                            <Frame name="$parentRow2">
                                <Anchors>
                                    <Anchor point="TOPLEFT" relativeTo="$parentRow1" relativePoint="BOTTOMLEFT"/>
                                </Anchors>
                            </Frame>
                        </Frames>
                    </Frame>
                </Frames>
            </Frame>
        </Ui>
        "#,
    );

    t.env
        .exec(
            r#"
            assert(UnnamedRowsHostRow2:GetNumPoints() == 1, "row 2 has no anchor")
            local _, relativeTo = UnnamedRowsHostRow2:GetPoint(1)
            assert(relativeTo == UnnamedRowsHostRow1, "row 2 must anchor to row 1")
        "#,
        )
        .unwrap();
}

/// The names of Mists `Classic/UnitPowerBarAlt.xml:98-152` below the unnamed
/// `PowerBarAlt` of `Classic/PartyFrameTemplates.xml:97`.
#[test]
fn test_parent_anchor_finds_siblings_below_an_unnamed_template_owner() {
    let t = load_test_xml(
        "parent-anchor-unnamed-template-owner",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="DigitCounterTemplate" virtual="true">
                <Frames>
                    <Frame name="$parentDigit1" parentKey="digit1"/>
                    <Frame name="$parentDigit2" parentKey="digit2">
                        <Anchors>
                            <Anchor point="RIGHT" relativeTo="$parentDigit1" relativePoint="LEFT"/>
                        </Anchors>
                    </Frame>
                </Frames>
            </Frame>
            <Frame name="DigitBarTemplate" virtual="true">
                <Frames>
                    <Frame name="$parentCounterBar" parentKey="counterBar" inherits="DigitCounterTemplate"/>
                </Frames>
            </Frame>
            <Frame name="DigitMemberTemplate" virtual="true">
                <Frames>
                    <Frame parentKey="bar" inherits="DigitBarTemplate"/>
                </Frames>
            </Frame>
            <Frame name="DigitMemberXml" inherits="DigitMemberTemplate"/>
            <Frame name="DigitHostXml">
                <Frames>
                    <Frame parentKey="bar" inherits="DigitBarTemplate"/>
                </Frames>
            </Frame>
        </Ui>
        "#,
    );

    t.env
        .exec(
            r#"
            local function check(label, bar)
                assert(bar.counterBar.digit2:GetNumPoints() == 1, label .. ": no anchor")
                local _, relativeTo = bar.counterBar.digit2:GetPoint(1)
                assert(relativeTo == bar.counterBar.digit1, label .. ": wrong target")
            end
            check("template child", DigitMemberXml.bar)
            check("inline child", DigitHostXml.bar)
            check("Lua, named", CreateFrame("Frame", "DigitBarLua", UIParent, "DigitBarTemplate"))
            check("Lua, member", CreateFrame("Frame", "DigitMemberLua", UIParent, "DigitMemberTemplate").bar)
            check("Lua, unnamed", CreateFrame("Frame", nil, UIParent, "DigitMemberTemplate").bar)
        "#,
        )
        .unwrap();
}

#[test]
fn test_template_child_frame_anchors_to_inline_layer_region() {
    // `Blizzard_UIPanels_Game/Cata/PVPFrame.xml:200-250` (RewardsInfo/WinReward).
    let t = load_test_xml(
        "template-child-frame-anchors-to-inline-layer-region",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="RewardsHostTemplate" virtual="true">
                <Frames>
                    <Frame name="$parentInfo">
                        <Layers>
                            <Layer level="ARTWORK">
                                <FontString name="$parentLabel" parentKey="label"/>
                            </Layer>
                        </Layers>
                        <Frames>
                            <Frame name="$parentWin">
                                <Anchors>
                                    <Anchor point="TOPLEFT" relativeTo="$parentLabel" relativePoint="BOTTOMLEFT"/>
                                </Anchors>
                            </Frame>
                        </Frames>
                    </Frame>
                </Frames>
            </Frame>
            <Frame name="RewardsHost" inherits="RewardsHostTemplate"/>
        </Ui>
        "#,
    );

    t.env
        .exec(
            r#"
            assert(RewardsHostInfoWin:GetNumPoints() == 1, "win frame has no anchor")
            local _, relativeTo = RewardsHostInfoWin:GetPoint(1)
            assert(relativeTo == RewardsHostInfoLabel, "win frame must anchor to the label")
        "#,
        )
        .unwrap();
}
