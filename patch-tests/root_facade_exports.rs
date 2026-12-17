use wow_ui_sim_facade::iced_app;

#[test]
fn root_facade_exports_iced_app_module() {
    let _ = std::any::type_name::<iced_app::LayoutCache>();
}

#[cfg(feature = "gui")]
#[test]
fn root_facade_exports_iced_entry_points() {
    use wow_ui_sim_facade::{DebugOptions, run_iced_ui};

    let _: Option<DebugOptions> = None;
    let _ = run_iced_ui;
}
