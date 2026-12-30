//! Generated chunks hold no value that changes between two starts, so the
//! bytecode cache serves the same XML again after a change of the load order.

use super::*;
use crate::loader::bytecode_cache::with_cached_bytecode;
use crate::loader::chunk_cache::record_chunk_keys;

/// One frame for each kind of XML element that makes a generated chunk.
const FRAMES: &str = r#"
    <Script>ChunkKeyMixin = { value = 1 }</Script>
    <Font name="ChunkKeyFont" font="Fonts\FRIZQT__.TTF" height="12"/>
    <Button name="ChunkKeyButtonTemplate" virtual="true" text="Template">
        <ButtonText parentKey="Label" inherits="ChunkKeyFont"/>
        <NormalTexture file="Interface\Buttons\WHITE8X8"/>
        <PushedTexture parentKey="Pushed" atlas="RedButton-Exit"/>
        <NormalFont style="ChunkKeyFont"/>
    </Button>
    <Frame name="ChunkKeyOwner" parent="UIParent" mixin="ChunkKeyMixin">
        <KeyValues><KeyValue key="numButtons" value="2" type="number"/></KeyValues>
        <Layers><Layer level="ARTWORK">
            <Texture parentKey="Ink">
                <Color r="1" g="0" b="0"/>
                <Animations><AnimationGroup parentKey="Pulse">
                    <Alpha fromAlpha="0" toAlpha="1" duration="1"/>
                </AnimationGroup></Animations>
            </Texture>
        </Layer></Layers>
        <Animations><AnimationGroup parentKey="Fade">
            <Alpha fromAlpha="0" toAlpha="1" duration="1"/>
        </AnimationGroup></Animations>
        <Frames>
            <Button parentKey="Plain" text="Own">
                <ButtonText parentKey="Label" inherits="ChunkKeyFont"/>
                <NormalTexture file="Interface\Buttons\WHITE8X8"/>
                <HighlightFont style="ChunkKeyFont"/>
            </Button>
            <Button parentKey="Templated" inherits="ChunkKeyButtonTemplate"/>
            <Frame parentKey="Keyed" parentArray="Rows" mixin="ChunkKeyMixin">
                <KeyValues><KeyValue key="kind" value="row"/></KeyValues>
            </Frame>
            <StatusBar parentKey="Bar">
                <BarTexture file="Interface\Buttons\WHITE8X8"/>
                <BarColor r="0" g="1" b="0"/>
            </StatusBar>
            <Slider parentKey="Slide">
                <ThumbTexture file="Interface\Buttons\WHITE8X8"/>
            </Slider>
            <ColorSelect parentKey="Wheel"><ColorWheelTexture/></ColorSelect>
            <EditBox parentKey="Edit" autoFocus="false">
                <FontString inherits="ChunkKeyFont"/>
            </EditBox>
            <SimpleHTML parentKey="Html"><FontString inherits="ChunkKeyFont"/></SimpleHTML>
        </Frames>
    </Frame>
"#;

/// Load [`FRAMES`] after `earlier` other frames.
fn load_after(earlier: usize) -> TestCtx {
    let other = r#"<Frame parent="UIParent" name="ChunkKeyEarlier"/>"#.repeat(earlier);
    load_test_xml(
        &format!("test-chunk-keys-{earlier}"),
        &format!("<Ui>{other}{FRAMES}</Ui>"),
    )
}

fn owner_id(t: &TestCtx) -> u64 {
    let owner: Val = t.env.eval("return ChunkKeyOwner").unwrap();
    crate::lua_api::methods::extract_frame_id(t.env.rilua_mut().state_mut(), owner)
        .expect("frame id")
}

#[test]
fn same_xml_at_other_frame_ids_uses_the_same_cached_chunks() {
    // The first load in a process also fills the template registry.
    drop(load_after(1));
    let (mut first_id, mut second_id) = (0, 0);
    let first = record_chunk_keys(|| first_id = owner_id(&load_after(1)));
    assert!(!first.is_empty());
    for key in &first {
        assert!(with_cached_bytecode(*key, |_| ()).is_some(), "{key:016x}");
    }
    let second = record_chunk_keys(|| second_id = owner_id(&load_after(9)));

    assert_ne!(first_id, second_id);
    assert_eq!(first, second);
}

#[test]
fn chunks_with_bound_frames_apply_to_their_own_frame() {
    let t = load_after(3);
    for (expression, message) in [
        ("ChunkKeyOwner.Plain:GetText() == 'Own'", "button text"),
        (
            "ChunkKeyOwner.Templated:GetText() == 'Template'",
            "template text",
        ),
        (
            "ChunkKeyOwner.Plain:GetNormalTexture():GetParent() == ChunkKeyOwner.Plain",
            "texture",
        ),
        ("ChunkKeyOwner.Keyed.kind == 'row'", "key value"),
        (
            "ChunkKeyOwner.Rows[1] == ChunkKeyOwner.Keyed",
            "parent array",
        ),
        ("ChunkKeyOwner.Keyed:GetParent() == ChunkKeyOwner", "parent"),
        (
            "ChunkKeyOwner.Bar:GetStatusBarTexture():GetParent() == ChunkKeyOwner.Bar",
            "bar",
        ),
        (
            "ChunkKeyOwner.Slide:GetThumbTexture():GetParent() == ChunkKeyOwner.Slide",
            "thumb",
        ),
        (
            "type(ChunkKeyOwner.actionButtons) == 'table'",
            "action buttons",
        ),
        (
            "ChunkKeyOwner.Fade:GetParent() == ChunkKeyOwner",
            "frame animation",
        ),
        (
            "ChunkKeyOwner.Ink.Pulse:GetParent() == ChunkKeyOwner.Ink",
            "texture animation",
        ),
    ] {
        t.assert_lua_true(expression, message);
    }
}
