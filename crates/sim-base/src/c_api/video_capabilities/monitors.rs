/// The client reports no name for a monitor with this name.
pub const UNNAMED: &str = "Generic PnP Monitor";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphicsMonitor {
    pub name: String,
    pub primary: bool,
}

/// Scenario: a host with one monitor.
pub(super) fn single_monitor() -> Vec<GraphicsMonitor> {
    vec![GraphicsMonitor {
        name: UNNAMED.into(),
        primary: true,
    }]
}
