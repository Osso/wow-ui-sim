//! No native CVar profile data is supplied for other client profiles.

pub static CVARS: phf::Map<&'static str, crate::CvarProfile> = phf::phf_map! {};
