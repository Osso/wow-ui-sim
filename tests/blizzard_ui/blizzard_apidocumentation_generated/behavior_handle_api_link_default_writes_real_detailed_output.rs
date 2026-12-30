//! Behavior probes for generated APIDocumentation default API-link output.

use crate::common::api_documentation::load_generated_api_documentation;

#[test]
fn default_api_link_writes_generated_unit_name_details() {
    let env = load_generated_api_documentation();

    let (
        generated_link_uses_unit_name_payload,
        found_function_line,
        found_return_header,
        found_return_detail,
    ): (bool, bool, bool, bool) = env
        .eval(
            r#"
            local apiInfo = APIDocumentation:FindAPIByName("function", "UnitName", "Unit")
            local generatedLink = apiInfo:GenerateAPILink()
            local generatedPayload = generatedLink:match("|H([^|]+)|h")
            local generatedLinkUsesUnitNamePayload =
                generatedLink:find("|Hapi:function:UnitName:Unit", 1, true) ~= nil

            DEFAULT_CHAT_FRAME:Clear()
            APIDocumentation:HandleAPILink(
                generatedPayload,
                APIDocumentation.Commands.Default
            )

            local foundFunctionLine = false
            local foundReturnHeader = false
            local foundReturnDetail = false
            for index = 1, DEFAULT_CHAT_FRAME:GetNumMessages() do
                local text = DEFAULT_CHAT_FRAME:GetMessageInfo(index)
                foundFunctionLine = foundFunctionLine
                    or text:find("UnitName", 1, true) ~= nil
                foundReturnHeader = foundReturnHeader
                    or text == "   Returns"
                foundReturnDetail = foundReturnDetail
                    or text:find("unitName", 1, true) ~= nil
                    and text:find("cstring", 1, true) ~= nil
            end

            return generatedLinkUsesUnitNamePayload,
                   foundFunctionLine,
                   foundReturnHeader,
                   foundReturnDetail
            "#,
        )
        .expect("generated APIDocumentation API-link probe must run cleanly");

    assert!(
        generated_link_uses_unit_name_payload,
        "generated API links must include the real UnitName Unit payload"
    );
    assert!(
        found_function_line,
        "default API-link output must include UnitName's detailed function line"
    );
    assert!(
        found_return_header,
        "default API-link output must include UnitName's Returns section"
    );
    assert!(
        found_return_detail,
        "default API-link output must include UnitName's generated return field"
    );
}
