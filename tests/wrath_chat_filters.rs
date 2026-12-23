#![cfg(feature = "client-wrath")]

use crate::common;

/// ChatFrame.lua:2680-2691: a filter can replace the message or drop it.
#[test]
fn vendor_message_filters_replace_and_drop_chat_messages() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        local function filter(_, _, message, ...)
            if message == 'drop' then return true end
            return false, message .. ' filtered', ...
        end
        local function say(message)
            ChatFrame_MessageEventHandler(ChatFrame1, 'CHAT_MSG_SAY',
                message, 'Sender', '', '', '', '', 0, 0, '', 0, 1, '')
        end
        local shown = {}
        hooksecurefunc(ChatFrame1, 'AddMessage', function(_, text)
            shown[#shown + 1] = text
        end)

        ChatFrame_AddMessageEventFilter('CHAT_MSG_SAY', filter)
        say('drop')
        assert(#shown == 0, 'a dropped message is not shown')
        say('hello')
        assert(#shown == 1 and shown[1]:find('hello filtered', 1, true), shown[1])

        ChatFrame_RemoveMessageEventFilter('CHAT_MSG_SAY', filter)
        assert(ChatFrame_GetMessageEventFilters('CHAT_MSG_SAY') == nil)
        say('drop')
        assert(#shown == 2 and not shown[2]:find('filtered', 1, true), shown[2])
        "#,
    )
    .expect("original ChatFrame.lua message filters");
}
