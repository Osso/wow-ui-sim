//! Behavior probes for APIDocumentation API-kind table routing.

use crate::common::api_documentation::load_api_documentation;
use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

// APIDocumentation vendor handlers/templates do not ship in Wrath; modeled API probes stay enabled.
post_wrath_ui_fixture! {
#[test]
fn get_api_table_by_type_name_returns_matching_registry_tables() {
    with_blizzard_addon_startup_shape(&[], &[], |env, _loaded| {
        load_api_documentation(env);

        let (
            table_matches,
            function_matches,
            event_matches,
            system_matches,
            unknown_is_nil,
        ): (bool, bool, bool, bool, bool) = env
            .eval(
                r#"
                return APIDocumentation:GetAPITableByTypeName("table") == APIDocumentation.tables,
                       APIDocumentation:GetAPITableByTypeName("function") == APIDocumentation.functions,
                       APIDocumentation:GetAPITableByTypeName("event") == APIDocumentation.events,
                       APIDocumentation:GetAPITableByTypeName("system") == APIDocumentation.systems,
                       APIDocumentation:GetAPITableByTypeName("unknown") == nil
                "#,
            )
            .expect("APIDocumentation API-kind table routing probe must run cleanly");

        assert!(
            table_matches,
            "`table` kind must return APIDocumentation.tables by identity"
        );
        assert!(
            function_matches,
            "`function` kind must return APIDocumentation.functions by identity"
        );
        assert!(
            event_matches,
            "`event` kind must return APIDocumentation.events by identity"
        );
        assert!(
            system_matches,
            "`system` kind must return APIDocumentation.systems by identity"
        );
        assert!(unknown_is_nil, "unknown API kind must return nil");
    });
}
}
