/// INFERRED: the 3.3.5a `UI.xsd` declares no OnTooltipSetFramestack and no
/// OnTooltipSetEquipmentSet, and no 3.3.5a source installs a handler for them.
pub fn is_tooltip_script(script: &str) -> bool {
    matches!(
        script,
        "OnTooltipAddMoney"
            | "OnTooltipCleared"
            | "OnTooltipSetAchievement"
            | "OnTooltipSetDefaultAnchor"
            | "OnTooltipSetItem"
            | "OnTooltipSetQuest"
            | "OnTooltipSetSpell"
            | "OnTooltipSetUnit"
    )
}

/// The hand list decides on tooltip tags only: it is not complete for the others.
pub fn judges_xml_script(script: &str) -> bool {
    script.starts_with("OnTooltip")
}

pub(super) fn client_has_script(script: &str) -> bool {
    !judges_xml_script(script) || is_tooltip_script(script)
}
