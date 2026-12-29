//! `C_Transmog.GetSlotForInventoryType` through the original `WardrobeSetsDetailsItemMixin:OnEnter`.
//! Answer 462: the argument is `Enum.InventoryType + 1`, the result an inventory slot from 1.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists"
))]

/// Answer 463: the order of each inventory type, and the arguments at the limits.
#[test]
fn inventory_type_sort_order_has_the_native_values_and_limits() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local orders = {
            [0] = 0, 10, 11, 12, 0, 14, 18, 19, 20, 16, 17, 21, 22, 4, 6, 5, 13, 1, 0, 15,
            14, 2, 3, 7, 0, 8, 5, 0, 9,
        }
        assert(#orders == 28)
        for inventoryType = 0, 28 do
            assert(EJ_GetInvTypeSortOrder(inventoryType + 1) == orders[inventoryType], inventoryType)
        end
        for argument = 30, 35 do
            assert(EJ_GetInvTypeSortOrder(argument) == 0, argument)
        end
        for _, argument in ipairs({-1, 0, 36}) do
            assert(select("#", EJ_GetInvTypeSortOrder(argument)) == 0, argument)
        end
        assert(not pcall(EJ_GetInvTypeSortOrder, {}))
        assert(not pcall(EJ_GetInvTypeSortOrder))
        "##,
    )
    .unwrap();
}

#[cfg(not(feature = "client-mists"))]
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
