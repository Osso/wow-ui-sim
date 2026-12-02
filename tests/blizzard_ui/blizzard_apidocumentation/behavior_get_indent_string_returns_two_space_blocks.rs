//! Behavior probes for APIDocumentation indentation strings.

use crate::common::api_documentation::load_api_documentation;
use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

// APIDocumentation vendor handlers/templates do not ship in Wrath; modeled API probes stay enabled.
post_wrath_ui_fixture! {
#[test]
fn get_indent_string_stacks_three_space_blocks_linearly() {
    with_blizzard_addon_startup_shape(&[], &[], |env, _loaded| {
        load_api_documentation(env);

        let (zero_indent, one_indent, two_indent, four_indent): (i32, i32, i32, i32) = env
            .eval(
                r#"
                return #APIDocumentation:GetIndentString(0),
                       #APIDocumentation:GetIndentString(1),
                       #APIDocumentation:GetIndentString(2),
                       #APIDocumentation:GetIndentString(4)
                "#,
            )
            .expect("APIDocumentation indent probe must run cleanly");

        assert_eq!(0, zero_indent, "zero indent must be empty");
        assert_eq!(
            3, one_indent,
            "Blizzard APIDocumentation uses three spaces per indent unit"
        );
        assert_eq!(6, two_indent, "two indent units must stack linearly");
        assert_eq!(12, four_indent, "deeper indent units must stack linearly");
    });
}
}
