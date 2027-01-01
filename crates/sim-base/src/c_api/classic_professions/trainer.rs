use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Teaches {
    Profession(u32),
    Class,
}

#[derive(Debug, Default)]
pub struct TrainerWindow {
    /// What the open trainer teaches.
    pub teaches: Option<Teaches>,
    pub selected: Option<u32>,
    pub collapsed: BTreeSet<String>,
}

/// Visibility of the service types: available, unavailable, used.
pub type Filters = [bool; 3];

/// Era and Anniversary filters; used services start hidden, as the frame sets.
#[cfg(not(feature = "client-wrath"))]
#[derive(Debug)]
pub struct ShownTypes(pub Filters);

#[cfg(not(feature = "client-wrath"))]
impl Default for ShownTypes {
    fn default() -> Self {
        Self([true, true, false])
    }
}
