use crate::global_strings::get_global_string;
use crate::lua_api::sim_substates::BindingMetadata;

/// The contexts in the order of their values. VERIFIED: `KeyBindingsDocumentation.lua` of each client.
pub(crate) const CONTEXTS: [&str; 10] = [
    "None",
    "HousingEditor",
    "HousingEditorBasicDecorMode",
    "HousingEditorExpertDecorMode",
    "HousingEditorCustomizeMode",
    "HousingEditorCleanupMode",
    "HousingEditorLayoutMode",
    "HousingEditorBasicAndExpertDecorMode",
    "HousingEditorExteriorCustomizationMode",
    if cfg!(ptr_forever_api) {
        "GamepadModeInGameCore"
    } else {
        "ReservedFutureFeatureBinding01"
    },
];

/// The value of a `bindingContext` text; 0 for an unknown one.
fn context_id(name: &str) -> u8 {
    let found = CONTEXTS.iter().position(|context| *context == name);
    found.unwrap_or(0) as u8
}

/// VERIFIED (clean room answer 656, Q5): an unknown context gives 0 and an unknown type none. The
/// stock files write a tag as the name of a global string; INFERRED: the client stores its text.
pub fn binding_metadata(binding: &crate::xml::BindingXml) -> BindingMetadata {
    let context = binding.binding_context.as_deref();
    let tags = binding.search_tags.as_deref().unwrap_or_default();
    BindingMetadata {
        context: context.map_or(0, context_id),
        search_tags: tags
            .split([' ', ','])
            .filter(|tag| !tag.is_empty())
            .map(|tag| get_global_string(tag).unwrap_or(tag).to_string())
            .collect(),
        custom_type: (binding.custom_binding_id.as_deref() == Some("VoicePushToTalk")).then_some(0),
    }
}
