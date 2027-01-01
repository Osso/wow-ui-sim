//! Requests of the housing windows to the housing service, and their local refusals.
//!
//! Evidence: clean-room answer 508, A1 to A7. The host is the service: it reads
//! `HousingServiceState::requests` and supplies the state that a reply shows.

use super::catalog::HousingCatalogEntryVariantID;
use super::dye_preview::SavedDyes;
use super::layout_rooms::RoomChange;
use super::neighborhood_roster::RosterChange;
use super::plot_purchase::PlotDeal;
use super::room_requests::RoomRequest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HousingRequest {
    CreateGuildNeighborhood(String),
    CreateCharter(String),
    EditCharter(String),
    RenameNeighborhood(String),
    ConfirmCharter,
    /// The target is empty without a different player as target.
    RequestSignature(String),
    SignCharter(String),
    AcceptOwnership(String),
    DeclineOwnership(String),
    DeclineInvitation,
    Travel {
        home: bool,
        neighborhood: String,
        house: String,
        plot: i32,
    },
    LeaveHouse,
    RelinquishHouse(String),
    OwnedHouses {
        player: Option<String>,
        friend: Option<i32>,
        guild_member: bool,
    },
    FriendNeighborhoods(i32),
    InvitePlayer(String),
    CancelInvite(String),
    /// The neighborhood of the open cornerstone.
    PurchasePlot(String),
    MoveHouse {
        neighborhood: String,
        plot: i32,
    },
    /// The plot of the resident.
    EvictPlayer(i32),
    PromoteToManager(String),
    DemoteToResident(String),
    TransferOwnership(String),
    ThemeOfRoom {
        room: String,
        theme: i32,
    },
    WallpaperOfRoom {
        room: String,
        texture: i32,
    },
    DoorType {
        room: String,
        component: i32,
        door_type: i32,
    },
}

#[derive(Clone, Debug)]
pub enum Reply {
    CurrentHouse,
    Characters,
    Invited,
    InviteCancelled(String),
    OpenInvites,
    DyesSaved(SavedDyes),
    DecorPlaced(HousingCatalogEntryVariantID),
    PreviewPromoted(HousingCatalogEntryVariantID),
    Plot(PlotDeal),
    Roster(RosterChange),
    Room(RoomChange),
    RoomComponents(RoomRequest),
}

#[derive(Clone, Debug, Default)]
pub struct HousingServiceState {
    pub requests: Vec<HousingRequest>,
    /// The neighborhood whose ownership another player offers to this one.
    pub ownership_offer: Option<String>,
    /// The players with an open invitation to the neighborhood.
    pub open_invites: Vec<String>,
    /// `Enum.HousingResult` of the replies to plot, roster and room requests; 0 accepts them.
    pub result: u8,
    pub replies: Vec<Reply>,
}
