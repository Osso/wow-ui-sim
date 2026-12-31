use super::*;

mod catalog;
mod era;
mod forever;
mod mists;
mod retail;
mod wrath;

pub(in crate::lua_api::state) fn default_lfg_category_info()
-> std::collections::HashMap<i32, LfgCategoryInfo> {
    catalog::active().category_info()
}

pub(in crate::lua_api::state) fn default_lfg_activity_groups() -> Vec<LfgActivityGroupInfo> {
    catalog::active().activity_groups()
}

pub(in crate::lua_api::state) fn default_lfg_activities() -> Vec<LfgActivityInfo> {
    catalog::active().activity_infos()
}

pub(in crate::lua_api::state) fn default_lfd_dungeons() -> Vec<LfdDungeonInfo> {
    catalog::active().dungeon_infos()
}
