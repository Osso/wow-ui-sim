use super::club_model::Member;
use super::club_self_invitations::InvitedClub;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Ticket {
    pub id: String,
    pub club_id: String,
    pub creator: Member,
    pub club_type: u8,
    pub allowed: u32,
    pub redeemed: u32,
    pub created: u64,
    pub expires: u64,
    pub stream: Option<u64>,
    pub cross_faction: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct Reply {
    pub error: i32,
    pub club: Option<InvitedClub>,
    pub show_error: bool,
    pub cross_faction: Option<bool>,
}

#[derive(Clone, Debug, Default)]
pub struct TicketState {
    pub tickets: Vec<Ticket>,
    pub permissions: BTreeMap<String, [bool; 3]>,
    pub offers: BTreeMap<String, Reply>,
    pub replies: BTreeMap<String, Reply>,
    /// Outbound service commands; remote membership is not fabricated.
    pub requested: Vec<String>,
    pub redeemed: Vec<String>,
}

impl TicketState {
    pub fn privilege(&self, club: &str, field: &str) -> Option<bool> {
        let index = match field {
            "canGetTicket" => 0,
            "canCreateTicket" => 1,
            "canDestroyTicket" => 2,
            _ => return None,
        };
        Some(self.permissions.get(club).is_some_and(|flags| flags[index]))
    }

    pub fn remove_club(&mut self, id: &str) {
        self.tickets.retain(|row| row.club_id != id);
        self.permissions.remove(id);
    }
}
