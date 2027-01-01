pub mod option_actions;
pub use option_actions::GossipOptionActions;

#[derive(Debug, Clone, Default)]
pub struct GossipPresentation {
    pub force: bool,
    pub custom_description: Option<String>,
    pub completed_description: Option<String>,
}
