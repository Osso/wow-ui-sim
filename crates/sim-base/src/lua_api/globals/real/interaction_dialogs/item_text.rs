/// The text the server sent for the item being read; `page` is one-based.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemText {
    pub item: String,
    pub material: Option<String>,
    pub creator: Option<String>,
    pub pages: Vec<String>,
    pub page: usize,
    pub is_full_page: bool,
}
