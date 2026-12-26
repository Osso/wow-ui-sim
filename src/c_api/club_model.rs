//! Club membership state. IDs are opaque strings, never roster positions.
//! INFERRED: string token representation; cached docs name an opaque type but do
//! not prescribe its Lua representation. Numeric selectors are not retained.
use std::collections::{BTreeMap, BTreeSet};

use crate::lua_api::state::GuildMember;
use crate::lua_api::state_types::WorldState;

pub const OWNER: u8 = 1;
pub const LEADER: u8 = 2;
pub const MODERATOR: u8 = 3;
pub const MEMBER: u8 = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub role: u8,
    pub presence: u8,
    pub is_self: bool,
    pub note: String,
    pub guild_rank: Option<i32>,
    pub guild_rank_name: Option<String>,
    pub level: Option<i32>,
    pub class_id: Option<i32>,
    pub race: Option<i32>,
    pub zone: Option<String>,
    pub guid: Option<String>,
}

impl Member {
    pub fn new(id: &str, name: &str, role: u8, is_self: bool) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            role,
            presence: 1,
            is_self,
            note: String::new(),
            guild_rank: None,
            guild_rank_name: None,
            level: None,
            class_id: None,
            race: None,
            zone: None,
            guid: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Invitation {
    pub id: String,
    pub invitee: Member,
    pub inviter_id: String,
}

/// Supplied stream snapshot owned by its club, not a separate unread store.
#[derive(Clone, Debug)]
pub struct Stream {
    pub id: u64,
    pub name: String,
    pub subject: String,
    pub stream_type: u8,
    pub leaders_and_moderators_only: bool,
    pub creation_time: u64,
    /// No supplied preference means no notification-setting row, not All.
    pub notification_filter: Option<u8>,
    /// Documented nil/current marker; Some(time) means the stream is unread.
    pub last_read_time: Option<u64>,
}

impl Stream {
    // Existing simulator guild stream descriptors; no notification preference or
    // unread marker is fabricated when projecting the legacy roster initially.
    fn guild_streams() -> Vec<Self> {
        [
            (1, "Guild", "General guild chat", false),
            (2, "Officer", "Officer chat", true),
        ]
        .into_iter()
        .map(|(id, name, subject, officers_only)| Self {
            id,
            name: name.into(),
            subject: subject.into(),
            stream_type: id as u8,
            leaders_and_moderators_only: officers_only,
            creation_time: 1_700_000_000_000_000,
            notification_filter: None,
            last_read_time: None,
        })
        .collect()
    }
}

#[derive(Clone, Debug)]
pub struct Club {
    pub id: String,
    pub name: String,
    pub description: String,
    pub club_type: u8,
    pub avatar_id: u32,
    pub members: Vec<Member>,
    /// Server-supplied candidates; sending an invitation never invents membership.
    pub candidates: BTreeMap<String, Member>,
    pub invitations: Vec<Invitation>,
    pub streams: Vec<Stream>,
}

impl Club {
    pub fn self_member(&self) -> Option<&Member> {
        self.members.iter().find(|member| member.is_self)
    }

    pub fn member(&self, id: &str) -> Option<&Member> {
        self.members.iter().find(|member| member.id == id)
    }

    pub fn member_mut(&mut self, id: &str) -> Option<&mut Member> {
        self.members.iter_mut().find(|member| member.id == id)
    }

    // INFERRED role policy: owner manages all lower roles; leader manages moderators
    // and members; moderator manages members. Guild club management stays denied:
    // guild ranks are not community roles and must not confer invented privileges.
    pub fn management_role(&self) -> Option<u8> {
        if self.club_type == 2 {
            return None;
        }
        self.self_member().map(|member| member.role)
    }

    pub fn privilege(&self, field: &str) -> bool {
        let Some(role) = self.management_role() else {
            return false;
        };
        match field {
            "canSetOwnMemberNote"
            | "canSetOwnMemberAttribute"
            | "canSetOwnPresenceLevel"
            | "canSetOwnVoiceState"
            | "canUseVoice"
            | "canCreateMessage"
            | "canDestroyOwnMessage"
            | "canEditOwnMessage"
            | "canGetInvitation"
            | "canRevokeOwnInvitation" => true,
            "canCreateStream"
            | "canDestroyStream"
            | "canSetStreamName"
            | "canSetStreamSubject"
            | "canSetStreamAccess" => super::club_changes::supports_profile() && role <= LEADER,
            "canSendInvitation"
            | "canSetOtherMemberNote"
            | "canSetOtherMemberAttribute"
            | "canRevokeOtherInvitation" => role <= MODERATOR,
            "canDestroy" | "canSetAttribute" | "canSetName" | "canSetDescription"
            | "canSetAvatar" | "canSetBroadcast" | "canSetPrivacyLevel" => role == OWNER,
            _ => false,
        }
    }

