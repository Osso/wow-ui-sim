//! Inline XML handlers declare the argument names that vendor bodies read.
//! Contract: docs/specs/xml-wrapper-w13.md.

use crate::common::wowless_loader_fixture::{load_addon, write_addon};

/// The bodies pass the names to a call, the form vendor bodies use. The same
/// scripts sit on a frame of its own and on a template.
const XML: &str = r#"<Ui>
  <Script>
    Seen = {}
    function Record(handler, a, b) Seen[handler] = tostring(a) .. " " .. tostring(b) end
  </Script>
  <Frame name="KHKeysTemplate" virtual="true">
    <Scripts>
      <OnKeyDown>Record("OnKeyDown", key)</OnKeyDown>
      <OnKeyUp>Record("OnKeyUp", key);</OnKeyUp>
      <OnDragStart>Record("OnDragStart", button)</OnDragStart>
      <OnReceiveDrag>Record("OnReceiveDrag", button)</OnReceiveDrag>
      <OnAttributeChanged>Record("OnAttributeChanged", name, value)</OnAttributeChanged>
    </Scripts>
  </Frame>
  <Frame name="KHInline">
    <Scripts>
      <OnKeyDown>Record("OnKeyDown", key)</OnKeyDown>
      <OnKeyUp>Record("OnKeyUp", key);</OnKeyUp>
      <OnDragStart>Record("OnDragStart", button)</OnDragStart>
      <OnReceiveDrag>Record("OnReceiveDrag", button)</OnReceiveDrag>
      <OnAttributeChanged>Record("OnAttributeChanged", name, value)</OnAttributeChanged>
    </Scripts>
  </Frame>
  <Frame name="KHFromXml" inherits="KHKeysTemplate"/>
  <Button name="KHButton">
    <Scripts><PostClick>Record("PostClick", button, down)</PostClick></Scripts>
  </Button>
  <EditBox name="KHEditBox">
    <Scripts>
      <OnInputLanguageChanged>Record("OnInputLanguageChanged", language)</OnInputLanguageChanged>
    </Scripts>
  </EditBox>
  <GameTooltip name="KHTooltip">
    <Scripts><OnTooltipAddMoney>Record("OnTooltipAddMoney", cost, maxcost)</OnTooltipAddMoney></Scripts>
  </GameTooltip>
</Ui>"#;

const ASSERT: &str = r#"
    local function check(frame, handler, expected, ...)
        Seen = {}
        frame:GetScript(handler)(frame, ...)
        assert(Seen[handler] == expected,
            frame:GetName() .. " " .. handler .. ": " .. tostring(Seen[handler]))
    end

    CreateFrame("Frame", "KHFromLua", nil, "KHKeysTemplate")
    for _, frame in ipairs({ KHInline, KHFromXml, KHFromLua }) do
        check(frame, "OnKeyDown", "ESCAPE nil", "ESCAPE")
        check(frame, "OnKeyUp", "W nil", "W")
        check(frame, "OnDragStart", "LeftButton nil", "LeftButton")
        check(frame, "OnReceiveDrag", "RightButton nil", "RightButton")
        check(frame, "OnAttributeChanged", "flavor 7", "flavor", 7)
    end
    check(KHButton, "PostClick", "LeftButton true", "LeftButton", true)
    check(KHEditBox, "OnInputLanguageChanged", "ROMAN nil", "ROMAN")
    if HasAddMoneyScript then
        check(KHTooltip, "OnTooltipAddMoney", "5 9", 5, 9)
    end
"#;

#[test]
fn inline_handlers_bind_the_argument_names_vendor_bodies_read() {
    let root = tempfile::tempdir().expect("addon root");
    write_addon(root.path(), "KeyHandlerArgs", "", &[("Frames.xml", XML)]);
    let env = load_addon(root.path(), "KeyHandlerArgs");
    // Retail, PTR and Forever have no OnTooltipAddMoney script.
    let has_add_money = cfg!(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ));
    env.exec(&format!("HasAddMoneyScript = {has_add_money}"))
        .unwrap();
    env.exec(ASSERT).expect("handler argument names");
}

/// `OnShow` keeps the varargs; the other two tags declare `self` alone. rilua
/// compiles `...` in such a body and gives it no values.
const VARARG_XML: &str = r##"<Ui>
  <Frame name="KHVarargs">
    <Scripts><OnShow>VarargCount = select("#", ...)</OnShow></Scripts>
  </Frame>
  <Cooldown name="KHCooldown">
    <Scripts><OnCooldownDone>VarargCount = select("#", ...)</OnCooldownDone></Scripts>
  </Cooldown>
  <Model name="KHModel">
    <Scripts><OnAnimStarted>VarargCount = select("#", ...)</OnAnimStarted></Scripts>
  </Model>
</Ui>"##;

#[test]
fn cooldown_and_animation_bodies_have_no_varargs() {
    let root = tempfile::tempdir().expect("addon root");
    write_addon(
        root.path(),
        "SelfOnlyArgs",
        "",
        &[("Frames.xml", VARARG_XML)],
    );
    let env = load_addon(root.path(), "SelfOnlyArgs");
    env.exec(
        r#"
        local function count(frame, handler)
            VarargCount = nil
            frame:GetScript(handler)(frame, 1, 2)
            return VarargCount
        end
        assert(count(KHVarargs, "OnShow") == 2, "control")
        assert(count(KHCooldown, "OnCooldownDone") == 0, "OnCooldownDone has varargs")
        assert(count(KHModel, "OnAnimStarted") == 0, "OnAnimStarted has varargs")
        "#,
    )
    .expect("self-only handlers");
}

/// The original realm list runs `RealmList_OnKeyDown(key)`.
#[cfg(feature = "client-retail")]
#[test]
fn original_realm_list_cancels_on_escape() {
    test_timeout! {
        let env = crate::common::lock_env(login_screen);
        env.exec(
            r#"
            local cancelled = 0
            EventRegistry:RegisterCallback("RealmList.Cancel", function()
                cancelled = cancelled + 1
            end, {})
            local onKeyDown = RealmList:GetScript("OnKeyDown")
            onKeyDown(RealmList, "A")
            assert(cancelled == 0, "an unrelated key must not cancel")
            onKeyDown(RealmList, "ESCAPE")
            assert(cancelled == 1, "Escape must cancel the realm list")
        "#,
        )
        .expect("realm list Escape");
    }
}

#[cfg(feature = "client-retail")]
fn login_screen() -> wow_ui_sim::lua_api::WowLuaEnv {
    use wow_ui_sim::loader::discover_blizzard_addons_for_screen;
    use wow_ui_sim::screen::ScreenKind;

    let env = wow_ui_sim::lua_api::WowLuaEnv::new().expect("create login environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Login);
    let ui = wow_ui_sim::client_profile::blizzard_ui_addons_dir();
    for (name, toc_path) in discover_blizzard_addons_for_screen(&ui, ScreenKind::Login) {
        wow_ui_sim::loader::load_addon(&env.loader_env(), &toc_path)
            .unwrap_or_else(|error| panic!("load {name}: {error}"));
    }
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}
