//! Explicit host inputs for the Retail/PTR/Forever pet-battle UI projection.
//! INFERRED model boundary; empty data is not a generated battle or server reply.
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetBattleRuntime {
    pub is_wild: bool,
    pub duel_eligible_pairs: std::collections::HashSet<(String, String)>,
    pub qualities: HashMap<(i32, i32), u8>,
    pub abilities: HashMap<i32, PetBattleAbility>,
    /// Supplied turn index by (ability ID, proc type).
    pub ability_proc_turns: HashMap<(i32, i32), i32>,
    pub ability_states: HashMap<(i32, i32, i32), PetBattleAbilityState>,
    pub auras: HashMap<(i32, i32), Vec<PetBattleAura>>,
    pub parser_states: BTreeMap<String, i32>,
    /// INFERRED host-supplied battle observations (owner, slot, stateID).
    pub state_values: HashMap<(i32, i32, i32), i32>,
    pub turn_time_remaining: f64,
    pub turn_time: f64,
    pub waiting_on_opponent: bool,
    pub forfeit_penalty: i32,
    pub player_trap_ability_id: Option<i32>,
    pub matchmaking: PetBattleMatchmaking,
    pub selected_action: Option<(i32, Option<i32>)>,
    /// INFERRED R88g9 (native evidence pending): supplied labels; collection shape is UNKNOWN.
    pub effect_names: Vec<String>,
    /// INFERRED R88g9 (native evidence pending): supplied action checks for UI predicates.
    pub player_trap_state: u8,
    pub trap_error: i32,
    pub action_available: bool,
    pub local_team_present: bool,
    pub local_team_skip_blocking: bool,
    pub local_team_should_select: bool,
    /// INFERRED R88f.D.45, R88g9 (native evidence pending): opposite team's NPC marker.
    pub opponent_is_npc: bool,
    pub requests: Vec<PetBattleRequest>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetBattleAbility {
    pub name: String,
    pub icon: i32,
    pub max_cooldown: i32,
    pub description: String,
    pub num_turns: i32,
    pub pet_type: i32,
    pub no_strong_weak_hints: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetBattleAbilityState {
    pub usable: bool,
    pub cooldown: i32,
    pub lockdown: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PetBattleAura {
    pub ability_id: i32,
    pub instance_id: i32,
    pub turns_remaining: i32,
    pub is_buff: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetBattleMatchmaking {
    /// Native state encoding from R88f.D.63, not Enum.PetBattleQueueStatus.
    pub status: u8,
    /// Host-supplied second return; units UNKNOWN on PTR.
    pub estimated_time: i32,
    /// Retail/Forever publish this host integer multiplied by 0.001;
    /// PTR passes the host integer through unchanged (units UNKNOWN).
    pub queued_time_ms: i32,
    pub can_accept: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PetBattleRequest {
    StartMatchmaking,
    AcceptMatch,
    StopMatchmaking,
    DeclineMatch,
    CancelDuel,
    StartDuel { unit: String, exact_match: bool },
    AcceptDuel,
    ReportPet(i32),
    ReportUnit(String),
}

impl PetBattleRuntime {
    /// Drain requests for the embedding host; recording is not a server acknowledgement.
    pub fn take_requests(&mut self) -> Vec<PetBattleRequest> {
        std::mem::take(&mut self.requests)
    }
}
