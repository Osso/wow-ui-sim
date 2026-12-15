//! Anonymous XML texture/fontstring regions keep synthetic names unpublished.

use wow_ui_sim::loader::{LoadTiming, create_frame_from_xml};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::xml::{XmlElement, clear_templates, parse_xml};

fn suppressed_profiles() -> bool {
    matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Retail
            | wow_ui_sim::client_profile::ClientProfile::WowForever
    )
}

fn create_frame(env: &WowLuaEnv, xml: &str) {
    let ui = parse_xml(xml).unwrap();
    match &ui.elements[0] {
        XmlElement::Frame(f) | XmlElement::Button(f) => {
            create_frame_from_xml(
                &env.loader_env(),
                f,
                "Frame",
                None,
                None,
                None,
                &mut LoadTiming::default(),
            )
            .unwrap();
        }
        _ => panic!("Expected frame-like element"),
    }
}

fn anon_globals_snapshot(env: &WowLuaEnv) -> String {
    env.eval(
        r#"local out = {}
for name in pairs(_G) do
    if type(name) == "string" and (name:match("^__tex_%d+$") or name:match("^__fs_%d+$")) then
        table.insert(out, name)
    end
end
table.sort(out)
return table.concat(out, ",")"#,
    )
    .unwrap()
}

#[test]
fn anonymous_texture_and_fontstring_are_not_published() {
    if !suppressed_profiles() {
        return;
    }
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    create_frame(
        &env,
        r#"<Ui><Frame name="AnonRegionFrame" parent="UIParent">
            <Layers>
                <Layer level="ARTWORK">
                    <Texture hidden="true"/>
                    <FontString text="Hello"/>
                </Layer>
            </Layers>
        </Frame></Ui>"#,
    );
    let leaked: String = anon_globals_snapshot(&env);
    assert_eq!(leaked, "", "anonymous synthetic names leaked to _G: {leaked}");
    let regions: i32 = env
        .eval("return select('#', AnonRegionFrame:GetRegions())")
        .unwrap();
    assert_eq!(regions, 2);
}

#[test]
fn explicit_lookalike_names_stay_published() {
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    create_frame(
        &env,
        r#"<Ui><Frame name="ExplicitRegionFrame" parent="UIParent">
            <Layers>
                <Layer level="ARTWORK">
                    <Texture name="$parent.__tex_42" hidden="true"/>
                    <FontString name="$parent.__fs_7" text="Hi"/>
                </Layer>
            </Layers>
        </Frame></Ui>"#,
    );
    let visible: bool = env
        .eval("return ExplicitRegionFrame.__tex_42 ~= nil and ExplicitRegionFrame.__fs_7 ~= nil")
        .unwrap();
    assert!(visible, "explicit lookalike names must remain published");
}

#[test]
fn anonymous_parent_key_array_and_text_still_attach() {
    if !suppressed_profiles() {
        return;
    }
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    create_frame(
        &env,
        r#"<Ui><Frame name="AnonAttachFrame" parent="UIParent">
            <Layers>
                <Layer level="ARTWORK">
                    <Texture parentKey="Bg"/>
                    <FontString parentKey="Label" text="Caption"/>
                    <Texture parentArray="Pieces"/>
                </Layer>
            </Layers>
        </Frame></Ui>"#,
    );
    let ok: bool = env
        .eval(
            "return AnonAttachFrame.Bg ~= nil and AnonAttachFrame.Label ~= nil \
             and AnonAttachFrame.Label:GetText() == 'Caption' \
             and type(AnonAttachFrame.Pieces) == 'table' and #AnonAttachFrame.Pieces == 1",
        )
        .unwrap();
    assert!(ok, "parentKey/parentArray/text attachment broke for anonymous regions");
    let leaked: String = anon_globals_snapshot(&env);
    assert_eq!(leaked, "", "attached anonymous regions leaked to _G: {leaked}");
}

#[test]
fn anonymous_texture_animation_attaches_to_parent_key_target() {
    if !suppressed_profiles() {
        return;
    }
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    create_frame(
        &env,
        r#"<Ui><Frame name="AnonAnimFrame" parent="UIParent">
            <Layers>
                <Layer level="ARTWORK">
                    <Texture parentKey="Flash">
                        <Animations>
                            <AnimationGroup parentKey="Pulse">
                                <Scale fromScale="1,1" toScale="2,2"/>
                            </AnimationGroup>
                        </Animations>
                    </Texture>
                </Layer>
            </Layers>
        </Frame></Ui>"#,
    );
    let ok: bool = env
        .eval("return AnonAnimFrame.Flash ~= nil and select('#', AnonAnimFrame.Flash:GetAnimationGroups()) == 1")
        .unwrap();
    assert!(ok, "animation group did not attach to the anonymous texture");
    let leaked: String = anon_globals_snapshot(&env);
    assert_eq!(leaked, "", "animated anonymous texture leaked to _G: {leaked}");
}

#[test]
fn anonymous_named_parent_anchor_sibling_still_resolves() {
    if !suppressed_profiles() {
        return;
    }
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    create_frame(
        &env,
        r#"<Ui><Frame name="AnonAnchorFrame" parent="UIParent">
            <Layers>
                <Layer level="ARTWORK">
                    <Texture parentKey="Bg">
                        <Anchors>
                            <Anchor point="CENTER"/>
                        </Anchors>
                    </Texture>
                    <Texture hidden="true">
                        <Anchors>
                            <Anchor point="CENTER" relativeKey="$parent.Bg"/>
                        </Anchors>
                    </Texture>
                </Layer>
            </Layers>
        </Frame></Ui>"#,
    );
    let regions: i32 = env
        .eval("return select('#', AnonAnchorFrame:GetRegions())")
        .unwrap();
    assert_eq!(regions, 2, "sibling-key anchor target missing");
    let leaked: String = anon_globals_snapshot(&env);
    assert_eq!(leaked, "", "anchored anonymous regions leaked to _G: {leaked}");
}
