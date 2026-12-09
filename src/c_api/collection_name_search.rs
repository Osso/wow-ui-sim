/// INFERRED (R88h147): a case-insensitive name substring; an empty term matches all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CollectionNameSearch {
    term: String,
    normalized: String,
}

impl CollectionNameSearch {
    pub(crate) fn new(term: &str) -> Self {
        Self {
            term: term.to_owned(),
            normalized: term.to_lowercase(),
        }
    }

    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub(crate) fn term(&self) -> &str {
        &self.term
    }

    pub(crate) fn matches(&self, name: &str) -> bool {
        self.normalized.is_empty() || name.to_lowercase().contains(&self.normalized)
    }
}
