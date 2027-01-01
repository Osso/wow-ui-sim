#[derive(Debug, Default)]
pub struct WhoRouting {
    pub to_ui: bool,
    pub last_query: Option<String>,
    pub pending: Vec<String>,
    pub ui_results: Vec<String>,
    pub ui_query: Option<String>,
    pub excluded_classes: Vec<i32>,
    pub excluded_races: Vec<i32>,
    /// Last `C_FriendList.SortWho` order; `None` keeps the response order.
    pub sort: Option<WhoSort>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WhoSort {
    pub key: String,
    pub ascending: bool,
}
