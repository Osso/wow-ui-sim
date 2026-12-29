/// Sorted by bytes, because [`get`] uses a binary search.
const HOT_STATIC_LITERALS: &[&str] = &[
    "",
    "(string)",
    "=",
    "=(string)",
    "@",
    "ADDON_LOADED",
    "AND",
    "ANY",
    "BackdropTemplateMixin",
    "CHAT_MSG_LOOT",
    "Default",
    "GameFontHighlight",
    "GameFontHighlightSmall",
    "GameFontNormal",
    "HighlightTexture",
    "ID",
    "IconBorder",
    "LOOT",
    "Lua",
    "Middle",
    "NONE",
    "Name",
    "None",
    "NormalTexture",
    "NumberFontNormal",
    "OnBackdropLoaded",
    "OnBackdropSizeChanged",
    "OnClick",
    "OnEnter",
    "OnHide",
    "OnLeave",
    "OnLoad",
    "OnMouseDown",
    "OnShow",
    "PALADIN",
    "PushedTexture",
    "SLASH_",
    "SPELL_",
    "SecureActionButtonMixin",
    "SecureActionButton_OnClick",
    "SecureHandler_OnLoad",
    "Text",
    "Texture",
    "UIParent",
    "Unknown",
    "__rilua_timer_callbacks",
    "action",
    "icon",
    "main",
    "n",
    "pressAndHoldAction",
    "spell",
    "type",
];

pub(super) fn get(value: &str) -> Option<&'static str> {
    HOT_STATIC_LITERALS
        .binary_search(&value)
        .ok()
        .map(|index| HOT_STATIC_LITERALS[index])
}

#[cfg(test)]
mod tests {
    use super::{HOT_STATIC_LITERALS, get};

    #[test]
    fn hot_static_literals_are_all_found() {
        for literal in HOT_STATIC_LITERALS {
            assert_eq!(get(literal), Some(*literal));
        }
        assert_eq!(get("NotAHotLiteral"), None);
    }
}
