//! Medal limits of the Mists challenge maps, clean-room answers 283 and 284.
//! The getters take an instance map ID and have no fallback to the challenge ID.
use super::ChallengeState;
use crate::lua_api::state::MythicPlusRun;

/// Fields 4 and 7 to 11 of a `MapChallengeMode` record.
#[derive(Debug, Clone, Copy, Default)]
pub struct MedalLimits {
    pub count: i32,
    /// `CriteriaCount`: slowest limit first.
    pub seconds: [i32; 5],
}

impl MedalLimits {
    pub fn map_times(&self) -> &[i32] {
        let count = usize::try_from(self.count).unwrap_or(0);
        &self.seconds[..count.min(self.seconds.len())]
    }

    /// INFERRED for a run without a supplied medal: the rule of the keystone upgrade levels. All
    /// five limits count, a limit includes its own second, and the highest one that holds wins.
    fn medal(&self, run_seconds: i32) -> i32 {
        if run_seconds == 0 {
            return 0;
        }
        (1..)
            .zip(self.seconds)
            .filter(|&(_, limit)| limit >= run_seconds)
            .map(|(medal, _)| medal)
            .last()
            .unwrap_or(0)
    }
}

impl ChallengeState {
    pub fn challenge_of_map(&self, map_id: i32) -> Option<i32> {
        let mut maps = self.maps.iter();
        maps.find(|(_, map)| map.map_id == map_id)
            .map(|(&challenge_id, _)| challenge_id)
    }

    /// The limits of an instance map; no medals without a record.
    pub fn limits_of_map(&self, map_id: i32) -> MedalLimits {
        self.challenge_of_map(map_id)
            .and_then(|challenge_id| self.medal_limits.get(&challenge_id))
            .copied()
            .unwrap_or_default()
    }

    /// The medal of a run: supplied data of the server, else calculated from the limits.
    pub fn medal_of_run(&self, run: &MythicPlusRun) -> i32 {
        run.medal.unwrap_or_else(|| {
            self.medal_limits
                .get(&run.map_challenge_mode_id)
                .map_or(0, |limits| limits.medal(run.duration_sec))
        })
    }
}
