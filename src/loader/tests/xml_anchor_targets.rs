//! An XML anchor finds its target once, when the loader processes it.
//! See docs/specs/xml-load-order.md.

use super::*;

/// Load `xml` and return the anchor warnings that wait for delivery.
fn load_with_anchor_warnings(dir_suffix: &str, xml: &str) -> (TestCtx, Vec<String>) {
    let t = load_test_xml(dir_suffix, xml);
    let warnings = anchor_warnings(&t);
    (t, warnings)
}

fn anchor_warnings(t: &TestCtx) -> Vec<String> {
    let state = t.env.state().borrow();
    let is_anchor = |message: &&String| message.contains("Couldn't find relative");
    state
        .pending_warnings
        .iter()
        .filter(is_anchor)
        .cloned()
        .collect()
}

const PARTIAL_KEY_XML: &str = r#"
    <Ui xmlns="http://www.blizzard.com/wow/ui/">
        <Frame name="TargetPartialTemplate" virtual="true">
            <Frames>
                <Frame parentKey="Box"/>
                <Frame parentKey="ByFrame">
                    <Anchors>
                        <Anchor point="LEFT" relativeKey="$parent.Box.Late" x="3" y="4"/>
                    </Anchors>
                </Frame>
            </Frames>
            <Layers>
                <Layer>
                    <Texture parentKey="ByRegion">
                        <Anchors>
                            <Anchor point="LEFT" relativeKey="$parent.Box.Late" x="3" y="4"/>
                        </Anchors>
                    </Texture>
                </Layer>
            </Layers>
        </Frame>
        <Frame name="TargetPartialXml" parent="UIParent" inherits="TargetPartialTemplate"/>
    </Ui>
"#;

#[test]
fn missing_key_part_keeps_the_last_resolved_object() {
    let (t, _) = load_with_anchor_warnings("anchor-target-partial-key", PARTIAL_KEY_XML);
    t.env
        .exec(
            r#"
            CreateFrame("Frame", "TargetPartialLua", UIParent, "TargetPartialTemplate")
            for _, owner in ipairs({ TargetPartialXml, TargetPartialLua }) do
                owner.Box.Late = CreateFrame("Frame", nil, owner.Box)
            end
            "#,
        )
        .unwrap();
    t.env.state().borrow_mut().widgets.rebuild_anchor_index();

    assert_eq!(anchor_warnings(&t), Vec::<String>::new());
    for owner in ["TargetPartialXml", "TargetPartialLua"] {
        for object in ["ByFrame", "ByRegion"] {
            t.assert_lua_true(
                &format!(
                    "(function() local _, target, _, x, y = {owner}.{object}:GetPoint(1) \
                     return target == {owner}.Box and x == 3 and y == 4 end)()"
                ),
                "the anchor stays on the last object that resolved",
            );
        }
    }
}

#[test]
fn relative_key_without_any_object_drops_the_anchor() {
    let (t, warnings) = load_with_anchor_warnings(
        "anchor-target-no-object",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="TargetNoObject">
                <Anchors><Anchor point="LEFT" relativeKey="$parent.Missing"/></Anchors>
            </Frame>
        </Ui>
        "#,
    );

    assert_eq!(
        warnings,
        ["TargetNoObject: Couldn't find relative key: $parent.Missing"]
    );
    t.assert_lua_true("TargetNoObject:GetNumPoints() == 0", "no anchor is left");
}

const MISSING_NAME_XML: &str = r#"
    <Ui xmlns="http://www.blizzard.com/wow/ui/">
        <Frame name="TargetMissingName" parent="UIParent">
            <Layers>
                <Layer>
                    <Texture name="$parentRegion">
                        <Anchors>
                            <Anchor point="LEFT" relativeTo="$parentLate"/>
                            <Anchor point="RIGHT" relativeTo="$parent"/>
                        </Anchors>
                    </Texture>
                    <Texture parentKey="Unnamed">
                        <Anchors><Anchor point="LEFT" relativeTo="TargetNowhere"/></Anchors>
                    </Texture>
                </Layer>
            </Layers>
            <Frames>
                <Frame name="$parentChild">
                    <Anchors><Anchor point="LEFT" relativeTo="$parentLate"/></Anchors>
                </Frame>
                <Frame name="$parentLate"/>
                <Frame name="$parentAfter">
                    <Anchors><Anchor point="LEFT" relativeTo="$parentLate"/></Anchors>
                </Frame>
            </Frames>
        </Frame>
    </Ui>
"#;

#[test]
fn unknown_relative_frame_drops_the_anchor_without_a_retry() {
    let (t, warnings) = load_with_anchor_warnings("anchor-target-missing-name", MISSING_NAME_XML);
    t.env.state().borrow_mut().widgets.rebuild_anchor_index();

    assert_eq!(
        warnings,
        [
            "TargetMissingNameRegion: Couldn't find relative frame: $parentLate",
            "Unknown: Couldn't find relative frame: TargetNowhere",
            "TargetMissingNameChild: Couldn't find relative frame: $parentLate",
        ]
    );
    t.assert_lua_true(
        "TargetMissingNameRegion:GetNumPoints() == 1 \
         and TargetMissingNameRegion:GetPoint(1) == 'RIGHT' \
         and TargetMissingName.Unnamed:GetNumPoints() == 0 \
         and TargetMissingNameChild:GetNumPoints() == 0",
        "only the anchors with a target stay",
    );
    t.assert_lua_true(
        "select(2, TargetMissingNameAfter:GetPoint(1)) == TargetMissingNameLate",
        "a name that exists still resolves",
    );
}

