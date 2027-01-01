/// A data list that holds a name. The client cannot know this from the text,
/// and the simulator has no copy of the lists, so the host supplies it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameListMatch {
    Profane,
    Reserved,
}
