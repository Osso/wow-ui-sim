//! Behavior probes for generated `APIDocumentation:FindAllAPIMatches`.

use crate::common::api_documentation::load_generated_api_documentation;

#[test]
fn find_all_api_matches_returns_full_corpus_results() {
    let env = load_generated_api_documentation();

    let (has_get_time_match, matched_function_count, empty_search_is_nil): (bool, i64, bool) = env
        .eval(
            r#"
            local matches = APIDocumentation:FindAllAPIMatches("GetTime")
            local hasGetTime = false
            local functionCount = matches and #matches.functions or 0

            if matches then
                for _, functionInfo in ipairs(matches.functions) do
                    if functionInfo:GetName() == "GetTime"
                        and functionInfo:GetType() == "function" then
                        hasGetTime = true
                        break
                    end
                end
            end

            local emptyMatches = APIDocumentation:FindAllAPIMatches("ZZZZ_NEVER_EXISTS")

            return hasGetTime,
                   functionCount,
                   emptyMatches == nil
            "#,
        )
        .expect("generated FindAllAPIMatches corpus probe must run cleanly");

    assert!(
        has_get_time_match,
        "FindAllAPIMatches(\"GetTime\") must include the global GetTime function entry"
    );
    assert!(
        matched_function_count > 0,
        "FindAllAPIMatches(\"GetTime\") must return at least one function match"
    );
    assert!(
        empty_search_is_nil,
        "FindAllAPIMatches must return nil when no generated API entries match"
    );
}
