pub(crate) use sim_social::c_api::c_mythic_plus::affix_name;
pub(crate) use sim_social::c_api::c_mythic_plus::register_mythic_plus_surface;
use sim_social::c_api::c_mythic_plus::set_display_season_expansion;
use sim_social::c_api::c_mythic_plus::set_display_season_id;
use sim_social::c_api::c_mythic_plus::set_title_season;
use sim_social::c_api::c_mythic_plus::uses_tracked_season_maps;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod score_links;
use crate::lua_bridge::TableBuilder;
use rilua::LuaResult;

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wowforever")]
    let builder = super::c_dungeon_score_rarity::register_admin(builder)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = score_links::register_admin(builder)?;
    if uses_tracked_season_maps() {
        builder
            .set_function("SetCurrentDisplaySeasonID", set_display_season_id)?
            .set_function(
                "SetCurrentDisplaySeasonExpansion",
                set_display_season_expansion,
            )?
            .set_function("SetMythicPlusTitleSeason", set_title_season)
    } else {
        Ok(builder)
    }
}
