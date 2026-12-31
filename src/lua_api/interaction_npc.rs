//! The NPC behind the open interaction window: the one source of the `npc` and `questnpc`
//! units. See `docs/specs/interaction-npc.md`.
use super::globals::enum_data::PLAYER_INTERACTION_TYPE;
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

    fn quest_giver(&self) -> Option<NpcIdentity> {
        self.npc_of(interaction_type("QuestGiver")?)
    }

    /// The `npc` unit. VERIFIED (answer 654): all interactions share one, and it is gone
    /// before the close events. With several windows open the later type wins; gossip,
    /// which leads to the others, comes last.
    pub(crate) fn interaction_npc(&self) -> Option<NpcIdentity> {
        let merchant = interaction_type("Merchant").filter(|_| self.merchant_frame_open);
        let open = self.active_player_interactions.iter().copied();
        merchant
            .and_then(|merchant| self.npc_of(merchant))
            .or_else(|| {
                let of_type = |kind| Some((kind, self.npc_of(kind)?));
                Some(open.filter_map(of_type).max_by_key(|(kind, _)| *kind)?.1)
            })
            .or_else(|| {
                let talks = self.gossip.active || self.quest_window_is_open();
                self.quest_giver().filter(|_| talks)
            })
    }

    /// The `questnpc` unit. VERIFIED (answer 654): the quest window sets it, plain gossip
    /// does not.
    pub(crate) fn quest_npc(&self) -> Option<NpcIdentity> {
        self.quest_giver().filter(|_| self.quest_window_is_open())
    }

    #[cfg(not(feature = "client-wrath"))]
    fn quest_window_is_open(&self) -> bool {
        super::globals::real::quest_giver::is_open(self)
    }

    /// Gap: the Wrath quest window has no state of its own.
    #[cfg(feature = "client-wrath")]
    fn quest_window_is_open(&self) -> bool {
        self.gossip.active
    }

    /// The name of the `npc` unit: also the partner of a trade.
    pub(crate) fn npc_name(&self) -> Option<String> {
        let partner = self.active_trade.as_ref().map(|trade| &trade.target);
        partner
            .filter(|target| !target.eq_ignore_ascii_case("npc"))
            .cloned()
            .or_else(|| Some(self.interaction_npc()?.name))
    }
}
