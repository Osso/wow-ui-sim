//! Behavior probes for generated APIDocumentation system-list output.

use crate::common::api_documentation::load_generated_api_documentation;

#[test]
fn system_list_slash_command_lists_every_generated_system() {
    let env = load_generated_api_documentation();

    let (system_count, message_count, failure): (i64, i64, String) = env
        .eval(
            r#"
            DEFAULT_CHAT_FRAME:Clear()
            APIDocumentation:HandleSlashCommand("system list")

            local systemCount = #APIDocumentation.systems
            local messageCount = DEFAULT_CHAT_FRAME:GetNumMessages()

            local expectedHeader = string.format("All systems (%d):", systemCount)
            local header = DEFAULT_CHAT_FRAME:GetMessageInfo(1)
            if header ~= expectedHeader then
                return systemCount,
                       messageCount,
                       string.format("expected header %q, got %q", expectedHeader, tostring(header))
            end

            for index, systemInfo in ipairs(APIDocumentation.systems) do
                local line = DEFAULT_CHAT_FRAME:GetMessageInfo(index + 1)
                local systemName = systemInfo:GetName()
                if type(line) ~= "string" or not line:find(systemName, 1, true) then
                    return systemCount,
                           messageCount,
                           string.format(
                               "line %d expected system %q, got %q",
                               index,
                               systemName,
                               tostring(line)
                           )
                end
            end

            return systemCount, messageCount, ""
            "#,
        )
        .expect("generated APIDocumentation system-list probe must run cleanly");

    assert_eq!(
        system_count + 1,
        message_count,
        "system list must write one header plus one line per generated system"
    );
    assert_eq!(
        "", failure,
        "system list output must contain every generated system name"
    );
}
