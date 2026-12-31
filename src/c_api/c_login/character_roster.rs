//! Host roster slots and the R45 selection/candidate distinction.

use crate::lua_api::SimState;
use crate::lua_api::state_types::BnetGameAccount;

/// A slot may have no ID, or an ID whose character record is unavailable.
#[derive(Clone, Debug, Default)]
pub struct CharacterSlot {
    pub character_id: String,
    pub record: Option<CharacterRecord>,
}

/// Host character-list record. An absent season represents native construction 0.
#[derive(Clone, Debug)]
pub struct CharacterRecord {
    pub account: BnetGameAccount,
    pub timerunning_season_id: Option<u32>,
    /// Unix seconds from which the conversion delay of a timerunning character counts. Which
    /// moment of the character it is, is UNKNOWN.
    pub timerunning_timestamp: i64,
    /// Explicit host race ID, not inferred from the social fixture name.
    pub race_id: u32,
    /// Independent R52 decoded background value; native construction starts at 0.
    pub background_override: u32,
}

impl From<BnetGameAccount> for CharacterSlot {
    fn from(record: BnetGameAccount) -> Self {
        Self {
            character_id: record.wow_account_guid.clone(),
            record: Some(CharacterRecord {
                account: record,
                timerunning_season_id: None,
                timerunning_timestamp: 0,
                race_id: 0,
                background_override: 0,
            }),
        }
    }
}

impl CharacterSlot {
    pub fn resolved_record(&self) -> Option<&CharacterRecord> {
        self.record.as_ref().filter(|record| {
            !self.character_id.is_empty() && record.account.wow_account_guid == self.character_id
        })
    }
}

/// Preserve holes and indexes. Direct-screen startup retains its explicit
/// historical fixture; the modern Login flow uses only the supplied host roster,
/// including before submission. Other profiles retain their existing fixtures.
pub(crate) fn slots_for_sim(sim: &SimState) -> Vec<CharacterSlot> {
    let host_login = matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) && sim.screen_kind == crate::screen::ScreenKind::Login;
    if sim.glue_login.submitted || host_login || sim.glue_login.roster_edited {
        return sim.glue_login.characters.clone();
    }
    shipped_characters(sim)
}

/// The characters of the shipped scenario.
fn shipped_characters(sim: &SimState) -> Vec<CharacterSlot> {
    sim.bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .filter(|account| account.client_program == "WoW")
        .cloned()
        .map(CharacterSlot::from)
        .collect()
}

/// The program supplies the characters that a direct start of the character selection shows, so
/// an offline login and a logout lead to the same list. Without a host, the list of a login is
/// empty. The accounts of the example friend made the list; they get GUIDs of their own, or the
/// unit menu of the player would show a Battle.net friend.
pub fn supply_shipped_characters(sim: &mut SimState) {
    edit_roster(sim);
    let accounts = sim.bnet_friends.iter_mut();
    let accounts = accounts.flat_map(|friend| &mut friend.game_accounts);
    for (number, account) in (0x100..).zip(accounts) {
        account.wow_account_guid = format!("Player-1-{number:08X}");
        account.player_guid = account.wow_account_guid.clone();
    }
}

/// Whether a character of the roster has this name, ignoring case.
pub(crate) fn name_in_use(slots: &[CharacterSlot], name: &str) -> bool {
    let wanted = name.to_lowercase();
    slots
        .iter()
        .filter_map(CharacterSlot::resolved_record)
        .any(|record| record.account.character_name.to_lowercase() == wanted)
}

/// Characters on the realm; holes in the roster do not count.
pub(crate) fn character_count(sim: &SimState) -> usize {
    slots_for_sim(sim)
        .iter()
        .filter(|slot| !slot.character_id.is_empty())
        .count()
}

/// Roster to mutate. The first creation, deletion or world entry makes the shown characters
/// the simulator's own list, so the change persists.
pub(crate) fn edit_roster(sim: &mut SimState) -> &mut Vec<CharacterSlot> {
    if !sim.glue_login.roster_edited {
        sim.glue_login.characters = slots_for_sim(sim);
        sim.glue_login.roster_edited = true;
    }
    &mut sim.glue_login.characters
}

/// R45 clamp/search rule. The host input/output are zero-based; neither is a
/// native saved setting or the selected character. Unset host input starts at
/// slot zero, without claiming a native initial candidate value.
pub fn resolve_saved_candidate(slots: &[CharacterSlot], saved: Option<i64>) -> Option<usize> {
    if slots.is_empty() {
        return None;
    }
    let start = saved
        .and_then(|index| usize::try_from(index).ok())
        .filter(|index| *index < slots.len())
        .unwrap_or(0);
    (start..slots.len())
        .chain(0..start)
        .find(|index| slots[*index].resolved_record().is_some())
        .or(Some(0))
}

/// The boost tutorial shows its control popup to an account with few characters at `limit`
/// (clean room answer 345, part 7a). Before the first character list: false (INFERRED).
pub(crate) fn needs_control_popup(sim: &SimState, limit: i32) -> bool {
    let login = &sim.glue_login;
    let list_arrived = if login.submitted {
        login.connected_to_wow && login.pending_step == 0
    } else {
        sim.screen_kind != crate::screen::ScreenKind::Login
    };
    let slots = slots_for_sim(sim);
    let levels = || {
        let records = slots.iter().filter_map(CharacterSlot::resolved_record);
        records.map(|record| record.account.character_level)
    };
    list_arrived
        && levels().all(|level| level <= limit)
        && levels().filter(|level| *level == limit).count() < 2
}