    pub fn kickable_roles(&self) -> Vec<u8> {
        self.management_role()
            .map(|role| ((role + 1)..=MEMBER).collect())
            .unwrap_or_default()
    }

    pub fn assignable_roles(&self, id: &str) -> Vec<u8> {
        let Some(actor) = self.management_role() else {
            return Vec::new();
        };
        let Some(target) = self.member(id) else {
            return Vec::new();
        };
        if actor == OWNER && !target.is_self {
            return (OWNER..=MEMBER).collect();
        }
        if target.role <= actor || target.is_self {
            return Vec::new();
        }
        ((actor + 1)..=MEMBER).collect()
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct ClubMetadata {
    pub broadcast: String,
    pub short_name: Option<String>,
    pub cross_faction: Option<bool>,
    pub opposite_faction: bool,
    pub favorite_time: Option<u64>,
    pub social_queueing: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct ClubState {
    /// Supplied incoming invitations for the active player; no rows by default.
    pub self_invitations: Vec<super::club_self_invitations::SelfInvitation>,
    pub clubs: BTreeMap<String, Club>,
    /// The key of the guild in `clubs`, as of the last [`Self::sync_guild`].
    pub(super) guild_id: Option<String>,
    pub(super) metadata: BTreeMap<String, ClubMetadata>,
    pub(super) tickets: super::club_tickets::TicketState,
    pub(super) name_result_text: BTreeMap<i32, String>,
    /// INFERRED host inputs for RequiresClubsInitialized / HasRestrictions.
    /// Restrictions deny mutations without events; queries remain available.
    pub initialized: bool,
    pub restriction_reason: u8,
    /// INFERRED host input: clubs whose account currently cannot use chat.
    pub account_muted_club_ids: BTreeSet<String>,
    /// INFERRED R88fq: club types the client allows in community flows.
    pub allowed_club_types: BTreeSet<i32>,
    /// Downloaded avatar ID to file ID mappings, indexed by club type.
    pub avatars: BTreeMap<i32, BTreeMap<u32, u32>>,
    /// Club streams currently focused by Communities.
    pub focused_streams: BTreeSet<(String, u64)>,
    /// INFERRED: transport subscriptions suspended by UnfocusAllStreams(true).
    pub unsubscribed_streams: BTreeSet<(String, u64)>,
    /// The stream whose view marker advances while focused.
    pub auto_advance_stream: Option<(String, u64)>,
    /// The single desired club presence subscription (R88h125).
    pub presence_subscription: Option<String>,
    /// INFERRED: presence subscription most recently flushed to the host transport.
    pub flushed_presence_subscription: Option<String>,
    next_id: u64,
    pub(crate) guild_message_authors: BTreeMap<String, Member>,
    pub(crate) guild_seed_author_ids: Vec<String>,
}

impl Default for ClubState {
    fn default() -> Self {
        Self {
            self_invitations: Vec::new(),
            clubs: BTreeMap::new(),
            guild_id: None,
            metadata: BTreeMap::new(),
            tickets: Default::default(),
            name_result_text: BTreeMap::new(),
            initialized: true,
            restriction_reason: 0,
            account_muted_club_ids: BTreeSet::new(),
            allowed_club_types: default_allowed_club_types(),
            avatars: BTreeMap::new(),
            focused_streams: BTreeSet::new(),
            unsubscribed_streams: BTreeSet::new(),
            auto_advance_stream: None,
            presence_subscription: None,
            flushed_presence_subscription: None,
            next_id: 0,
            guild_message_authors: BTreeMap::new(),
            guild_seed_author_ids: Vec::new(),
        }
    }
}

fn default_allowed_club_types() -> BTreeSet<i32> {
    BTreeSet::from([0, 1])
}

impl ClubState {
    pub fn allocate_id(&mut self, kind: &str) -> String {
        self.next_id += 1;
        format!("{kind}-{:016x}", self.next_id)
    }

    pub(super) fn allocate_stream_id(&mut self, club: &Club) -> u64 {
        loop {
            self.next_id += 1;
            if club.streams.iter().all(|stream| stream.id != self.next_id) {
                return self.next_id;
            }
        }
    }

    pub fn can_mutate(&self) -> bool {
        self.initialized && self.restriction_reason == 0
    }

    /// Preserve the legacy guild roster producer without exposing its indices.
    /// INFERRED: full roster name preserves projected member IDs across reordering.
    /// Supplied GUIDs are published; removal/rejoin allocates a new member ID.
    /// A new club ID keeps the members and the streams of the guild.
    pub fn sync_guild(&mut self, world: &WorldState) {
        let guild = world.guild_club_id().zip(world.guild_name.as_deref());
        let old = self.take_guild(guild);
        let Some((id, name)) = guild else {
            return;
        };
        self.guild_id = Some(id.into());
        let is_initial = old.is_none();
        let (old_members, streams) = match old {
            Some(club) => (club.members, club.streams),
            None => (Vec::new(), Stream::guild_streams()),
        };
        let members = self.project_guild_members(&world.guild_members, old_members, is_initial);
        self.archive_guild_authors(&members);
        self.clubs.insert(
            id.into(),
            Club {
                id: id.into(),
                name: name.into(),
                description: String::new(),
                club_type: 2,
                avatar_id: 0,
                members,
                candidates: BTreeMap::new(),
                invitations: Vec::new(),
                streams,
            },
        );
    }

    fn project_guild_members(
        &mut self,
        roster: &[GuildMember],
        old_members: Vec<Member>,
        is_initial: bool,
    ) -> Vec<Member> {
        let mut by_name: BTreeMap<_, _> = old_members
            .into_iter()
            .map(|member| (member.name.clone(), member))
            .collect();
        let entries = roster.iter().enumerate();
        entries
            .map(|(index, entry)| {
                let previous = by_name.remove(&entry.name);
                self.project_guild_member(entry, previous, is_initial && index == 0)
            })
            .collect()
    }

    /// Remove the guild of the last sync. Another ID or name also drops the metadata.
    fn take_guild(&mut self, next: Option<(&str, &str)>) -> Option<Club> {
        let old = self.guild_id.take().and_then(|id| self.clubs.remove(&id));
        let previous = old
            .as_ref()
            .map(|club| (club.id.as_str(), club.name.as_str()));
        if previous != next {
            for (id, _) in [previous, next].into_iter().flatten() {
                self.metadata.remove(id);
            }
        }
        old
    }

    pub(super) fn guild(&self) -> Option<&Club> {
        self.clubs.get(self.guild_id.as_ref()?)
    }

    fn project_guild_member(
        &mut self,
        entry: &GuildMember,
        previous: Option<Member>,
        is_self: bool,
    ) -> Member {
        let mut member = previous.unwrap_or_else(|| self.new_guild_member(entry, is_self));
        if let Some(guid) = &entry.guid {
            member.guid = Some(guid.clone());
        }
        // Preserve explicit host Away/Mobile/Busy presence while the legacy
        // roster's online bit remains true.
        member.presence = if !entry.online && member.presence != 0 {
            3
        } else if entry.online && (member.presence == 3 || member.presence == 0) {
            1
        } else {
            member.presence
        };
        member.guild_rank = Some(entry.rank_index);
        member
    }

    fn new_guild_member(&mut self, entry: &GuildMember, is_self: bool) -> Member {
        let id = self.allocate_id("member");
        let mut member = Member::new(&id, &entry.name, MEMBER, is_self);
        // INFERRED stable simulator identity when no GUID is supplied.
        member.guid = Some(format!("Player-0-{:08X}", self.next_id));
        member
    }

    fn archive_guild_authors(&mut self, members: &[Member]) {
        if self.guild_seed_author_ids.is_empty() {
            self.guild_seed_author_ids = members.iter().map(|member| member.id.clone()).collect();
        }
        for member in members {
            self.guild_message_authors
                .insert(member.id.clone(), member.clone());
        }
    }
}
