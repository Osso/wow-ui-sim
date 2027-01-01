//! EditBox and MessageFrame attributes of the stock XML files.

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn xml_history_capacity_of_a_template_and_a_nonpositive_instance() {
    let env = WowLuaEnv::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("History.xml"), r#"<Ui>
        <EditBox name="B6HistoryTemplate" virtual="true" historyLines="4"><Scripts><OnLoad>self.capacityAtLoad=self:GetHistoryLines()</OnLoad></Scripts></EditBox>
        <EditBox name="B6HistoryPositive" inherits="B6HistoryTemplate"/>
        <EditBox name="B6HistoryZero" inherits="B6HistoryTemplate" historyLines="0"/>
        <EditBox name="B6HistoryNegative" inherits="B6HistoryTemplate" historyLines="-3"/>
    </Ui>"#).unwrap();
    let toc = dir.path().join("History.toc");
    std::fs::write(&toc, "## Title: History attributes\nHistory.xml\n").unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "SETUP: {:?}", loaded.warnings);
    let after_nonpositive = if cfg!(feature = "client-wrath") { 0 } else { 4 };
    env.exec(&format!(
        r#"
        for name, lines in pairs({{
            B6HistoryPositive = 4, B6HistoryZero = {after_nonpositive}, B6HistoryNegative = {after_nonpositive},
        }}) do
            assert(_G[name]:GetHistoryLines() == lines and _G[name].capacityAtLoad == lines, name)
        end
    "#
    ))
    .unwrap();
}

#[test]
fn xml_ignore_arrows_false_clears_the_flag_of_the_template() {
    let env = WowLuaEnv::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("Arrows.xml"),
        r#"<Ui>
        <EditBox name="ArrowsTemplate" virtual="true" ignoreArrows="true"/>
        <EditBox name="ArrowsDefault"/>
        <EditBox name="ArrowsInherited" inherits="ArrowsTemplate"/>
        <EditBox name="ArrowsCleared" inherits="ArrowsTemplate" ignoreArrows="false"/>
    </Ui>"#,
    )
    .unwrap();
    let toc = dir.path().join("Arrows.toc");
    std::fs::write(&toc, "## Title: Arrow attributes\nArrows.xml\n").unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "SETUP: {:?}", loaded.warnings);
    env.exec(
        r#"
        assert(ArrowsDefault:GetHistoryLines() == 0 and not ArrowsDefault:GetAltArrowKeyMode())
        assert(ArrowsInherited:GetAltArrowKeyMode())
        assert(not ArrowsCleared:GetAltArrowKeyMode())
    "#,
    )
    .unwrap();
}

/// `FriendsFrame.xml` or `WhoList.xml`: `historyLines="32"`. `ChatFrameEditBox.xml` (Wrath:
/// `ChatFrame.xml`): `historyLines="32" ignoreArrows="true"`. `UIErrorsFrame.xml`: the lifetime
/// and the insert mode of the messages.
#[test]
fn stock_xml_attributes_reach_the_who_box_the_chat_box_and_the_error_frame() {
    let env = crate::common::panel_fixtures::setup_env();
    if !cfg!(feature = "client-wrath") {
        use crate::common::blizzard_addon_harness as harness;
        let ui = harness::blizzard_ui_dir();
        let who_list = if cfg!(feature = "client-wowforever") {
            "Blizzard_GroupFinder_VanillaStyle"
        } else {
            "Blizzard_FriendsFrame"
        };
        harness::load_blizzard_addon_closure_into_env(&env, &ui, &[who_list], &[]);
    }
    env.exec(
        r#"
        assert(WhoFrameEditBox:GetHistoryLines() == 32, 'who box: ' .. WhoFrameEditBox:GetHistoryLines())
        assert(not WhoFrameEditBox:GetAltArrowKeyMode(), 'who box takes plain arrows')
        assert(ChatFrame1EditBox:GetHistoryLines() == 32, 'chat box: ' .. ChatFrame1EditBox:GetHistoryLines())
        assert(ChatFrame1EditBox:GetAltArrowKeyMode(), 'chat box needs Alt for the arrows')
    "#,
    )
    .unwrap();
    let (visible, fade, mode): (f64, f64, String) = env
        .eval("return UIErrorsFrame:GetTimeVisible(), UIErrorsFrame:GetFadeDuration(), UIErrorsFrame:GetInsertMode()")
        .unwrap();
    let expected = if cfg!(feature = "client-wrath") {
        (5.0, 3.0)
    } else {
        (2.0, 0.5)
    };
    assert_eq!(((visible, fade), mode.as_str()), (expected, "TOP"));
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn message_frame_xml_fading_attributes_are_inherited_and_replaced() {
    let env = WowLuaEnv::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("Fade.xml"),
        r#"<Ui>
        <MessageFrame name="FadeTemplate" virtual="true" fade="false" fadePower="3" fadeDuration=".5"/>
        <MessageFrame name="FadeInherited" inherits="FadeTemplate"/>
        <MessageFrame name="FadeReplaced" inherits="FadeTemplate" fade="true" fadePower="2"/>
    </Ui>"#,
    )
    .unwrap();
    let toc = dir.path().join("Fade.toc");
    std::fs::write(&toc, "## Title: Fade attributes\nFade.xml\n").unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "SETUP: {:?}", loaded.warnings);
    env.exec(
        r#"
        assert(not FadeInherited:GetFading() and FadeInherited:GetFadePower() == 3)
        assert(FadeInherited:GetFadeDuration() == 0.5)
        assert(FadeReplaced:GetFading() and FadeReplaced:GetFadePower() == 2)
        assert(FadeReplaced:GetFadeDuration() == 0.5)
    "#,
    )
    .unwrap();
}
