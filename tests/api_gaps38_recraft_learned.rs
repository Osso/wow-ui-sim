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
            env.exec(RECRAFT_ELIGIBILITY).unwrap();
        },
    );
}

const RECRAFT_ELIGIBILITY: &str = r#"
                local behavior = CreateProfessionsRecraftFlyout({})
                local source = debug.getinfo(behavior.IsElementEnabled, "S").source
                assert(source:find("Blizzard_ProfessionsRecipeFlyout.lua", 1, true))
                local first = {itemGUID='Item-0-00000001'}
                local second = {itemGUID='Item-0-00000002'}
                assert(not behavior:IsElementEnabled(first))
                A_Admin.SetOriginalCraftRecipe(first.itemGUID, 990001)
                A_Admin.SetOriginalCraftRecipe(second.itemGUID, 990002)
                A_Admin.LearnRecipe(990001)
                assert(behavior:IsElementEnabled(first) and not behavior:IsElementEnabled(second))
                A_Admin.UnlearnRecipe(990001)
                A_Admin.LearnRecipe(990002)
                assert(not behavior:IsElementEnabled(first) and behavior:IsElementEnabled(second))
                assert(not behavior:IsElementEnabled({itemGUID='Item-0-00000003'}))
            "#;
