//! Texts of the emotes of the player: `EmotesText` and `EmotesTextData` of each client.
use crate::client_profile::{ACTIVE, ClientProfile};
use std::collections::HashMap;
use std::sync::LazyLock;

/// Text without a target and text with one (`%s`).
type Texts = (&'static str, &'static str);

static TEXTS: LazyLock<HashMap<&str, Texts>> = LazyLock::new(|| {
    rows(match ACTIVE {
        ClientProfile::Retail => {
            include_str!("../../../../../data/blizzard/emote_texts/retail.tsv")
        }
        ClientProfile::Ptr => include_str!("../../../../../data/blizzard/emote_texts/ptr.tsv"),
        ClientProfile::WowForever => {
            include_str!("../../../../../data/blizzard/emote_texts/wowforever.tsv")
        }
        ClientProfile::Mists => include_str!("../../../../../data/blizzard/emote_texts/mists.tsv"),
        ClientProfile::Wrath => include_str!("../../../../../data/blizzard/emote_texts/wrath.tsv"),
        // Anniversary is 1.15.9 and reads the Era files.
        ClientProfile::Era | ClientProfile::Anniversary => {
            include_str!("../../../../../data/blizzard/emote_texts/era.tsv")
        }
    })
});

fn rows(table: &'static str) -> HashMap<&'static str, Texts> {
    table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let mut fields = line.split('\t');
            let mut field = || fields.next().expect("emote text row has three fields");
            (field(), (field(), field()))
        })
        .collect()
}

/// The line that the player sees of his own emote. Some emotes have no text.
pub(super) fn own_text(token: &str, target: &str) -> Option<String> {
    let (alone, targeted) = *TEXTS.get(token.to_ascii_uppercase().as_str())?;
    // INFERRED: an emote without a text for a target (HELPME) shows the text without one.
    let text = if target.is_empty() || targeted.is_empty() {
        alone.to_owned()
    } else {
        targeted.replacen("%s", target, 1)
    };
    (!text.is_empty()).then_some(text)
}
