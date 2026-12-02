//! Behavior probes for generated APIDocumentation copy-API links.

use crate::common::api_documentation::load_generated_api_documentation;

#[test]
fn copyapi_link_records_generated_get_time_clipboard_string() {
    let env = load_generated_api_documentation();

    let (expected_clipboard_text, generated_link_uses_get_time_payload): (String, bool) = env
        .eval(
            r#"
            local apiInfo = APIDocumentation:FindAPIByName("function", "GetTime", "SystemTime")
            local generatedLink = apiInfo:GenerateAPILink()
            local generatedPayload = generatedLink:match("|H([^|]+)|h")
            local generatedLinkUsesGetTimePayload =
                generatedLink:find("|Hapi:function:GetTime:SystemTime", 1, true) ~= nil

            APIDocumentation:HandleAPILink(
                generatedPayload,
                APIDocumentation.Commands.CopyAPI
            )

            return apiInfo:GetClipboardString(), generatedLinkUsesGetTimePayload
            "#,
        )
        .expect("generated APIDocumentation copy-API link probe must run cleanly");

    let state = env.state();
    let sim = state.borrow();
    assert!(
        generated_link_uses_get_time_payload,
        "generated API links must include the real GetTime SystemTime payload"
    );
    assert_eq!(
        Some(expected_clipboard_text.as_str()),
        sim.clipboard.last_text.as_deref(),
        "CopyAPI link must copy generated GetTime's GetClipboardString output"
    );
    assert!(
        !sim.clipboard.last_remove_markup,
        "APIDocumentation calls CopyToClipboard without removeMarkup"
    );
}
