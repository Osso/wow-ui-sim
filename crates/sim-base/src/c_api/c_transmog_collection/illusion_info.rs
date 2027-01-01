pub use crate::lua_api::state_types::data::transmog_collection_types::IllusionInfo;

#[cfg(feature = "retail-12-0-5")]
impl IllusionInfo {
    pub fn is_in_category(&self, category: u32) -> bool {
        self.category.is_none_or(|own| own == category)
    }
}
