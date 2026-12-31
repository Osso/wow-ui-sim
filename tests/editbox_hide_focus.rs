//! An edit box that stops being visible releases the keyboard focus, and only a visible
//! box can take it. Contract: docs/specs/editbox-focus-callbacks.md.

use crate::common::restricted_addon_env;
use wow_ui_sim::lua_api::WowLuaEnv;

/// `Box(name, parent)` makes a manual-focus edit box whose focus and visibility scripts
/// log their event; `TakeLog()` returns and clears the log.
const HELPERS: &str = r#"
Log = {}
local function note(text) Log[#Log + 1] = text end
function Box(name, parent)
    local box = CreateFrame('EditBox', name, parent or UIParent)
    box:SetAutoFocus(false)
    box:SetScript('OnEditFocusGained', function() note(name .. ':gained') end)
    box:SetScript('OnEditFocusLost', function(self)
        note(name .. ':lost:' .. tostring(self:HasFocus()))
    end)
    box:SetScript('OnShow', function() note(name .. ':show') end)
    box:SetScript('OnHide', function(self)
        note(name .. ':hide:' .. tostring(self:HasFocus()))
    end)
    return box
end
function TakeLog()
    local text = table.concat(Log, ',')
    Log = {}
    return text
end
"#;

const LOST_THEN_HIDE: &str = "A:lost:false,A:hide:false";

/// Run `code` with a fresh environment and the helpers; return its string result.
fn scenario(code: &str) -> String {
    scenario_in(WowLuaEnv::new().expect("environment"), code)
}

fn scenario_in(env: WowLuaEnv, code: &str) -> String {
    env.exec(HELPERS).expect("focus helpers");
    env.eval(code).expect("focus scenario")
}

/// Focus the box `A` under `parent`, run `change`, and return the events of the change.
#[cfg(not(feature = "client-wrath"))]
fn events_of_change(change: &str) -> String {
    scenario(&change_script(change))
}

#[cfg(not(feature = "client-wrath"))]
fn change_script(change: &str) -> String {
    format!(
        r#"
        local outer = CreateFrame('Frame', nil, UIParent)
        local parent = CreateFrame('Frame', nil, outer)
        local hidden = CreateFrame('Frame', nil, UIParent)
        hidden:Hide()
        local box = Box('A', parent)
        box:SetFocus()
        TakeLog()
        {change}
        assert(not box:HasFocus() and GetCurrentKeyBoardFocus() == nil)
        return TakeLog()
        "#
    )
}

#[cfg(not(feature = "client-wrath"))] // Wrath has no GetCurrentKeyBoardFocus.
#[test]
fn hide_releases_focus_before_on_hide() {
    assert_eq!(events_of_change("box:Hide()"), LOST_THEN_HIDE);
}

#[cfg(not(feature = "client-wrath"))] // Wrath has no GetCurrentKeyBoardFocus.
#[test]
fn set_shown_false_releases_focus_before_on_hide() {
    assert_eq!(events_of_change("box:SetShown(false)"), LOST_THEN_HIDE);
}

#[cfg(not(feature = "client-wrath"))] // Wrath has no GetCurrentKeyBoardFocus.
#[test]
fn hidden_parent_or_grandparent_releases_focus_before_on_hide() {
    assert_eq!(events_of_change("parent:Hide()"), LOST_THEN_HIDE);
    assert_eq!(events_of_change("outer:Hide()"), LOST_THEN_HIDE);
}

#[cfg(not(feature = "client-wrath"))] // Wrath has no GetCurrentKeyBoardFocus.
#[test]
fn set_parent_under_hidden_frame_releases_focus_before_on_hide() {
    assert_eq!(events_of_change("box:SetParent(hidden)"), LOST_THEN_HIDE);
    assert_eq!(events_of_change("parent:SetParent(hidden)"), LOST_THEN_HIDE);
}

#[cfg(not(feature = "client-wrath"))] // Wrath has no GetCurrentKeyBoardFocus.
#[test]
fn set_ui_visibility_releases_focus_before_on_hide() {
    assert_eq!(events_of_change("SetUIVisibility(false)"), LOST_THEN_HIDE);
}

#[cfg(not(feature = "client-wrath"))] // Wrath has no GetCurrentKeyBoardFocus.
#[test]
fn visibility_state_driver_releases_focus() {
    // The vendor driver calls Hide, so OnHide runs.
    let change = "RegisterStateDriver(box, 'visibility', 'hide')";
    let events = scenario_in(restricted_addon_env(), &change_script(change));
    assert_eq!(events, LOST_THEN_HIDE);
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn roleset_filter_releases_focus() {
    let change = "box:SetRolesets('chat') C_Roleset.ApplyRolesetFilters({ 'chat' }, {})";
    assert_eq!(events_of_change(change), "A:lost:false");
}

#[cfg(not(feature = "client-wrath"))] // Wrath has no GetCurrentKeyBoardFocus.
#[test]
fn hidden_browser_releases_focus() {
    let result = scenario(
        r#"
        local browser = CreateFrame('Browser', nil, UIParent)
        browser:SetFocus()
        assert(GetCurrentKeyBoardFocus() == browser)
        browser:Hide()
        assert(GetCurrentKeyBoardFocus() == nil)
        return 'ok'
        "#,
    );
    assert_eq!(result, "ok");
}

#[test]
fn visibility_changes_elsewhere_keep_focus() {
    let events = scenario(
        r#"
        local box = Box('A')
        local sibling = CreateFrame('Frame', nil, UIParent)
        local child = CreateFrame('Frame', nil, box)
        box:SetFocus()
        TakeLog()
        sibling:Hide()
        child:Hide()
        sibling:SetParent(box)
        box:SetParent(nil) -- a shown frame without a parent stays visible
        assert(box:IsVisible() and box:HasFocus())
        return TakeLog()
        "#,
    );
    assert_eq!(events, "");
}

#[test]
fn focus_is_lost_once_and_show_does_not_restore_it() {
    let events = scenario(
        r#"
        local parent = CreateFrame('Frame', nil, UIParent)
        local box = Box('A', parent)
        box:SetFocus()
        TakeLog()
        box:Hide()
        box:Hide()
        parent:Hide()
        box:ClearFocus()
        parent:Show()
        box:Show()
        assert(not box:HasFocus())
        return TakeLog()
        "#,
    );
    assert_eq!(events, "A:lost:false,A:hide:false,A:show");
}

#[test]
fn set_focus_on_invisible_box_does_nothing() {
    let events = scenario(
        r#"
        local holder = Box('H')
        local parent = CreateFrame('Frame', nil, UIParent)
        parent:Hide()
        local inHidden = Box('P', parent)
        local box = Box('A')
        box:Hide()
        holder:SetFocus()
        TakeLog()
        box:SetFocus()
        inHidden:SetFocus()
        assert(holder:HasFocus())
        box:Show()
        parent:Show()
        assert(holder:HasFocus())
        return TakeLog()
        "#,
    );
    assert_eq!(events, "A:show,P:show");
}

#[cfg(not(feature = "client-wrath"))] // Wrath has no GetCurrentKeyBoardFocus.
#[test]
fn auto_focus_takes_focus_on_show_only_when_no_box_has_it() {
    let result = scenario(
        r#"
        local holder, box, manual = Box('H'), Box('A'), Box('M')
        box:SetAutoFocus(true)
        box:Hide()
        manual:Hide()
        holder:SetFocus()
        box:Show()
        assert(holder:HasFocus() and not box:HasFocus(), 'another box owns the focus')
        holder:ClearFocus()
        manual:Show()
        assert(GetCurrentKeyBoardFocus() == nil, 'autoFocus false takes no focus')
        box:Hide()
        box:Show()
        assert(box:HasFocus(), 'autoFocus takes the free focus')
        return 'ok'
        "#,
    );
    assert_eq!(result, "ok");
}

#[test]
fn auto_focus_comes_before_the_on_show_that_hides_the_box() {
    let events = scenario(
        r#"
        local box = Box('A')
        box:SetAutoFocus(true)
        box:Hide()
        box:SetScript('OnShow', function(self) self:Hide() end)
        TakeLog()
        box:Show()
        assert(not box:HasFocus())
        return TakeLog()
        "#,
    );
    assert_eq!(events, "A:gained,A:lost:false,A:hide:false");
}

#[test]
fn a_new_box_takes_the_focus_at_a_later_show_only() {
    let result = scenario(
        r#"
        local parent = CreateFrame('Frame', nil, UIParent)
        local first = CreateFrame('EditBox', nil, parent)
        local second = CreateFrame('EditBox', nil, parent)
        second:SetMultiLine(true)
        assert(first:IsAutoFocus(), 'auto-focus is the default')
        assert(not first:HasFocus() and not second:HasFocus(), 'creation gives no focus')
        parent:Hide()
        parent:Show()
        assert(first:HasFocus() and not second:HasFocus(), 'the first child takes the focus')
        first:SetAutoFocus(false)
        parent:Hide()
        parent:Show()
        assert(second:HasFocus(), 'the next child takes the focus without a size')
        return 'ok'
        "#,
    );
    assert_eq!(result, "ok");
}

#[test]
fn auto_focus_comes_before_on_show() {
    let events = scenario(
        r#"
        local box = Box('A')
        box:SetAutoFocus(true)
        box:Hide()
        TakeLog()
        box:Show()
        return TakeLog()
        "#,
    );
    assert_eq!(events, "A:gained,A:show");
}

#[cfg(not(feature = "client-wrath"))] // The Wrath EditBox has no Disable.
#[test]
fn a_disabled_box_takes_no_focus() {
    let result = scenario(
        r#"
        local box = Box('A')
        box:Disable()
        box:SetFocus()
        assert(not box:HasFocus())
        box:SetAutoFocus(true)
        box:Hide()
        box:Show()
        assert(not box:HasFocus())
        return 'ok'
        "#,
    );
    assert_eq!(result, "ok");
}

#[test]
fn handlers_cannot_give_focus_back_to_a_hidden_box() {
    let events = scenario(
        r#"
        local box = Box('A')
        box:HookScript('OnEditFocusLost', function(self)
            self:SetFocus()
            self:Hide()
            self:ClearFocus()
        end)
        box:HookScript('OnHide', function(self) self:SetFocus() end)
        box:SetFocus()
        TakeLog()
        box:Hide()
        assert(not box:HasFocus())
        return TakeLog()
        "#,
    );
    assert_eq!(events, LOST_THEN_HIDE);
}

#[test]
fn show_from_on_edit_focus_lost_follows_the_queued_on_hide() {
    let events = scenario(
        r#"
        local box = Box('A')
        box:HookScript('OnEditFocusLost', function(self) self:Show() end)
        box:SetFocus()
        TakeLog()
        box:Hide()
        assert(box:IsShown() and not box:HasFocus())
        return TakeLog()
        "#,
    );
    assert_eq!(events, "A:lost:false,A:hide:false,A:show");
}

#[test]
fn on_edit_focus_lost_can_focus_another_box() {
    let events = scenario(
        r#"
        local box, other = Box('A'), Box('B')
        box:HookScript('OnEditFocusLost', function() other:SetFocus() end)
        box:SetFocus()
        TakeLog()
        box:Hide()
        assert(other:HasFocus())
        return TakeLog()
        "#,
    );
    assert_eq!(events, "A:lost:false,B:gained,A:hide:false");
}

/// Original vendor chat through public key presses after whole Game startup.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
mod vendor_chat {
    use wow_ui_sim::lua_api::WowLuaEnv;

    const PREPARE: &str = r#"
        ChatFrame1EditBox:ClearFocus()
        ChatFrame1EditBox:SetText('')
        ChatFocusLost = 0
        ChatFrame1EditBox:HookScript('OnEditFocusLost', function()
            ChatFocusLost = ChatFocusLost + 1
        end)
        BackpackToggles = 0
        ToggleBackpack = function() BackpackToggles = BackpackToggles + 1 end
        assert(SetBinding('K', 'TOGGLEBACKPACK'))
    "#;

    /// Load the Game UI, then open the chat box, type "a" and send it.
    fn send_one_message(chat_style: &str) -> WowLuaEnv {
        let env = WowLuaEnv::new().expect("fresh pre-addon environment");
        env.set_display_size(1920.0, 1080.0).expect("display input");
        env.exec(&format!("SetCVar('chatStyle', '{chat_style}')"))
            .expect("chat style");
        crate::edit_mode_restart::load_whole_game_ui(&env);
        env.exec(PREPARE).expect("unfocused chat scenario");
        env.send_key_press("ENTER", None).expect("open chat");
        env.send_key_press("A", Some("a")).expect("type");
        env.exec("assert(ChatFrame1EditBox:HasFocus() and ChatFrame1EditBox:GetText() == 'a')")
            .expect("typing in the original chat box");
        env.send_key_press("ENTER", None).expect("send");
        env
    }

    fn assert_binding_works_after_send(env: &WowLuaEnv) {
        env.exec(
            "assert(not ChatFrame1EditBox:HasFocus() and GetCurrentKeyBoardFocus() == nil); \
             assert(ChatFocusLost == 1, 'OnEditFocusLost count ' .. ChatFocusLost)",
        )
        .expect("focus released once");
        env.send_key_press("K", Some("k")).expect("bound key");
        let toggles: i32 = env.eval("return BackpackToggles").expect("binding count");
        assert_eq!(toggles, 1, "the key binding must run after the message");
    }

    #[cfg(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    #[test]
    fn classic_style_send_hides_chat_box_and_key_bindings_work() {
        test_timeout! {
            let env = send_one_message("classic");
            env.exec("assert(not ChatFrame1EditBox:IsShown(), 'classic style hides the box')")
                .expect("original classic submit");
            assert_binding_works_after_send(&env);
        }
    }

    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    #[test]
    fn im_style_send_keeps_chat_box_shown_and_key_bindings_work() {
        test_timeout! {
            let env = send_one_message("im");
            env.exec("assert(ChatFrame1EditBox:IsShown(), 'im style keeps the box')")
                .expect("original im submit");
            assert_binding_works_after_send(&env);
        }
    }
}
