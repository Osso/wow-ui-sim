use rilua::LuaResult;

pub fn rewards_shop_mirror(cvars: &crate::cvars::CVarStorage) -> LuaResult<bool> {
    cvars
        .get_server_mirrored_bool("rewardsShopEnabled")
        .ok_or_else(|| rilua::runtime_error("missing-input: PTR rewardsShopEnabled mirror"))
}
