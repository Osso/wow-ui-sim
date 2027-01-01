use super::unmodified_key_name;

pub struct KeyPress<'a> {
    /// The key with the modifier prefix that the input named. Scripts get
    /// `name()` and read the modifiers with `IsControlKeyDown` and the others.
    pub key: &'a str,
    pub text: Option<&'a str>,
    pub repeat: bool,
}

impl KeyPress<'_> {
    /// The key alone: the script argument, and what the release is stored under.
    pub fn name(&self) -> &str {
        unmodified_key_name(self.key)
    }

    /// SHIFT, CTRL and ALT change nothing for these in a focused EditBox.
    pub fn editbox_key(&self) -> &str {
        match self.name() {
            name @ ("ENTER" | "ESCAPE" | "TAB") => name,
            _ => self.key,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Recipient {
    EditBox(u64),
    Frame(u64),
    Binding,
}

/// What a recipient did with a key press.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    Forwarded,
    Consumed,
    /// Consumed, and no character follows.
    ConsumedCharacter,
}
