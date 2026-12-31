#![cfg(not(any(classic_client_api, feature = "client-wrath")))]
//! The unlock rows and the text of the allied race window, made by the Blizzard Lua.

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

const KUL_TIRAN: i64 = 32;
const VOID_ELF: i64 = 29;

/// VERIFIED: `Achievement` of Retail 12.1.5.70688 and PTR 12.1.7.70493 has row 9, `Level 40`.
/// Forever 1.60.1.70707 has no row 9, so its row has no text.
const UNLOCK_ROW_TEXT: Option<&str> = if cfg!(feature = "client-wowforever") {
    None
} else {
    Some("Level 40")
};

#[test]
fn race_text_starts_below_the_unlock_rows() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.exec("AlliedRaces_LoadUI()").expect("load the window");
    for race in [KUL_TIRAN, VOID_ELF] {
        env.exec(&format!(
            "AlliedRacesFrame_TryShow({race})
            Scroll = AlliedRacesFrame.RaceInfoFrame.ScrollFrame
            Objectives = Scroll.Child.ObjectivesFrame
            Description = Scroll.Child.RaceDescriptionText"
        ))
        .expect("open the race");
        let (title, rows, text): (String, i32, Option<String>) = env
            .eval(
                "local count, text = 0, nil
                for row in Objectives.bulletPool:EnumerateActive() do
                    count, text = count + 1, row.Text:GetText()
                end
                return Objectives.Title:GetText(), count, text",
            )
            .expect("read the unlock rows");
        assert_eq!(title, "To unlock this race:", "race {race}");
        assert_eq!((rows, text.as_deref()), (1, UNLOCK_ROW_TEXT), "race {race}");

        let (scroll_top, scroll_bottom, rows_bottom, rows_height): (f64, f64, f64, f64) = env
            .eval(
                "return Scroll:GetTop(), Scroll:GetBottom(), Objectives:GetBottom(),
                    Objectives:GetHeight()",
            )
            .expect("read the unlock area");
        let (text_top, text_bottom): (f64, f64) = env
            .eval("return Description:GetTop(), Description:GetBottom()")
            .expect("read the text area");
        // AchievementDisplayFrame.lua: header and padding are 43 high, the rows come on top.
        assert!(rows_height > 43.0, "race {race}: height {rows_height}");
        assert_eq!(text_top, rows_bottom - 20.0, "race {race}");
        assert!(
            text_top < scroll_top && text_bottom > scroll_bottom,
            "race {race}: text {text_top}..{text_bottom}, area {scroll_top}..{scroll_bottom}"
        );
    }
}
