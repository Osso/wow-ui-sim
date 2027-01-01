pub use sim_base::toc::ActiveSelection;
pub use sim_base::toc::TocFile;
pub const ACTIVE_INTERFACE_VERSION: u32 = crate::client_profile::ACTIVE_INTERFACE_VERSION;

pub fn addon_loads_as_blizzard_code(
    folder_name: Option<&str>,
    allow_load: bool,
    use_secure_env: bool,
) -> bool {
    sim_toc::addon_loads_as_blizzard_code::<ActiveSelection>(
        folder_name,
        allow_load,
        use_secure_env,
    )
}
