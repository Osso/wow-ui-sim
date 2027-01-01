// INFERRED R88l.18 ingress: account/character are the tab partitions observed
// in Retail MacroFrame:SetAccountMacros/SetCharacterMacros, not labels proved
// by the native getter. Use those documented UI sizes without changing writers.
// VERIFIED Wrath Blizzard_MacroUI.lua:1-2 gives 36 and 18.
pub const ACCOUNT_SLOTS: usize = if IS_WRATH { 36 } else { 120 };
pub const IS_WRATH: bool = matches!(
    crate::client_profile::ACTIVE,
    crate::client_profile::ClientProfile::Wrath
);

// INFERRED simulator representation adapter, not a claim about the native icon helper.
// Existing host macros can store either a numeric ID as text or a texture path.
pub fn resolved_macro_icon(icon: &str) -> Option<u32> {
    icon.parse()
        .ok()
        .or_else(|| crate::limited_listfile::lookup_texture_path(icon))
        .or_else(|| {
            (!icon.is_empty() && !icon.contains(['/', '\x5c']))
                .then(|| {
                    crate::limited_listfile::lookup_texture_path(&format!("Interface/Icons/{icon}"))
                })
                .flatten()
        })
        .filter(|id| *id != 0)
}
