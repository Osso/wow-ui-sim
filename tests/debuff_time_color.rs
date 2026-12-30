//! The time text of a debuff, colored by Blizzard's `UpdateDuration` with `SetVertexColor`.

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

/// Blizzard `UpdateDuration`: white below `BUFF_DURATION_WARNING_TIME` (60 s), else yellow.
#[test]
fn the_time_of_a_debuff_is_white_only_in_its_last_minute() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.exec(
        r#"A_Admin.AddDebuff(589, "Short", 136207, 30, 1, "Magic")
        A_Admin.AddDebuff(172, "Long", 136118, 600, 1, "Magic")"#,
    )
    .unwrap();
    env.fire_on_update(0.1).unwrap();
    let colors: String = env
        .eval(
            r#"local texts = {DebuffButton1Duration, DebuffButton2Duration}
            for _, button in ipairs(DebuffFrame and DebuffFrame.auraFrames or {}) do
                -- The list ends with the private aura anchors, where `Duration` is a Frame.
                if button:IsShown() and button.Duration:IsObjectType("FontString") then
                    table.insert(texts, button.Duration)
                end
            end
            local lines = {}
            for _, text in ipairs(texts) do
                local r, g, b = text:GetTextColor()
                local unit = text:GetText():match("%a")
                table.insert(lines, string.format("%s %.2f %.2f %.2f", unit, r, g, b))
            end
            table.sort(lines)
            return table.concat(lines, ", ")"#,
        )
        .unwrap();
    assert_eq!(colors, "m 1.00 0.82 0.00, s 1.00 1.00 1.00");
}
