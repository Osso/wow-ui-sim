//! `Alpha` animations with `change`, see docs/specs/animation-query-lifecycle.md.

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

/// The groups of `BNet.xml`: a toast that appears, its glow, and its fade.
const TOAST: &str = r#"<Ui>
    <Frame name="Toast" parent="UIParent">
        <Size x="10" y="10"/><Anchors><Anchor point="CENTER"/></Anchors>
        <Frames><Frame name="Glow" alpha="0"><Animations><AnimationGroup name="GlowIn">
            <Alpha change="1" duration="1" order="1"/>
            <Alpha change="-1" duration="1" order="2"/>
        </AnimationGroup></Animations></Frame></Frames>
        <Animations>
            <AnimationGroup name="FadeIn">
                <Alpha change="-1" duration="0" order="1"/>
                <Alpha change="1" duration="1" order="2"/>
            </AnimationGroup>
            <AnimationGroup name="FadeOut">
                <Alpha startDelay="1" change="-1" duration="1"/>
            </AnimationGroup>
        </Animations>
    </Frame>
</Ui>"#;

fn toast_env() -> (WowLuaEnv, tempfile::TempDir) {
    let addon = tempfile::tempdir().expect("create the add-on folder");
    let toc = addon.path().join("AlphaChange.toc");
    let interface = wow_ui_sim::toc::ACTIVE_INTERFACE_VERSION;
    std::fs::write(&toc, format!("## Interface: {interface}\nToast.xml\n")).expect("TOC");
    std::fs::write(addon.path().join("Toast.xml"), TOAST).expect("XML");
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    load_addon(&env.loader_env(), &toc).expect("load the add-on");
    (env, addon)
}

/// The alpha of `region` after each of three steps of 0.5 s.
fn alphas(env: &WowLuaEnv, region: &str) -> [f64; 3] {
    std::array::from_fn(|_| {
        env.fire_on_update(0.5).expect("step");
        let alpha: f64 = env
            .eval(&format!("return {region}:GetAlpha()"))
            .expect("alpha");
        (alpha * 100.0).round() / 100.0
    })
}

#[test]
fn changes_add_up_from_the_alpha_at_play() {
    let (env, _addon) = toast_env();
    env.exec("GlowIn:Play()").expect("play");
    let [rising, top, falling] = alphas(&env, "Glow");
    assert_eq!((rising, top), (0.5, 1.0));
    assert!((0.4..0.6).contains(&falling), "{falling}");
    env.fire_on_update(1.0).expect("finish");
    assert_eq!(
        env.eval::<f64>("return Glow:GetAlpha()").expect("alpha"),
        0.0
    );
}

#[test]
fn a_toast_appears_from_nothing() {
    let (env, _addon) = toast_env();
    env.exec("FadeIn:Play()").expect("play");
    env.fire_on_update(0.0).expect("first step");
    let alpha: f64 = env.eval("return Toast:GetAlpha()").expect("alpha");
    assert!(alpha < 0.1, "{alpha}");
    env.fire_on_update(0.5).expect("half");
    let alpha: f64 = env.eval("return Toast:GetAlpha()").expect("alpha");
    assert!((0.4..0.6).contains(&alpha), "{alpha}");
    env.fire_on_update(2.0).expect("finish");
    assert_eq!(
        env.eval::<f64>("return Toast:GetAlpha()").expect("alpha"),
        1.0
    );
}

#[test]
fn stop_removes_the_change() {
    let (env, _addon) = toast_env();
    env.exec("FadeOut:Play()").expect("play");
    assert_eq!(alphas(&env, "Toast"), [1.0, 1.0, 0.5]);
    env.exec("FadeOut:Stop(); assert(Toast:GetAlpha() == 1)")
        .expect("stop");
}

#[test]
fn each_play_starts_from_the_present_alpha() {
    let (env, _addon) = toast_env();
    env.exec("FadeOut:Play()").expect("play");
    env.fire_on_update(5.0).expect("finish");
    env.exec("Toast:SetAlpha(0.8); FadeOut:Play()")
        .expect("play again");
    assert_eq!(alphas(&env, "Toast"), [0.8, 0.8, 0.3]);
}

#[test]
fn get_change_returns_the_set_value() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.exec(
        r#"
        local fade = CreateFrame("Frame"):CreateAnimationGroup():CreateAnimation("Alpha")
        assert(fade:GetChange() == 0)
        fade:SetChange(-0.5)
        assert(fade:GetChange() == -0.5)
        "#,
    )
    .expect("set the change");
}
