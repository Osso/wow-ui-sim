//! Behavior probes for APIDocumentation system-scoped slash search.

use crate::common::api_documentation::load_api_documentation;
use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

// APIDocumentation vendor handlers/templates do not ship in Wrath; modeled API probes stay enabled.
post_wrath_ui_fixture! {
#[test]
fn system_search_slash_command_dispatches_to_system_scope() {
    with_blizzard_addon_startup_shape(&[], &[], |env, _loaded| {
        load_api_documentation(env);

        let (
            found_match_header,
            found_function_line,
            found_global_fallthrough,
            bare_system_search_outputs_usage,
        ): (bool, bool, bool, bool) = env
            .eval(
                r#"
                APIDocumentation:AddDocumentationTable({
                    Name = "Friends",
                    Type = "System",
                    Namespace = "C_FriendList",
                    Tables = {},
                    Functions = {
                        { Name = "GetFriendInfo", Type = "Function", Arguments = {}, Returns = {} },
                    },
                    Events = {},
                })

                DEFAULT_CHAT_FRAME:Clear()
                APIDocumentation:HandleSlashCommand("Friends search GetFriendInfo")

                local foundMatchHeader = false
                local foundFunctionLine = false
                local foundGlobalFallthrough = false
                for index = 1, DEFAULT_CHAT_FRAME:GetNumMessages() do
                    local text = DEFAULT_CHAT_FRAME:GetMessageInfo(index)
                    foundMatchHeader = foundMatchHeader
                        or text == 'Found 1 API that matches "GetFriendInfo"'
                    foundFunctionLine = foundFunctionLine
                        or text:find("GetFriendInfo", 1, true) ~= nil
                    foundGlobalFallthrough = foundGlobalFallthrough
                        or text:find("No system found", 1, true) ~= nil
                        or text:find("No API found that matches", 1, true) ~= nil
                end

                DEFAULT_CHAT_FRAME:Clear()
                APIDocumentation:HandleSlashCommand("Friends GetFriendInfo")
                local bareCommandFirstLine = DEFAULT_CHAT_FRAME:GetMessageInfo(1)

                return foundMatchHeader,
                       foundFunctionLine,
                       foundGlobalFallthrough,
                       bareCommandFirstLine == "Usage:"
                "#,
            )
            .expect("APIDocumentation system search slash-command probe must run cleanly");

        assert!(
            found_match_header,
            "system-scoped search must write the scoped match-count header"
        );
        assert!(
            found_function_line,
            "system-scoped search must write the matching function output line"
        );
        assert!(
            !found_global_fallthrough,
            "system-scoped search must not fall through to global/no-system search output"
        );
        assert!(
            bare_system_search_outputs_usage,
            "the pinned Blizzard command grammar requires `search`/`s` before the API name"
        );
    });
}
}
