//! Only equipment with a visible model opens the original dressing room of Wrath, Era and
//! Anniversary; on Mists every item with an inventory type (clean-room answer 162, point 1).
#![cfg(any(classic_client_api, feature = "client-wrath"))]

use crate::common::panel_fixtures::recorded_lua_errors;

#[cfg(classic_client_api)]
use crate::classic_bags_bank::classic_env as dress_up_env;
#[cfg(feature = "client-wrath")]
use crate::common::action_bar_fixture::wrath_env as dress_up_env;

#[test]
fn an_item_link_opens_the_dressing_room_only_for_dressable_items() {
    let env = dress_up_env();
    let errors_before = recorded_lua_errors(&env);
    let has_type_rule = cfg!(feature = "client-mists");
    env.exec(&format!("HAS_TYPE_RULE = {has_type_rule}"))
        .unwrap();
    env.exec(
        r#"
        local function opens(item)
            HideUIPanel(DressUpFrame)
            DressUpItemLink('item:' .. item)
            return DressUpFrame:IsShown()
        end
        assert(opens(19019), 'Thunderfury is a weapon')
        assert(opens(38), "Recruit's Shirt")
        assert(opens(17713) == HAS_TYPE_RULE, 'Blackstone Ring')
        assert(opens(18404) == HAS_TYPE_RULE, 'Onyxia Tooth Pendant')
        assert(opens(4500) == HAS_TYPE_RULE, "Traveler's Backpack")
        assert(not opens(2840), 'Copper Bar')
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), errors_before);
}

#[cfg(classic_client_api)]
#[test]
fn the_dressable_query_reads_ids_links_and_names_of_owned_items() {
    let env = dress_up_env();
    env.exec(
        r#"
        A_Admin.ClearBags()
        assert(C_Item.IsDressableItem('Thunderfury, Blessed Blade of the Windseeker') == false)
        A_Admin.AddBagItem(0, 1, 19019, 1)
        assert(C_Item.IsDressableItem('Thunderfury, Blessed Blade of the Windseeker') == true)
        assert(C_Item.IsDressableItem(19019) == true)
        assert(C_Item.IsDressableItem(C_Container.GetContainerItemLink(0, 1)) == true)
        assert(C_Item.IsDressableItem(99999999) == false)
        assert(not pcall(C_Item.IsDressableItem))
        "#,
    )
    .unwrap();
}

/// `Classic/DressUpFrames.xml:202` draws the weapons again when the window closes.
#[cfg(classic_client_api)]
#[test]
fn the_dressing_room_forgets_sheathed_weapons_when_it_closes() {
    let env = dress_up_env();
    let errors_before = recorded_lua_errors(&env);
    env.exec(
        r#"
        DressUpItemLink('item:19019')
        local model = DressUpModelFrame
        assert(model:GetObjectType() == 'DressUpModel')
        assert(model:GetSheathed() == false)
        model:SetSheathed(true)
        assert(model:GetSheathed() == true)
        HideUIPanel(DressUpFrame)
        assert(model:GetSheathed() == false)
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), errors_before);
}
