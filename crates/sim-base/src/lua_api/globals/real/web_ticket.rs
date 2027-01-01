#[derive(Debug, Default, Clone)]
pub struct WebTicketState {
    pub has_ticket: bool,
    pub num_tickets: i32,
    pub ticket_status: i32,
    pub case_index: i32,
    pub wait_time: i32,
    pub wait_msg: String,
    pub title: String,
    pub description: String,
}
