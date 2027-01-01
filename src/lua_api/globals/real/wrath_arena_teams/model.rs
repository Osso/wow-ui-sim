//! The arena teams of the player: one for each team size.

/// Team sizes in the order of the team slots and of the charters at the registrar.
pub const TEAM_SIZES: [u32; 3] = [2, 3, 5];
/// Roster rank of the captain. The members have rank 1.
const CAPTAIN: u32 = 0;
const MEMBER: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Games {
    pub played: u32,
    pub won: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub name: String,
    pub rank: u32,
    pub level: i32,
    /// One-based class index.
    pub class_index: i32,
    pub online: bool,
    pub week: Games,
    pub season: Games,
    pub rating: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

/// The banner that the captain designs when he turns the charter in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Banner {
    pub background: Color,
    pub emblem: i32,
    pub emblem_color: Color,
    pub border: i32,
    pub border_color: Color,
}

/// Columns of the roster window (`PVPFrame.xml:777-838`, `PVPFrame.lua:282-291`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Column {
    Name,
    Class,
    Played,
    Won,
    SeasonPlayed,
    SeasonWon,
    Rating,
}

impl Column {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "name" => Self::Name,
            "class" => Self::Class,
            "played" => Self::Played,
            "won" => Self::Won,
            "seasonplayed" => Self::SeasonPlayed,
            "seasonwon" => Self::SeasonWon,
            "rating" => Self::Rating,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArenaTeam {
    pub name: String,
    pub rating: u32,
    /// Place in the ranking of the realm; 0 without one.
    pub rank: u32,
    pub week: Games,
    pub season: Games,
    pub banner: Banner,
    pub members: Vec<Member>,
    /// One-based row of the roster; 0 without a selection.
    pub selection: usize,
}

impl ArenaTeam {
    /// The first name is the captain. A new team and its members have no games and no rating
    /// (INFERRED: https://warcraft.wiki.gg/wiki/Arena_team, since season 6).
    pub fn found(name: String, banner: Banner, mut members: Vec<Member>) -> Self {
        for (index, member) in members.iter_mut().enumerate() {
            member.rank = if index == 0 { CAPTAIN } else { MEMBER };
        }
        Self {
            name,
            rating: 0,
            rank: 0,
            week: Games::default(),
            season: Games::default(),
            banner,
            members,
            selection: 0,
        }
    }

    pub fn member(&self, name: &str) -> Option<&Member> {
        self.members
            .iter()
            .find(|member| member.name.eq_ignore_ascii_case(name))
    }

    pub fn captain(&self) -> Option<&Member> {
        self.members.iter().find(|member| member.rank == CAPTAIN)
    }

    pub fn is_captain(&self, name: &str) -> bool {
        self.captain()
            .is_some_and(|captain| captain.name.eq_ignore_ascii_case(name))
    }

    /// Returns the removed member. The selection stays on its member.
    pub fn remove(&mut self, name: &str) -> Option<Member> {
        let index = self
            .members
            .iter()
            .position(|member| member.name.eq_ignore_ascii_case(name))?;
        match self.selection.cmp(&(index + 1)) {
            std::cmp::Ordering::Greater => self.selection -= 1,
            std::cmp::Ordering::Equal => self.selection = 0,
            std::cmp::Ordering::Less => {}
        }
        Some(self.members.remove(index))
    }

    /// Returns whether `name` is a member who was not the captain.
    pub fn promote(&mut self, name: &str) -> bool {
        if self.member(name).is_none() || self.is_captain(name) {
            return false;
        }
        for member in &mut self.members {
            let promoted = member.name.eq_ignore_ascii_case(name);
            member.rank = if promoted { CAPTAIN } else { MEMBER };
        }
        true
    }

