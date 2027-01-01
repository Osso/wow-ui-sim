//! Retail LFG reward writer from R88n.4/.4a/.4b (12.1.5.70688).
//! Host decoding is explicit: no public packet identity or wire decoder is implied.

use crate::client_profile::ACTIVE;
use crate::lua_api::state::{LfgTooltipRewardGroup, SimState};

/// Enclosing decoded host message, not a JamLFGLockListSlot array element.
/// UNKNOWN transport identity, decoder and other clear routes stay unmodeled.
#[derive(Clone, Debug, Default)]
pub struct DecodedLfgRewardMessage {
    pub groups: Vec<LfgTooltipRewardGroup>,
}

pub fn rebuild_reward_groups(sim: &mut SimState, message: DecodedLfgRewardMessage) {
    sim.lfg_tooltip_rewards_ready = false;
    sim.lfg_tooltip_reward_groups.clear();
    for incoming in message.groups {
        replace_reward_group(&mut sim.lfg_tooltip_reward_groups, incoming);
    }
    sim.lfg_tooltip_rewards_ready = true;
}

fn replace_reward_group(groups: &mut Vec<LfgTooltipRewardGroup>, incoming: LfgTooltipRewardGroup) {
    if let Some(index) = groups.iter().position(|group| {
        group.dungeon_id == incoming.dungeon_id && group.dungeon_type_id == incoming.dungeon_type_id
    }) {
        groups[index] = incoming;
    } else {
        groups.push(incoming);
    }
}

pub fn retail_writer_enabled() -> bool {
    ACTIVE.uses_retail_model()
}
