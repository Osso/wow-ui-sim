//! Original profession recraft flyout eligibility.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[test]
fn original_recraft_flyout_distinguishes_learned_items() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_ProfessionsTemplates"],
        &[],
        |env, loaded| {
            assert!(
                loaded
                    .iter()
                    .any(|name| name == "Blizzard_ProfessionsTemplates")
            );
            env.exec(
                r#"
                A_Admin.SetOriginalCraftRecipeLearned('Item-0-00000001', true)
                A_Admin.SetOriginalCraftRecipeLearned('Item-0-00000002', false)
                local behavior = CreateProfessionsRecraftFlyout({})
                local source = debug.getinfo(behavior.IsElementEnabled, "S").source
                assert(source:find("Blizzard_ProfessionsRecipeFlyout.lua", 1, true))
                assert(behavior:IsElementEnabled({itemGUID='Item-0-00000001'}))
                assert(not behavior:IsElementEnabled({itemGUID='Item-0-00000002'}))
                assert(not behavior:IsElementEnabled({itemGUID='Item-0-00000003'}))
            "#,
            )
            .unwrap();
        },
    );
}
