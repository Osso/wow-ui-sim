use sim_base::c_api::c_transmog_collection::illusion_catalog::ILLUSIONS;
use sim_base::c_api::c_transmog_collection::illusion_catalog::Illusion;
/// Bits of `TransmogIllusion.Flags`, INFERRED from the rows that have them.
const HIDDEN_UNTIL_COLLECTED: u32 = 1;

fn find(id: u32) -> Option<&'static Illusion> {
    ILLUSIONS.iter().find(|illusion| illusion.id == id)
}

/// The collection does not list these before the character has them.
pub(super) fn is_hidden_until_collected(id: u32) -> bool {
    find(id).is_some_and(|illusion| illusion.flags & HIDDEN_UNTIL_COLLECTED != 0)
}

pub(crate) struct Texts {
    pub name: String,
    pub hyperlink: String,
    pub source_text: Option<String>,
}

pub(crate) fn texts(id: u32) -> Option<Texts> {
    let illusion = find(id)?;
    let (name, source) = (illusion.name, illusion.source_text);
    Some(Texts {
        name: name.to_string(),
        hyperlink: format!("|cffff80ff|Htransmogillusion:{id}|h[{name}]|h|r"),
        source_text: (!source.is_empty()).then(|| source.to_string()),
    })
}
