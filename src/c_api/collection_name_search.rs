/// INFERRED (R88h147): a case-insensitive name substring; an empty term matches all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CollectionNameSearch(String);

impl CollectionNameSearch {
    pub(crate) fn new(term: &str) -> Self {
        Self(term.to_lowercase())
    }

    pub(crate) fn matches(&self, name: &str) -> bool {
        self.0.is_empty() || name.to_lowercase().contains(&self.0)
    }
}
