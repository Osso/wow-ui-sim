pub use crate::lua_api::state_types::data::transmog_collection_types::IllusionInfo;

#[cfg(feature = "retail-12-0-5")]
impl IllusionInfo {
    pub(crate) fn is_in_category(&self, category: u32) -> bool {
        self.category.is_none_or(|own| own == category)
    }
}

#[cfg(any(feature = "retail-12-0-5", collections_api))]
pub(crate) fn write_illusion_fields(
    state: &mut rilua::vm::state::LuaState,
    row: rilua::Val,
    record: &IllusionInfo,
) {
    use crate::lua_api::methods::table_set;
    use rilua::Val;
    for (key, value) in [
        ("visualID", record.visual_id),
        ("sourceID", record.source_id),
        ("icon", record.icon),
    ] {
        table_set(state, row, key, Val::Num(f64::from(value)));
    }
    for (key, value) in [
        ("isCollected", record.is_collected),
        ("isUsable", record.is_usable),
        ("isHideVisual", record.is_hide_visual),
    ] {
        table_set(state, row, key, Val::Bool(value));
    }
}
