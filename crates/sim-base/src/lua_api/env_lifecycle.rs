use super::state::SimState;

pub enum SessionLifecycle {
    Active,
    Incomplete(String),
    /// The addon data that the completed session did not save.
    Finished(Option<String>),
}

impl SimState {
    pub fn mark_addon_initialization_failed(
        &mut self,
        addon: impl Into<String>,
        message: impl Into<String>,
    ) {
        self.addon_initialization_failures
            .insert(addon.into(), message.into());
    }

    pub fn mark_addon_initialized(&mut self, addon: &str) {
        self.addon_initialization_failures.remove(addon);
    }

    pub fn record_addon_initialization_errors_since(&mut self, first_record: usize) {
        let errors: Vec<_> = self
            .lua_error_records
            .iter()
            .skip(first_record)
            .cloned()
            .collect();
        for error in errors {
            match error.addon_name {
                Some(addon) if addon != "__BuiltIn" => {
                    self.mark_addon_initialization_failed(addon, error.message);
                }
                _ => {
                    self.session_lifecycle = SessionLifecycle::Incomplete(format!(
                        "UI initialization callback failed: {}",
                        error.message
                    ));
                }
            }
        }
    }
}
