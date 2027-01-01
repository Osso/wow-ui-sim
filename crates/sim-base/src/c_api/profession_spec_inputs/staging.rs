//! INFERRED R88h119: profession specialization editing begins with a per-config
//! baseline of supplied path ranks. StageConfig is idempotent while editing;
//! changes remain visible until the user commits or rolls back that config.
use super::ProfessionSpecInputs;
use std::collections::HashMap;

type Ranks = HashMap<i32, i32>;
impl ProfessionSpecInputs {
    fn current_ranks(&self, config: i32) -> Ranks {
        self.path_ranks_by_config
            .iter()
            .filter_map(|(&(path, id), ranks)| (id == config).then_some((path, ranks.current)))
            .collect()
    }
    #[cfg(modern_retail_api)]
    fn has_config(&self, config: i32) -> bool {
        self.trait_config_ids.contains(&config)
            || self
                .skill_lines
                .iter()
                .any(|entry| entry.config_id == config)
    }
    #[cfg(modern_retail_api)]
    pub fn stage(&mut self, config: i32) -> bool {
        if !self.has_config(config) {
            return false;
        }
        if !self.staged_baselines.contains_key(&config) {
            let ranks = self.current_ranks(config);
            self.staged_baselines.insert(config, ranks);
        }
        true
    }
    pub fn has_staged_path_changes(&self, config: i32) -> Option<bool> {
        self.staged_baselines
            .get(&config)
            .map(|baseline| *baseline != self.current_ranks(config))
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub fn can_refund_path(&self, path: i32, config: i32) -> bool {
        let Some(baseline) = self.staged_baselines.get(&config) else {
            return false;
        };
        self.path_ranks_by_config
            .get(&(path, config))
            .is_some_and(|ranks| ranks.current > baseline.get(&path).copied().unwrap_or_default())
    }
    #[cfg(modern_retail_api)]
    pub fn commit(&mut self, config: i32) -> bool {
        if !self.staged_baselines.contains_key(&config) {
            return false;
        }
        let current = self.current_ranks(config);
        self.staged_baselines.insert(config, current);
        true
    }
    #[cfg(modern_retail_api)]
    pub fn rollback(&mut self, config: i32) -> bool {
        let Some(baseline) = self.staged_baselines.get(&config) else {
            return false;
        };
        for (&(path, id), ranks) in &mut self.path_ranks_by_config {
            if id == config {
                ranks.current = baseline.get(&path).copied().unwrap_or(0);
            }
        }
        true
    }
}
