#[cfg(feature = "fullscreen-browser-close")]
pub mod c_browser;
pub mod c_fog_of_war;
pub mod c_glue;
pub mod c_login;
pub mod c_map_api;
pub mod c_model_info;
pub mod c_nameplate;
#[cfg(feature = "retail-12-0-5")]
pub mod c_photo_sharing_service;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_report_screenshot;
pub mod c_ui;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod character_create_aux_models;
