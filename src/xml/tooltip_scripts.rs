//! The `OnTooltip*` script names of the active client, used by XML `<Scripts>`,
//! SetScript, HookScript and HasScript (spec: tooltip-script-names).

use crate::client_profile::{ACTIVE, ClientProfile};

pub(crate) fn is_tooltip_script_name(name: &str) -> bool {
    name.starts_with("OnTooltip")
}

/// Whether the client's script-name table has this tooltip name.
pub(crate) fn client_has_tooltip_script(name: &str) -> bool {
    // The simulator also takes this spelling; the native lookup ignores case.
    let name = match name {
        "OnTooltipSetFrameStack" => "OnTooltipSetFramestack",
        other => other,
    };
    // INFERRED: the 3.3.5a UI.xsd declares neither name and no 3.3.5a source
    // installs a handler for them.
    let wrath_lacks = ACTIVE == ClientProfile::Wrath
        && matches!(name, "OnTooltipSetFramestack" | "OnTooltipSetEquipmentSet");
    !wrath_lacks && super::has_script_type(name)
}