    /// Numbers go from high to low, texts from A to Z (INFERRED). The selection stays on its member.
    pub fn sort(&mut self, column: Column) {
        let selected = self
            .selection
            .checked_sub(1)
            .map(|index| self.members[index].name.clone());
        match column {
            Column::Name => self.members.sort_by(|a, b| a.name.cmp(&b.name)),
            Column::Class => self.members.sort_by_key(|member| member.class_index),
            Column::Played => self.sort_down(|member| member.week.played),
            Column::Won => self.sort_down(|member| member.week.won),
            Column::SeasonPlayed => self.sort_down(|member| member.season.played),
            Column::SeasonWon => self.sort_down(|member| member.season.won),
            Column::Rating => self.sort_down(|member| member.rating),
        }
        self.selection = selected
            .and_then(|name| self.members.iter().position(|member| member.name == name))
            .map_or(0, |index| index + 1);
    }

    fn sort_down(&mut self, key: impl Fn(&Member) -> u32) {
        self.members
            .sort_by_key(|member| std::cmp::Reverse(key(member)));
    }
}

/// An invitation that the player did not answer. `team` has no row of the player.
#[derive(Clone, Debug)]
pub struct Invitation {
    pub size: u32,
    pub team: ArenaTeam,
}

/// The charter that the player carries: the name of the team and who signed it.
#[derive(Clone, Debug)]
pub struct Charter {
    pub team_name: String,
    pub signers: Vec<Member>,
}

impl Charter {
    /// The player who bought it counts as the first member, and the others sign
    /// (https://warcraft.wiki.gg/wiki/Arena_Team_Charter, "Blood Sport: Arena for dummies I").
    pub fn is_filled(&self, size: u32) -> bool {
        self.signers.len() + 1 >= size as usize
    }
}

#[derive(Clone, Debug, Default)]
pub struct ArenaTeams {
    /// By the place of the team size in `TEAM_SIZES`, like `teams`.
    pub charters: [Option<Charter>; TEAM_SIZES.len()],
    /// The slot of a team is the place of its size in `TEAM_SIZES`.
    teams: [Option<ArenaTeam>; TEAM_SIZES.len()],
    /// One-based slot of the roster that the client asked for last; `SortArenaTeamRoster` names no team.
    pub open_roster: Option<i64>,
    pub invitation: Option<Invitation>,
}

pub fn slot_of_size(size: u32) -> Option<usize> {
    TEAM_SIZES.iter().position(|known| *known == size)
}

impl ArenaTeams {
    /// The team of a one-based slot and its size.
    pub fn get(&self, slot: i64) -> Option<(u32, &ArenaTeam)> {
        let index = usize::try_from(slot).ok()?.checked_sub(1)?;
        Some((*TEAM_SIZES.get(index)?, self.teams[index].as_ref()?))
    }

    pub fn get_mut(&mut self, slot: i64) -> Option<&mut ArenaTeam> {
        let index = usize::try_from(slot).ok()?.checked_sub(1)?;
        self.teams.get_mut(index)?.as_mut()
    }

    /// Ends the membership in the team of a one-based slot.
    pub fn take(&mut self, slot: i64) -> Option<ArenaTeam> {
        let index = usize::try_from(slot).ok()?.checked_sub(1)?;
        self.teams.get_mut(index)?.take()
    }

    pub fn of_size(&self, size: u32) -> Option<&ArenaTeam> {
        self.teams[slot_of_size(size)?].as_ref()
    }

    /// Whether one of the charters has its signatures.
    pub fn has_filled_charter(&self) -> bool {
        TEAM_SIZES
            .iter()
            .zip(&self.charters)
            .any(|(size, charter)| charter.as_ref().is_some_and(|it| it.is_filled(*size)))
    }

    /// Returns false for an unknown size.
    pub fn join(&mut self, size: u32, team: ArenaTeam) -> bool {
        let Some(slot) = slot_of_size(size) else {
            return false;
        };
        self.teams[slot] = Some(team);
        true
    }

    pub fn any(&self) -> bool {
        self.teams.iter().any(Option::is_some)
    }
}
