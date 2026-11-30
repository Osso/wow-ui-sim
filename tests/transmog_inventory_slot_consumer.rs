//! INFERRED: Forever TransmogDocumentation.lua:71; TransmogConstantsDocumentation.lua:13-26.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[test]
fn wardrobe_set_hover_projects_inventory_type_to_set_slot() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_Collections"],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_Collections"));
            env.exec(r#"
                local parent = CreateFrame("Frame")
                function parent:SetAppearanceTooltip(item) self.slot = item.transmogSlot end
                local holder = CreateFrame("Frame", nil, parent)
                local item = CreateFrame("Frame", nil, holder)
                item.New = item:CreateTexture()
                item.New:Hide()
                for _, case in ipairs({{1, 1}, {3, 2}, {20, 4}}) do
                    item.invType = case[1]
                    WardrobeSetsDetailsItemMixin.OnEnter(item)
                    assert(parent.slot == case[2])
                end
            "#).unwrap();
        },
    );
}
