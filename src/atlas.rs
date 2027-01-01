//! Atlas lookup by element name.
//!
//! The generated tables have one entry for each element name, and a `hires:`
//! entry where the element has other art for high resolution. As in the client,
//! the name of an atlas member finds nothing.

pub use crate::atlas_data::{
    ATLAS_DB, AtlasInfo, AtlasLookup, AtlasSliceInfo, AtlasSliceMode, get_atlas_slice_info,
};
pub use crate::atlas_elements::{atlas_elements, get_atlas_name_by_element_id};
#[cfg(modern_retail_api)]
pub use sim_frames::atlas::atlas_id_of_element;
pub use sim_frames::atlas::find_atlas_element;
pub use sim_frames::atlas::get_atlas_info;
pub use sim_frames::atlas::get_nine_slice_atlas_info;
pub use sim_frames::atlas::get_render_atlas_info;
pub use sim_frames::atlas::get_render_atlas_info_with;
pub use sim_frames::atlas::prefer_hires_atlases;
pub use sim_frames::atlas::set_prefer_hires_atlases;

pub use sim_widget::atlas::{NineSliceAtlasInfo, NineSlicePiece};
