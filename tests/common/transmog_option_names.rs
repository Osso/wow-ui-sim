/// PTR 12.1.7 renames the weapon options of `C_TransmogOutfitInfo` to options: the function pair,
/// the event and the field of a row (its `TransmogOutfitInfoDocumentation.lua`). The scripts have
/// the Retail names.
pub fn with_client_names(retail_script: &str) -> String {
    if !cfg!(feature = "client-ptr") {
        return retail_script.to_owned();
    }
    retail_script
        .replace("WeaponOption", "Option")
        .replace("WEAPON_OPTION", "OPTION")
        .replace(".weaponOption", ".type")
}
