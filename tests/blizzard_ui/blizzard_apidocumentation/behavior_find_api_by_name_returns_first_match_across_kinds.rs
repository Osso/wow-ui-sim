//! Behavior probes for APIDocumentation exact-name lookup.

use crate::common::api_documentation::load_api_documentation;
use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

// APIDocumentation vendor handlers/templates do not ship in Wrath; modeled API probes stay enabled.
post_wrath_ui_fixture! {
#[test]
fn find_api_by_name_uses_requested_kind_when_names_overlap() {
    with_blizzard_addon_startup_shape(&[], &[], |env, _loaded| {
        load_api_documentation(env);

        let (table_type, function_type, untyped_lookup_is_nil): (String, String, bool) = env
            .eval(
                r#"
                APIDocumentation:AddDocumentationTable({
                    Name = "LookupSystem",
                    Type = "System",
                    Namespace = "",
                    Tables = {
                        { Name = "Foo", Type = "Structure", Fields = {} },
                    },
                    Functions = {
                        { Name = "Foo", Type = "Function", Arguments = {}, Returns = {} },
                    },
                    Events = {},
                })

                local tableInfo = APIDocumentation:FindAPIByName("table", "Foo")
                local functionInfo = APIDocumentation:FindAPIByName("function", "Foo")
                local untypedLookup = APIDocumentation:FindAPIByName("Foo")

                return tableInfo:GetType(),
                       functionInfo:GetType(),
                       untypedLookup == nil
                "#,
            )
            .expect("APIDocumentation exact-name lookup probe must run cleanly");

        assert_eq!(
            "table", table_type,
            "table lookup must return the Foo table despite a same-named function"
        );
        assert_eq!(
            "function", function_type,
            "function lookup must return the Foo function despite a same-named table"
        );
        assert!(
            untyped_lookup_is_nil,
            "FindAPIByName requires apiType as its first argument in Blizzard's API"
        );
    });
}
}
