/// Entry text captured from the creation fields.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CreationText {
    pub name: String,
    pub comment: String,
    pub voice_chat: String,
}

#[derive(Clone, Copy)]
pub enum Field {
    Name,
    Comment,
    VoiceChat,
}

impl CreationText {
    pub fn field(&self, field: Field) -> &str {
        match field {
            Field::Name => &self.name,
            Field::Comment => &self.comment,
            Field::VoiceChat => &self.voice_chat,
        }
    }

    pub fn field_mut(&mut self, field: Field) -> &mut String {
        match field {
            Field::Name => &mut self.name,
            Field::Comment => &mut self.comment,
            Field::VoiceChat => &mut self.voice_chat,
        }
    }
}