#[test]
fn button_texture_with_an_unknown_target_has_no_anchor() {
    let (t, warnings) = load_with_anchor_warnings(
        "anchor-target-button-texture",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Button name="TargetButton" parent="UIParent">
                <NormalTexture name="$parentNormal" file="Interface\Buttons\UI-Panel-Button-Up">
                    <Anchors><Anchor point="LEFT" relativeTo="TargetNowhere"/></Anchors>
                </NormalTexture>
            </Button>
        </Ui>
        "#,
    );

    assert!(!warnings.is_empty(), "the dropped anchor warns");
    assert!(
        warnings
            .iter()
            .all(|message| message.ends_with("Couldn't find relative frame: TargetNowhere"))
    );
    t.assert_lua_true(
        "TargetButton:GetNormalTexture():GetNumPoints() == 0",
        "the parent does not replace the target",
    );
}

const TEMPLATE_POINTS_XML: &str = r#"
    <Ui xmlns="http://www.blizzard.com/wow/ui/">
        <Frame name="TargetLostTemplate" virtual="true">
            <Anchors><Anchor point="LEFT" relativeTo="TargetNowhere"/></Anchors>
        </Frame>
        <Frame name="TargetFillTemplate" virtual="true" setAllPoints="true"/>
        <Frame name="TargetFillAnchorTemplate" virtual="true" inherits="TargetFillTemplate">
            <Anchors><Anchor point="CENTER" x="5" y="6"/></Anchors>
        </Frame>
        <Frame name="TargetHostTemplate" virtual="true">
            <Frames>
                <Frame parentKey="Lost" inherits="TargetLostTemplate"/>
                <Frame parentKey="Fill" inherits="TargetFillAnchorTemplate"/>
            </Frames>
        </Frame>
        <Frame name="TargetHostXml" parent="UIParent" inherits="TargetHostTemplate"/>
    </Ui>
"#;

#[test]
fn template_points_of_a_child_are_applied_once() {
    let (t, loaded) =
        load_with_anchor_warnings("anchor-target-template-points", TEMPLATE_POINTS_XML);
    let expected = "Couldn't find relative frame: TargetNowhere";
    assert_eq!(loaded.len(), 1, "{loaded:?}");
    assert!(loaded[0].ends_with(expected), "{loaded:?}");

    t.env
        .exec("TargetHostLua = CreateFrame('Frame', nil, UIParent, 'TargetHostTemplate')")
        .unwrap();
    let created = anchor_warnings(&t);
    assert_eq!(created.len(), 2, "one more for the Lua frame: {created:?}");

    t.assert_lua_true(
        "TargetHostXml.Fill:GetNumPoints() == 3 and TargetHostLua.Fill:GetNumPoints() == 3 \
         and TargetHostLua.Lost:GetNumPoints() == 0",
        "the template anchor stays beside its inherited setAllPoints",
    );
}

const SLOT_AND_FIELD_XML: &str = r#"
    <Ui xmlns="http://www.blizzard.com/wow/ui/">
        <Button name="TargetSlotBase" virtual="true">
            <Size x="80" y="20"/>
            <NormalTexture file="Interface\Buttons\WHITE8X8"/>
        </Button>
        <Button name="TargetSlotTemplate" inherits="TargetSlotBase" virtual="true">
            <Layers>
                <Layer level="ARTWORK">
                    <Texture parentKey="NormalTexture"/>
                </Layer>
                <Layer level="OVERLAY">
                    <Texture parentKey="ByRegion">
                        <Anchors><Anchor point="LEFT" relativeKey="$parent.NormalTexture"/></Anchors>
                    </Texture>
                    <Line parentKey="ByLine">
                        <StartAnchor relativePoint="LEFT" relativeKey="$parent.NormalTexture"/>
                    </Line>
                </Layer>
            </Layers>
            <Frames>
                <Frame parentKey="ByFrame">
                    <Anchors><Anchor point="LEFT" relativeKey="$parent.NormalTexture"/></Anchors>
                </Frame>
            </Frames>
        </Button>
        <Button name="TargetSlotXml" parent="UIParent" inherits="TargetSlotTemplate"/>
    </Ui>
"#;

/// The Lua field names the target, not the button slot with the same name.
#[test]
fn relative_key_reads_the_field_and_not_the_button_slot() {
    let t = load_test_xml("anchor-target-slot-field", SLOT_AND_FIELD_XML);
    t.env
        .exec(
            r#"
            CreateFrame("Button", "TargetSlotLua", UIParent, "TargetSlotTemplate")
            for _, button in ipairs({ TargetSlotXml, TargetSlotLua }) do
                local field, name = button.NormalTexture, button:GetName()
                local slot = button:GetNormalTexture()
                assert(field and slot and field ~= slot, name .. ": two textures")
                for _, key in ipairs({ "ByRegion", "ByFrame" }) do
                    assert(select(2, button[key]:GetPoint(1)) == field, name .. "." .. key)
                end
                assert(select(2, button.ByLine:GetStartPoint()) == field, name .. ".ByLine")
            end
            "#,
        )
        .unwrap();
}
