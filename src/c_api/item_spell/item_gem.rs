#[cfg(feature = "client-wrath")]
pub(crate) use sim_items::c_api::item_spell::item_gem::get_item_gem;
#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn gem_ids_are_available_from_each_socket_even_before_item_data_loads() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local link = 'item:211993:7:22459:23094:0:0:0:0:80:70:0:12:0'
        assert(C_Item.GetItemGemID(link, 1) == 22459)
        assert(C_Item.GetItemGemID(link, 2) == 23094)
        assert(select('#', C_Item.GetItemGemID(link, 3)) == 0)
        assert(C_Item.GetItemGemID('item:211993:0:999999', 1) == 999999)
    "#,
        )
        .unwrap();
}
