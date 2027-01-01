#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/visible_ui_17.rs"]
mod shared;

#[test]
fn original_emote_commands_display_distinct_text_in_general() {
    shared::startup().exec(EMOTES).unwrap();
}

const EMOTES: &str = r#"
assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'))
local frame=ChatFrame1
assert(frame:IsEventRegistered('CHAT_MSG_TEXT_EMOTE'))
local count=frame:GetNumMessages()
for _, case in ipairs({{'/wave','You wave.'},{'/cheer','You cheer!'},{'/dance','You burst into dance.'},{'/laugh','You laugh.'},{'/cheer Vela','You cheer at Vela.'}}) do
    ChatFrameUtil.OpenChat(case[1],frame)
    A_Admin.AdvanceTime(.6)
    local edit=assert(ChatFrameUtil.GetActiveWindow())
    assert(edit:IsVisible() and edit:GetText()==case[1])
    edit:GetScript('OnEnterPressed')(edit)
    A_Admin.AdvanceTime(.6)
    count=count+1
    assert(frame:GetNumMessages()==count,'missing text-emote row for '..case[1])
    assert(frame:GetMessageInfo(count):find(case[2],1,true))
    assert(edit:GetText()=='','emote draft was not cleared')
end
"#;
