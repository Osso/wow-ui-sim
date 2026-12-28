//! The stock consumer of `C_Widget.IsWidget` on Mists, Era and Anniversary: the table
//! inspector of `/tinspect`. Contract: docs/specs/widget-recognition.md.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;

#[test]
fn the_table_inspector_lists_the_fields_of_a_table() {
    let env = classic_env();
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn("Blizzard_DebugTools"))
        local child = CreateFrame("Frame", "InspectedChild")
        local inspector = DisplayTableInspectorWindow({count = 17, child = child}, "Fixture")
        assert(inspector:IsShown())
        local shown = {}
        for _, provider in ipairs(inspector.dataProviders) do
            for _, attribute in ipairs(provider.attributes or {}) do
                shown[attribute.key] = attribute.type .. " " .. attribute.displayValue
            end
        end
        assert(shown.count == "number 17", shown.count)
        assert(shown.child == "childFrame InspectedChild", shown.child)
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}
