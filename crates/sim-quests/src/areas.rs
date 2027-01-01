#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wrath")))]
pub(crate) use sim_base::areas::area_name;
#[cfg(feature = "retail-12-1-5")]
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::areas::area_name;
pub(crate) use sim_base::areas::place;
