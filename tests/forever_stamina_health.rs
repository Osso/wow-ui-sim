#![cfg(feature = "client-wowforever")]

#[test]
fn original_stamina_tooltip_fits_two_supplied_health_totals() {
    let env = crate::common::forever_game_env();
    env.exec(PAPER_DOLL).unwrap();
}

const PAPER_DOLL: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetPlayerLevel(20)
    ToggleCharacter('PaperDollFrame')
    A_Admin.AdvanceTime(0.1)
    local function findRow(name)
        local row = EnumerateFrames()
        while row do
            if row:IsVisible() and row.Label and row.Label.GetText
                and row.Label:GetText() and row.Label:GetText():find(name, 1, true) then
                return row
            end
            row = EnumerateFrames(row)
        end
    end
    local function contribution()
        local row = assert(findRow('Stamina'), 'visible Stamina row missing')
        A_Admin.SetMouseOverFrame(row)
        row:GetScript('OnEnter')(row, true)
        assert(GameTooltip:IsVisible())
        local text = assert(GameTooltipTextLeft2:GetText(), 'missing Stamina tooltip body')
        return assert(tonumber(text:match('by ([%d.]+)')), text)
    end
    local previous = 0
    for _, max in ipairs({650, 950}) do
        A_Admin.SetPlayerHealth(max, max)
        A_Admin.AdvanceTime(0.1)
        local health = assert(findRow('Health'), 'visible Health row missing')
        assert(tonumber(health.Value:GetText()) == max, health.Value:GetText())
        local value = contribution()
        assert(value > previous and value <= max, ('Stamina contributes %s at %s health'):format(value, max))
        previous = value
    end
"#;
