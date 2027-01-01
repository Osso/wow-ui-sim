//! The NPC behind the open interaction window: the one source of the `npc` and `questnpc`
//! units. See `docs/specs/interaction-npc.md`.
use super::globals::enum_data::PLAYER_INTERACTION_TYPE;
use super::sim_substates::TradeState;
use super::state::SimState;

/// An NPC that the host names for a type of interaction.
#[derive(Clone, Debug)]
pub struct NpcIdentity {
    pub name: String,
    pub creature_id: u32,
}

/// The name of the NPC of each interaction type that the host did not name. The client has
/// no creature names. A type that is not here has no `npc` without a name from the host.
const ROLES: [(&str, &str); 12] = [
    ("QuestGiver", "Quest Giver"),
    ("Merchant", "Merchant"),
    ("TaxiNode", "Flight Master"),
    ("Trainer", "Trainer"),
    ("Banker", "Banker"),
    ("SpiritHealer", "Spirit Healer"),
    ("BlackMarketAuctioneer", "Black Market Auctioneer"),
    ("GarrRecruitment", "Headhunter"),
    ("ContributionCollector", "Contribution Collector"),
    ("ChromieTime", "Chromie"),
    ("ItemUpgrade", "Item Upgrader"),
    ("GuildRename", "Guild Registrar"),
];

pub fn interaction_type(name: &str) -> Option<i32> {
    let position = PLAYER_INTERACTION_TYPE
        .1
        .iter()
        .position(|entry| *entry == name)?;
    i32::try_from(position).ok()
}

fn role(interaction: i32) -> Option<&'static str> {
    let kind = PLAYER_INTERACTION_TYPE
        .1
        .get(usize::try_from(interaction).ok()?)?;
    ROLES
        .iter()
        .find(|(name, _)| name == kind)
        .map(|(_, role)| *role)
}

/// The NPC or player of the open interaction, stored when it opens.
#[derive(Clone, Debug)]
pub struct CurrentNpc {
    pub interaction: i32,
    pub name: String,
    pub guid: Option<String>,
}

const TRADE_PARTNER: i32 = 1;
const GOSSIP: i32 = 3;
const QUEST_GIVER: i32 = 4;

impl SimState {
    fn npc_of(&self, interaction: i32) -> Option<NpcIdentity> {
        let named = self.interaction_npcs.get(&interaction).cloned();
        named.or_else(|| {
            Some(NpcIdentity {
                name: role(interaction)?.into(),
                creature_id: 0,
            })
        })
    }

    /// VERIFIED (answer 654): all interactions share one `npc`; a new one replaces it.
    fn meet(&mut self, interaction: i32, npc: Option<NpcIdentity>) {
        self.current_npc = npc.map(|npc| CurrentNpc {
            interaction,
            guid: Some(format!("Creature-0-0-0-0-{}-0000000001", npc.creature_id)),
            name: npc.name,
        });
    }

    /// VERIFIED (answer 654): only the close of the matching interaction clears the `npc`.
    fn leave(&mut self, interaction: i32) {
        self.current_npc
            .take_if(|npc| npc.interaction == interaction);
    }

    pub(crate) fn open_interaction(&mut self, interaction: i32) {
        self.active_player_interactions.insert(interaction);
        self.meet(interaction, self.npc_of(interaction));
    }

    /// Returns whether the interaction was open. Callers send the close events after it.
    pub(crate) fn end_interaction(&mut self, interaction: i32) -> bool {
        self.leave(interaction);
        self.active_player_interactions.remove(&interaction)
    }

    /// Gossip has the NPC of the quest giver, but no `questnpc`.
    pub(crate) fn open_gossip_npc(&mut self) {
        self.quest_npc = None;
        self.meet(GOSSIP, self.npc_of(QUEST_GIVER));
    }

    pub(crate) fn end_gossip_npc(&mut self) {
        self.leave(GOSSIP);
    }

    /// The quest window has both units.
    pub(crate) fn open_quest_npc(&mut self) {
        self.meet(QUEST_GIVER, self.npc_of(QUEST_GIVER));
        self.quest_npc = self.current_npc.clone();
    }

    pub(crate) fn end_quest_npc(&mut self) {
        self.leave(QUEST_GIVER);
        self.quest_npc = None;
    }

    /// Ends the talk with a quest giver: its gossip, its quest window and both units.
    pub(crate) fn end_quest_giver(&mut self) {
        self.end_gossip_npc();
        self.end_quest_npc();
        self.gossip.end_npc();
    }

    /// A trade with the token `npc` keeps the name and GUID of the present `npc`.
    pub(crate) fn open_trade(&mut self, trade: TradeState) {
        let present = self.current_npc.take();
        self.current_npc = if trade.target.eq_ignore_ascii_case("npc") {
            present.map(|npc| CurrentNpc {
                interaction: TRADE_PARTNER,
                ..npc
            })
        } else {
            Some(CurrentNpc {
                interaction: TRADE_PARTNER,
                name: trade.target.clone(),
                guid: trade.target_guid.clone(),
            })
        };
        self.active_trade = Some(trade);
    }

    pub(crate) fn close_trade(&mut self) -> Option<TradeState> {
        self.leave(TRADE_PARTNER);
        self.active_trade.take()
    }
}
