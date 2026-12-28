//! Wrap modes of XML textures (issue #89): TexCoords outside 0..1, then
//! `hWrapMode`/`vWrapMode`, then `horizTile`/`vertTile`, then CLAMP.

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::widget::WrapMode::{self, *};

const XML: &str = r#"<Ui>
    <Texture name="XmlWrapInherited" virtual="true">
        <TexCoords left="0" right="2" top="0" bottom="1"/>
    </Texture>
    <Frame name="XmlWrapFrame" parent="UIParent">
        <Size x="32" y="32"/>
        <Layers>
            <Layer level="ARTWORK">
                <Texture name="XmlWrapStated" file="Interface\Buttons\WHITE8X8" hWrapMode="MIRROR"/>
                <Texture name="XmlWrapCoords" file="Interface\Buttons\WHITE8X8" hWrapMode="CLAMPTOBLACK">
                    <TexCoords left="0" right="1" top="-1" bottom="1"/>
                </Texture>
                <Texture name="XmlWrapTiled" file="Interface\Buttons\WHITE8X8" vertTile="true"/>
                <Texture name="XmlWrapTiledH" file="Interface\Buttons\WHITE8X8" horizTile="true"/>
                <Texture name="XmlWrapClampedH" file="Interface\Buttons\WHITE8X8" horizTile="true" hWrapMode="CLAMP"/>
                <Texture name="XmlWrapUnknownV" file="Interface\Buttons\WHITE8X8" vertTile="true" vWrapMode="NOTAMODE"/>
                <Texture name="XmlWrapAtlas" atlas="ui-hud-cooldownmanager-bar" vWrapMode="MIRROR"/>
                <Texture name="XmlWrapOwnFile" inherits="XmlWrapInherited" file="Interface\Buttons\WHITE8X8"/>
                <MaskTexture name="XmlWrapSourceless" hWrapMode="CLAMPTOBLACKADDITIVE"/>
            </Layer>
        </Layers>
    </Frame>
    <Button name="XmlWrapButton" parent="UIParent">
        <Size x="32" y="32"/>
        <NormalTexture name="XmlWrapNormal" file="Interface\Buttons\WHITE8X8" hWrapMode="REPEAT"/>
    </Button>
</Ui>"#;

fn load() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let toc = dir.path().join("XmlWrap.toc");
    std::fs::write(&toc, "## Title: XmlWrap\nXmlWrap.xml\n").unwrap();
    std::fs::write(dir.path().join("XmlWrap.xml"), XML).unwrap();
    load_addon(&env.loader_env(), &toc).expect("addon loads");
    env
}

fn modes(env: &WowLuaEnv, name: &str) -> [WrapMode; 2] {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(name).expect(name);
    state.widgets.get(id).unwrap().wrap_modes
}

fn normal_texture_modes(env: &WowLuaEnv, button: &str) -> [WrapMode; 2] {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(button).expect(button);
    let texture = state.widgets.get(id).unwrap().children_keys["NormalTexture"];
    state.widgets.get(texture).unwrap().wrap_modes
}

fn tile_flags(env: &WowLuaEnv, name: &str) -> [bool; 2] {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(name).expect(name);
    let frame = state.widgets.get(id).unwrap();
    [frame.horiz_tile, frame.vert_tile]
}

#[test]
fn xml_textures_take_their_wrap_modes() {
    let env = load();
    for (name, expected) in [
        ("XmlWrapStated", [Mirror, Clamp]),
        ("XmlWrapCoords", [ClampToBlack, Repeat]),
        ("XmlWrapTiled", [Clamp, Repeat]),
        ("XmlWrapAtlas", [Clamp, Mirror]),
        ("XmlWrapOwnFile", [Repeat, Clamp]),
        ("XmlWrapSourceless", [ClampToBlackAdditive, Clamp]),
    ] {
        assert_eq!(modes(&env, name), expected, "{name}");
    }
    assert_eq!(normal_texture_modes(&env, "XmlWrapButton"), [Repeat, Clamp]);
}

/// `horizTile`/`vertTile` tile only where the wrap mode of the axis is REPEAT.
#[test]
fn a_stated_wrap_mode_wins_over_the_tile_attribute() {
    let env = load();
    for (name, wraps, tiles) in [
        ("XmlWrapTiledH", [Repeat, Clamp], [true, false]),
        ("XmlWrapTiled", [Clamp, Repeat], [false, true]),
        ("XmlWrapClampedH", [Clamp, Clamp], [false, false]),
        ("XmlWrapUnknownV", [Clamp, Clamp], [false, false]),
    ] {
        assert_eq!(modes(&env, name), wraps, "{name}");
        assert_eq!(tile_flags(&env, name), tiles, "{name}");
    }
}
