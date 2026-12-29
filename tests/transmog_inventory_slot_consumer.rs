//! `C_Transmog.GetSlotForInventoryType` through the original `WardrobeSetsDetailsItemMixin:OnEnter`.
//! Answer 462: the argument is `Enum.InventoryType + 1`, the result an inventory slot from 1.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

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
                local types = Enum.InventoryType
                local cases = {
                    {types.IndexHeadType, 1}, {types.IndexShoulderType, 3}, {types.IndexRobeType, 5},
                    {types.IndexCloakType, 15}, {types.IndexRangedType, 16}, {types.IndexShieldType, 17},
                    {types.IndexThrownType, 0}, {types.IndexRangedrightType, 16},
                }
                for _, case in ipairs(cases) do
                    item.invType = case[1] + 1
                    WardrobeSetsDetailsItemMixin.OnEnter(item)
                    assert(parent.slot == case[2], case[1])
                end
            "#).unwrap();
        },
    );
}
