//! Class names in the original chat settings of the classic clients.
#![cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;

/// `ClassColorLegendTemplate` (ChatConfigFrame.xml) reads `LOCALIZED_CLASS_NAMES_MALE`, which
/// Constants.lua fills with `FillLocalizedClassList`.
#[test]
fn the_class_colour_legend_shows_the_localized_names() {
    classic_env()
        .exec(
            r#"
        local names = {}
        for index = 1, GetNumClasses() do
            local name, token = GetClassInfo(index)
            names[token] = name
        end
        assert(#CLASS_SORT_ORDER == GetNumClasses())
        for _, settings in ipairs({ChatConfigChatSettings, ChatConfigChannelSettings}) do
            local legend = _G[settings:GetName()..'ClassColorLegend']
            assert(#legend.classStrings == #CLASS_SORT_ORDER)
            for row, token in ipairs(CLASS_SORT_ORDER) do
                local text = legend.classStrings[row]:GetText()
                local ending = names[token]..'|r\n'
                assert(text:sub(-#ending) == ending, token..': '..text)
            end
        end
    "#,
        )
        .unwrap_or_else(|error| panic!("{error}"));
}
