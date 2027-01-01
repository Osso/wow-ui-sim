#[path = "xml_frame/finalize.rs"]
pub mod finalize;
#[path = "xml_frame/preparation.rs"]
pub mod preparation;
#[path = "xml_frame/secure_mixin.rs"]
pub mod secure_mixin;
#[path = "xml_frame/setup.rs"]
pub mod setup;

/// Resolve a cached intrinsic declaration for tags not already mapped as intrinsics.
pub(super) fn registered_intrinsic_tag(tag: &'static str) -> Option<&'static str> {
    crate::xml::get_template(tag)
        .filter(|template| template.frame.intrinsic == Some(true))
        .map(|_| tag)
}

pub fn fast_create_frame_profile_report() -> Option<String> {
    setup::fast_create_frame_profile_report()
}

pub fn fast_create_frame_profile_body_report() -> Option<String> {
    setup::fast_create_frame_profile_body_report()
}
