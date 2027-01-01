pub mod client_info;
pub mod companions;
pub mod cursor_model;
pub mod math_extensions;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod neighborhood_invites;
pub mod protected_globals;
pub mod shapeshift;
pub mod stdlib_arguments;
#[cfg(feature = "client-wrath")]
pub mod wrath_barber_shop;
