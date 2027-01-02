//! R84 Retail currency payloads through the original GameTooltip consumers.
#![cfg(any(
    feature = "profile-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use std::collections::HashMap;

use wow_ui_sim::c_api::c_tooltip_info_currency::CurrencyTooltipInputs;
#[cfg(feature = "client-retail")]
use wow_ui_sim::c_api::c_tooltip_info_currency::CurrencyTooltipTextRange;
use wow_ui_sim::lua_api::WowLuaEnv;

fn xp_inputs(local_currency_record: bool) -> CurrencyTooltipInputs {
    CurrencyTooltipInputs {
        flags_0: Some(1 << 3),
        flags_1: Some(1 << 1),
        field_11_xp_quest_difficulty: Some(1),
        local_currency_record: Some(local_currency_record),
        formatted_numbers: HashMap::from([
            (-9, "-9".to_owned()),
            (0, "0".to_owned()),
            (5, "5".to_owned()),
            (7, "7".to_owned()),
            (9, "9".to_owned()),
            (99, "99".to_owned()),
            (999, "999".to_owned()),
        ]),
        ..CurrencyTooltipInputs::default()
    }
}

#[cfg(feature = "client-retail")]
fn seed_currency_tooltip_inputs(env: &WowLuaEnv, inputs: CurrencyTooltipInputs) {
    env.state()
        .borrow_mut()
        .currency_tooltip_inputs
        .insert(2245, inputs);
}

/// `UIPanelTemplates.lua:176` calls this method; `TooltipDataHandler.lua:556` selects its getter.
#[cfg(feature = "client-retail")]
#[test]
fn set_currency_by_id_preserves_amount_and_defaults_absent_to_zero() {
    let env = tooltip_full_env_helpers::setup_full_env();
    seed_currency_tooltip_inputs(&env, xp_inputs(true));
    env.exec(
        r#"
        local button = CreateFrame('Frame', nil, UIParent)
        button.currencyID = 2245
        CurrencyLayoutFrameIconMixin.OnEnter(button)

        local info = GameTooltip:GetPrimaryTooltipInfo()
        local data = GameTooltip:GetPrimaryTooltipData()
        local currencyName = C_CurrencyInfo.GetCurrencyInfo(2245).name
        assert(info and info.getterName == 'GetCurrencyByID', 'currency consumer must select GetCurrencyByID')
        assert(data and data.type == Enum.TooltipDataType.Currency, 'currency data type')
        assert(data and data.id == 2245, 'currency id')
        assert(data and data.dataInstanceID ~= nil, 'currency data instance id')
        assert(data.lines[1].leftText == currencyName and currencyName ~= '', 'currency title must use the resolved CurrencyTypes name')
        assert(data.lines[1].type == 0, 'currency title row type')
        assert(data.lines[1].leftColor ~= nil and data.lines[1].wrapText == nil, 'currency title shape')
        assert(data.lines[2].type == 0 and data.lines[2].wrapText == true, 'currency description row type and wrapping')
        assert(#data.lines == 3, 'XP row must end the producer')
        assert(data.lines[3].type == 14, 'currency XP row type')
        assert(data.lines[3].leftText == XP .. ': 0', 'absent currency amount must reach the producer as zero')
        assert(data.lines[3].wrapText == nil, 'XP row must not wrap')
        assert(data.quantity == nil, 'R84 §Q4: no top-level quantity')
        for _, line in ipairs(data.lines) do
            assert(line.rightText == nil and line.rightColor == nil, 'currency rows are left-only')
        end

        GameTooltip:SetCurrencyByID(2245, 99)
        data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[3].leftText == XP .. ': 99', 'GetCurrencyByID must pass amount unchanged')
        assert(#data.lines == 3, 'XP row must prevent spacer rows')
        "#,
    )
    .unwrap();
}

/// `TooltipDataHandler.lua:590` maps SetHyperlink to GetHyperlink. No native currency-link caller was found.
#[cfg(feature = "client-retail")]
#[test]
fn set_hyperlink_resolves_currency_links() {
    let env = tooltip_full_env_helpers::setup_full_env();
    let mut inputs = xp_inputs(false);
    inputs.text_ranges.push(CurrencyTooltipTextRange {
        min_quantity: 99,
        max_quantity: 0,
        name: "Link range title".to_owned(),
        description: "Link range description".to_owned(),
    });
    seed_currency_tooltip_inputs(&env, inputs);
    env.exec(
        r#"
        GameTooltip:SetHyperlink('currency:2245:99')
        local info = GameTooltip:GetPrimaryTooltipInfo()
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(info and info.getterName == 'GetHyperlink', 'SetHyperlink must select GetHyperlink')
        assert(data and data.type == Enum.TooltipDataType.Currency, 'currency hyperlink data type')
        assert(data and data.id == 2245, 'currency hyperlink id')
        assert(data and data.dataInstanceID ~= nil, 'currency hyperlink data instance id')
        assert(data and data.quantity == nil, 'R84 §Q4: no top-level quantity')
        assert(data.lines[1].leftText == 'Link range title', 'currency hyperlink must use its optional amount')
        assert(data.lines[2].leftText == 'Link range description' and data.lines[2].wrapText, 'currency description row')
        assert(#data.lines == 3, 'currency hyperlink XP row')
        assert(data.lines[3].leftText == XP .. ': 99', 'currency hyperlink must not divide its optional amount')
        GameTooltip:SetHyperlink('currency:2245')
        data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[1].leftText == C_CurrencyInfo.GetCurrencyInfo(2245).name, 'missing hyperlink amount must select ordinary currency text at zero')
        assert(data.lines[3].leftText == XP .. ': 0', 'missing hyperlink amount must reach the producer as zero')
        "#,
    )
    .unwrap();
}

fn quest_currency_row(id: i32, amount: i32) -> wow_ui_sim::lua_api::state::QuestRewardCurrency {
    wow_ui_sim::lua_api::state::QuestRewardCurrency {
        currency_id: id,
        name: "Supplied quest currency".into(),
        texture: "Interface\\Icons\\INV_Misc_Coin_01".into(),
        total_reward_amount: amount,
        base_reward_amount: None,
    }
}

#[cfg(feature = "client-retail")]
fn seed_quest_amount(env: &WowLuaEnv, quest_id: i32, amount: i32) {
    let mut state = env.state().borrow_mut();
    state
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|entry| entry.quest_id == quest_id)
        .expect("seeded quest entry")
        .currency_rewards[0]
        .total_reward_amount = amount;
}

#[cfg(feature = "client-retail")]
fn seed_quest_log_entries(env: &WowLuaEnv, quest_id: i32) {
    env.exec(&format!(
        "A_Admin.SetQuestLogEntry({quest_id}, 'Supplied source quest', false); A_Admin.SetQuestLogEntry({}, 'Supplied next quest', false)",
        quest_id + 1
    ))
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn find_quest_entry<'a>(
    entries: &'a mut [wow_ui_sim::lua_api::state::QuestLogEntry],
    quest_id: i32,
    message: &str,
) -> &'a mut wow_ui_sim::lua_api::state::QuestLogEntry {
    entries
        .iter_mut()
        .find(|entry| entry.quest_id == quest_id)
        .expect(message)
}

#[cfg(feature = "client-retail")]
fn seed_quest_log_currency_rows(env: &WowLuaEnv, quest_id: i32) {
    let mut state = env.state().borrow_mut();
    state.selected_quest_log_id = Some(quest_id as u32);
    state.currency_tooltip_inputs.insert(2245, xp_inputs(true));
    let next = find_quest_entry(
        &mut state.quest_log_entries.entries,
        quest_id + 1,
        "seeded next quest entry",
    );
    next.currency_rewards = vec![quest_currency_row(2245, 900)];
    let entry = find_quest_entry(
        &mut state.quest_log_entries.entries,
        quest_id,
        "seeded quest entry",
    );
    entry.currency_rewards = vec![quest_currency_row(2245, 999), quest_currency_row(2245, 99)];
    state
        .quest_log_entries
        .required_currencies
        .insert((quest_id, 1), quest_currency_row(2245, 900));
    state
        .quest_log_entries
        .currency_reward_choices
        .insert((quest_id, 1), quest_currency_row(2245, 9_900));
}

#[cfg(feature = "client-retail")]
fn seed_quest_log_currency_case(env: &WowLuaEnv, quest_id: i32) {
    seed_quest_log_entries(env, quest_id);
    seed_quest_log_currency_rows(env, quest_id);
}

#[cfg(feature = "client-retail")]
const QUEST_LOG_CURRENCY_SELECTION_LUA: &str = r#"
        GameTooltip:SetQuestLogCurrency('ReWaRd', 1.9)
        local info = GameTooltip:GetPrimaryTooltipInfo()
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(info and info.getterName == 'GetQuestLogCurrency', 'quest consumer must select GetQuestLogCurrency')
        assert(data and data.type == Enum.TooltipDataType.Currency, 'quest currency data type')
        assert(data and data.id == 2245, 'quest currency id')
        assert(#data.lines == 3, 'XP row must end the producer')
        assert(data.lines[3].type == 14, 'quest currency XP row type')
        assert(data.lines[3].leftText == XP .. ': 9', 'ASCII case fold and one-based index conversion must select source row zero')
        assert(data.quantity == nil, 'R84 §Q4: no top-level quantity')
        GameTooltip:SetQuestLogCurrency('reward', 2)
        data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[3].leftText == XP .. ': 0', 'currency index two must select source row one')
        GameTooltip:SetQuestLogCurrency('reward', 1, 81235)
        data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[3].leftText == XP .. ': 9', 'explicit quest ID must select its row')
        GameTooltip:SetQuestLogCurrency('required', 1)
        data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[3].leftText == XP .. ': 9', 'required must select its canonical source type')
        GameTooltip:SetQuestLogCurrency('choice', 1)
        data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[3].leftText == XP .. ': 99', 'choice must select its canonical source type')
        "#;

#[cfg(feature = "client-retail")]
fn assert_quest_log_currency_amount(env: &WowLuaEnv, left_text: &str, message: &str) {
    env.exec(&format!(
        "GameTooltip:SetQuestLogCurrency('reward', 1); local data = GameTooltip:GetPrimaryTooltipData(); assert(data.lines[3].leftText == XP .. ': {left_text}', '{message}')"
    ))
    .unwrap();
}

#[cfg(feature = "client-retail")]
fn clear_quest_currency_scale_flag(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state
        .currency_tooltip_inputs
        .get_mut(&2245)
        .unwrap()
        .flags_0 = Some(0);
}

#[cfg(feature = "client-retail")]
fn assert_quest_log_currency_normalization(env: &WowLuaEnv, quest_id: i32) {
    seed_quest_amount(env, quest_id, -999);
    assert_quest_log_currency_amount(env, "-9", "signed division must truncate toward zero");
    clear_quest_currency_scale_flag(env);
    seed_quest_amount(env, quest_id, 999);
    let message = "quest amount must stay unchanged when bit 3 is clear";
    assert_quest_log_currency_amount(env, "999", message);
}

/// AlertFrameSystems.lua:125 calls the original consumer. The selected quest's
/// entry records are the single source (quest-currency-323).
#[cfg(feature = "client-retail")]
#[test]
fn set_quest_log_currency_uses_selected_quest_and_normalizes_supplied_amount() {
    let env = tooltip_full_env_helpers::setup_full_env();
    let quest_id = 81_234;
    seed_quest_log_currency_case(&env, quest_id);
    env.exec(QUEST_LOG_CURRENCY_SELECTION_LUA).unwrap();
    assert_quest_log_currency_normalization(&env, quest_id);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_set_quest_log_currency_publishes_a_currency_line() {
    let env = tooltip_full_env_helpers::setup_full_env();
    let quest_id = { env.state().borrow().quest_log_entries.entries[0].quest_id };
    {
        let mut state = env.state().borrow_mut();
        state.selected_quest_log_id = Some(quest_id as u32);
        state.currency_tooltip_inputs.insert(515, xp_inputs(true));
        let entry = state
            .quest_log_entries
            .entries
            .iter_mut()
            .find(|entry| entry.quest_id == quest_id)
            .expect("seeded quest entry");
        entry.currency_rewards = vec![quest_currency_row(515, 999)];
    }
    env.exec(
        r#"
        GameTooltip:SetQuestLogCurrency('reward', 1)
        local data = GameTooltip:GetPrimaryTooltipData()
        local currencyName = C_CurrencyInfo.GetCurrencyInfo(515).name
        assert(data and #data.lines > 0, 'Forever quest currency must publish tooltip lines')
        assert(data.lines[1].leftText == currencyName, 'Forever quest tooltip must expose the currency name')
        "#,
    )
    .unwrap();
}

#[path = "tooltip_currency_r84/npc.rs"]
mod npc;

#[cfg(feature = "client-retail")]
#[test]
fn currency_by_id_selects_the_first_matching_text_range() {
    let env = tooltip_full_env_helpers::setup_full_env();
    let mut inputs = CurrencyTooltipInputs::default();
    inputs.text_ranges = vec![
        CurrencyTooltipTextRange {
            min_quantity: 99,
            max_quantity: 100,
            name: "First matching title".to_owned(),
            description: "First matching description".to_owned(),
        },
        CurrencyTooltipTextRange {
            min_quantity: 100,
            max_quantity: 0,
            name: "Unbounded title".to_owned(),
            description: "Unbounded description".to_owned(),
        },
    ];
    seed_currency_tooltip_inputs(&env, inputs);
    env.exec(
        r#"
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[1].leftText == C_CurrencyInfo.GetCurrencyInfo(2245).name, 'no match must use ordinary currency text')
        GameTooltip:SetCurrencyByID(2245, 99)
        data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[1].leftText == 'First matching title', 'lower bound must be inclusive')
        assert(data.lines[2].leftText == 'First matching description' and data.lines[2].wrapText, 'range description')
        GameTooltip:SetCurrencyByID(2245, 100)
        data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[1].leftText == 'First matching title', 'upper bound must be inclusive and first row wins')
        GameTooltip:SetCurrencyByID(2245, 101)
        data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[1].leftText == 'Unbounded title', 'zero upper bound must be unbounded')
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
fn currency_cap_inputs() -> CurrencyTooltipInputs {
    CurrencyTooltipInputs {
        flags_0: Some(0),
        flags_1: Some(0),
        field_7_weekly_maximum: Some(0),
        field_13_world_state_maximum: Some(0),
        field_6_progression_maximum: Some(0),
        local_currency_record: Some(true),
        local_quantity: Some(0),
        seasonal_quantity: Some(50),
        balance_helper_result: Some(25),
        total_row_color_prefix: Some("|cFF112233".to_owned()),
        formatted_numbers: HashMap::from([
            (0, "0".to_owned()),
            (2, "2".to_owned()),
            (9, "9".to_owned()),
            (25, "25".to_owned()),
            (50, "50".to_owned()),
            (70, "70".to_owned()),
            (90, "90".to_owned()),
            (99, "99".to_owned()),
            (100, "100".to_owned()),
            (700, "700".to_owned()),
            (900, "900".to_owned()),
            (999, "999".to_owned()),
        ]),
        ..CurrencyTooltipInputs::default()
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn quest_currency_index_uses_the_verified_usage_and_range_errors() {
    let env = tooltip_full_env_helpers::setup_full_env();
    let range_error: String = env
        .eval(
            r#"
            local ok, err = pcall(C_TooltipInfo.GetQuestLogCurrency, 'reward', -1)
            assert(not ok, 'negative currencyIndex must fail argument conversion')
            return tostring(err)
            "#,
        )
        .unwrap();
    assert!(
        range_error.contains("outside of expected range 0 to 4294967295"),
        "unexpected currencyIndex range error: {range_error}"
    );
    let usage_error: String = env
        .eval(
            r#"
            local ok, err = pcall(C_TooltipInfo.GetQuestLogCurrency, 'reward', nil)
            assert(not ok, 'nil currencyIndex must fail argument conversion')
            return tostring(err)
            "#,
        )
        .unwrap();
    assert!(
        usage_error.contains(
            "Usage: local data = C_TooltipInfo.GetQuestLogCurrency(type, currencyIndex [, questID])"
        ),
        "unexpected currencyIndex usage error: {usage_error}"
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn currency_weekly_cap_uses_verified_override_and_color_gates() {
    let env = tooltip_full_env_helpers::setup_full_env();
    // Changed globals: the prefix comes from the client rows (clean-room answer 177).
    env.exec(
        "CURRENCY_WEEKLY_CAP = 'weekly:%s:%s/%s'; HIGHLIGHT_FONT_COLOR = CreateColor(0.25, 0.5, 0.75); ERROR_COLOR = CreateColor(1, 0, 0)",
    )
    .unwrap();
    let mut inputs = currency_cap_inputs();
    inputs.flags_0 = Some((1 << 2) | (1 << 3));
    inputs.local_quantity = Some(900);
    inputs.weekly_maximum_override = Some(900);
    inputs.field_7_weekly_maximum = Some(200);
    inputs.formatted_numbers.insert(9, "9".to_owned());
    seed_currency_tooltip_inputs(&env, inputs.clone());
    env.exec(
        r#"
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(#data.lines == 4, 'positive weekly maximum must append one row after the spacer')
        assert(data.lines[4].type == 14, 'weekly cap line type')
        assert(data.lines[4].leftText == 'weekly:|cffff2020:9/9', 'override normalization and at-cap error prefix')
        assert(data.lines[4].wrapText == nil, 'weekly cap must not wrap')
        "#,
    )
    .unwrap();
    env.exec(
        r#"
        ERROR_COLOR = false
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[4].leftText == 'weekly:|cffff2020:9/9', 'a replaced global does not change the prefix')
        "#,
    )
    .unwrap();

    inputs.flags_0 = Some(1 << 3);
    inputs.local_quantity = Some(99);
    inputs.weekly_maximum_override = Some(900);
    inputs.field_7_weekly_maximum = Some(200);
    inputs.formatted_numbers.insert(0, "0".to_owned());
    inputs.formatted_numbers.insert(2, "2".to_owned());
    seed_currency_tooltip_inputs(&env, inputs.clone());
    env.exec(
        r#"
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[4].leftText == 'weekly:|cffffffff:0/2', 'field 7 maximum and below-cap highlight prefix')
        "#,
    )
    .unwrap();

    inputs.flags_0 = Some((1 << 3) | (1 << 22));
    seed_currency_tooltip_inputs(&env, inputs);
    env.exec(
        r#"
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(#data.lines == 2, 'Flags_0 bit 22 must suppress the spacer and cap section')
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn currency_total_rows_follow_local_overrides_and_seasonal_exclusivity() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(
        r#"
        CURRENCY_WEEKLY_CAP = 'weekly:%s:%s/%s'
        CURRENCY_TOTAL = 'total:%s:%s'
        CURRENCY_TOTAL_CAP = 'totalcap:%s:%s:%s'
        CURRENCY_SEASON_TOTAL_MAXIMUM = 'seasonmax:%s:%s:%s'
        CURRENCY_SEASON_TOTAL = 'season:%s:%s'
        "#,
    )
    .unwrap();

    for (flags_0, flags_1) in [
        (1 << 3, (1 << 0) | (1 << 6)),
        (1 << 3, (1 << 0) | (1 << 7)),
        ((1 << 3) | (1 << 18), 1 << 0),
    ] {
        let mut inputs = currency_cap_inputs();
        inputs.flags_0 = Some(flags_0);
        inputs.flags_1 = Some(flags_1);
        inputs.local_total_maximum_override = Some(900);
        inputs.field_13_world_state_maximum = Some(4_000);
        inputs.field_6_progression_maximum = Some(5_000);
        inputs.seasonal_quantity = Some(900);
        seed_currency_tooltip_inputs(&env, inputs);
        env.exec(
            r#"
            GameTooltip:SetCurrencyByID(2245, 0)
            local data = GameTooltip:GetPrimaryTooltipData()
            assert(data.lines[4] and data.lines[4].leftText == 'total:|cFF112233:25', 'total row must use the supplied balance result without caller scaling')
            assert(data.lines[5] and data.lines[5].leftText == 'seasonmax:|cFF112233:9:900', 'local maximum is unchanged while seasonal quantity is scaled')
            for _, line in ipairs(data.lines) do
                assert(not line.leftText:find('season:', 1, true), 'season total and season maximum are mutually exclusive')
            end
            "#,
        )
        .unwrap();
    }

    let mut inputs = currency_cap_inputs();
    inputs.flags_0 = Some(1 << 3);
    inputs.flags_1 = Some(1 << 7);
    inputs.local_total_maximum_override = Some(900);
    inputs.seasonal_quantity = Some(900);
    seed_currency_tooltip_inputs(&env, inputs);
    env.exec(
        r#"
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[4].leftText == 'totalcap:|cffffffff:25:900', 'total cap below the maximum is HIGHLIGHT_FONT_COLOR')
        "#,
    )
    .unwrap();

    let mut inputs = currency_cap_inputs();
    inputs.flags_0 = Some(1 << 3);
    inputs.flags_1 = Some(1 << 7);
    inputs.local_total_maximum_override = Some(25);
    seed_currency_tooltip_inputs(&env, inputs);
    env.exec(
        r#"
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[4].leftText == 'totalcap:|cffff2020:25:25', 'total cap at the maximum is ERROR_COLOR')
        "#,
    )
    .unwrap();

    let mut inputs = currency_cap_inputs();
    inputs.flags_0 = Some(1 << 3);
    inputs.flags_1 = Some(1);
    inputs.local_total_maximum_override = Some(700);
    inputs.field_13_world_state_maximum = Some(900);
    inputs.field_6_progression_maximum = Some(5_000);
    inputs.seasonal_quantity = Some(900);
    seed_currency_tooltip_inputs(&env, inputs);
    env.exec(
        r#"
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[5].leftText == 'seasonmax:|cFF112233:9:9', 'nonzero field 13 maximum and seasonal quantity divide by 100')
        "#,
    )
    .unwrap();

    let mut inputs = currency_cap_inputs();
    inputs.flags_0 = Some(1 << 3);
    inputs.flags_1 = Some(0);
    inputs.field_13_world_state_maximum = Some(0);
    inputs.field_6_progression_maximum = Some(900);
    inputs.seasonal_quantity = Some(900);
    seed_currency_tooltip_inputs(&env, inputs);
    env.exec(
        r#"
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data.lines[4].leftText == 'totalcap:|cffff2020:25:9', 'field 6 fallback maximum divides by 100; above it is ERROR_COLOR')
        "#,
    )
    .unwrap();

    let mut inputs = currency_cap_inputs();
    inputs.flags_1 = Some(1);
    inputs.seasonal_quantity = Some(50);
    seed_currency_tooltip_inputs(&env, inputs);
    env.exec(
        r#"
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(#data.lines == 4 and data.lines[4].leftText == 'season:|cFF112233:50', 'nonpositive maximum selects only season total')
        "#,
    )
    .unwrap();

    let inputs = currency_cap_inputs();
    seed_currency_tooltip_inputs(&env, inputs);
    env.exec(
        r#"
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(#data.lines == 4 and data.lines[4].leftText == 'total:|cFF112233:25', 'zero weekly and total maxima select fallback total')
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
fn check_account_label(
    env: &WowLuaEnv,
    inputs: CurrencyTooltipInputs,
    expected: &str,
    spacer: bool,
) {
    seed_currency_tooltip_inputs(env, inputs);
    env.exec(&format!(
        r#"
        GameTooltip:SetCurrencyByID(2245, 0)
        local data = GameTooltip:GetPrimaryTooltipData()
        local count, hasSpacer = 0, false
        for _, line in ipairs(data.lines) do
            local text = line.leftText
            if text == ACCOUNT_LEVEL_CURRENCY or text == ACCOUNT_TRANSFERRABLE_CURRENCY
                or text == REPUTATION_TOOLTIP_ACCOUNT_WIDE_LABEL then
                assert(text == {expected}, 'wrong exclusive account label: '..text)
                assert(line.type == 0 and line.leftColor ~= nil, 'account label shape')
                count = count + 1
            end
            if line.type == 1 then hasSpacer = true end
        end
        assert(count == ({expected} and 1 or 0), 'wrong account label count')
        assert(hasSpacer == {spacer}, 'wrong spacer state')
    "#
    ))
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn currency_account_label_priority_flags_1() {
    let env = tooltip_full_env_helpers::setup_full_env();
    check_account_label(
        &env,
        CurrencyTooltipInputs {
            flags_0: Some(0),
            flags_1: Some(1 << 3),
            field_6_low_byte: Some(1 << 2),
            field_16_transfer_percentage: Some(80.0),
            local_currency_record: Some(true),
            ..Default::default()
        },
        "ACCOUNT_LEVEL_CURRENCY",
        true,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn currency_account_label_priority_transfer() {
    let env = tooltip_full_env_helpers::setup_full_env();
    check_account_label(
        &env,
        CurrencyTooltipInputs {
            flags_0: Some(0),
            field_6_low_byte: Some(1 << 2),
            field_16_transfer_percentage: Some(80.0),
            local_currency_record: Some(true),
            ..Default::default()
        },
        "ACCOUNT_TRANSFERRABLE_CURRENCY",
        true,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn currency_account_label_priority_flags_0() {
    let env = tooltip_full_env_helpers::setup_full_env();
    check_account_label(
        &env,
        CurrencyTooltipInputs {
            flags_0: Some((1 << 24) | (1 << 22)),
            field_6_low_byte: Some(1 << 2),
            field_16_transfer_percentage: Some(80.0),
            local_currency_record: Some(true),
            ..Default::default()
        },
        "ACCOUNT_LEVEL_CURRENCY",
        false,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn currency_account_label_reputation_or_none() {
    let env = tooltip_full_env_helpers::setup_full_env();
    check_account_label(
        &env,
        CurrencyTooltipInputs {
            flags_0: Some(0),
            field_6_low_byte: Some(1 << 2),
            local_currency_record: Some(true),
            ..Default::default()
        },
        "REPUTATION_TOOLTIP_ACCOUNT_WIDE_LABEL",
        true,
    );
    check_account_label(
        &env,
        CurrencyTooltipInputs {
            flags_0: Some(0),
            local_currency_record: Some(true),
            ..Default::default()
        },
        "nil",
        true,
    );
}

#[cfg(feature = "client-retail")]
fn check_base_transfer_label(id: i32) {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(&format!(
        r#"
        GameTooltip:SetCurrencyByID({id}, 0)
        local data = assert(GameTooltip:GetPrimaryTooltipData())
        assert(data.id == {id})
        local transfer = 0
        for _, line in ipairs(data.lines) do
            assert(line.leftText ~= ACCOUNT_LEVEL_CURRENCY)
            assert(line.leftText ~= REPUTATION_TOOLTIP_ACCOUNT_WIDE_LABEL)
            if line.leftText == ACCOUNT_TRANSFERRABLE_CURRENCY then transfer = transfer + 1 end
        end
        assert(transfer == 1, 'missing base transfer label')
    "#
    ))
    .unwrap();
}

fn startup_env() -> WowLuaEnv {
    // The real map opener needs the production startup inventory (WorldMap
    // and its RequiredDep addons loaded in order), which the tooltip addon
    // list does not provide.
    let env = WowLuaEnv::new().expect("create startup Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

fn mixed_quest_id(env: &WowLuaEnv) -> i32 {
    env.state().borrow().quest_log_entries.entries[0].quest_id
}

const MIXED_CURRENCY_IDS: [i32; 2] = [2245, 515];

fn seed_mixed_currency_inputs(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::CurrencyInfo;
    let mut state = env.state().borrow_mut();
    for id in MIXED_CURRENCY_IDS {
        state.currency_tooltip_inputs.insert(id, xp_inputs(true));
        state.currency_info.insert(
            id,
            CurrencyInfo {
                currency_id: id,
                name: format!("Currency {id}"),
                description: format!("Description {id}"),
                quality: 1,
                ..CurrencyInfo::default()
            },
        );
    }
}

fn choice_item() -> wow_ui_sim::lua_api::state::QuestRewardItem {
    use wow_ui_sim::lua_api::state::QuestRewardItem;
    QuestRewardItem {
        name: "Choice Item".into(),
        texture: "Interface\\Icons\\INV_Misc_Coin_01".into(),
        count: 1,
        quality: 1,
        is_usable: true,
        item_id: Some(2840),
    }
}

fn seed_mixed_entry(env: &WowLuaEnv, quest_id: i32) {
    let mut state = env.state().borrow_mut();
    let entry = state
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|e| e.quest_id == quest_id)
        .expect("seeded mixed-choice quest entry");
    entry.reward_choices = vec![choice_item()];
    entry.currency_rewards = vec![quest_currency_row(515, 700)];
    state
        .quest_log_entries
        .currency_reward_choices
        .insert((quest_id, 2), quest_currency_row(2245, 900));
    state
        .quest_log_entries
        .currency_reward_choices
        .insert((quest_id, 3), quest_currency_row(515, 9_900));
    state
        .quest_log_entries
        .required_currencies
        .insert((quest_id, 1), quest_currency_row(2245, 500));
}

fn seed_mixed_choices(env: &WowLuaEnv, quest_id: i32) {
    env.state().borrow_mut().selected_quest_log_id = Some(quest_id as u32);
    seed_mixed_currency_inputs(env);
    seed_mixed_entry(env, quest_id);
}

fn seed_active_dialog(env: &WowLuaEnv, quest_id: i32) {
    // Readiness comes from the quest_readiness model (entry.is_complete);
    // C_GossipInfo.SelectActiveQuest then dispatches QUEST_COMPLETE.
    let mut state = env.state().borrow_mut();
    state.gossip.active = true;
    let mut active_quest = state
        .gossip
        .active_quests
        .first()
        .cloned()
        .unwrap_or_default();
    active_quest.quest_id = quest_id as u32;
    active_quest.is_complete = Some(true);
    state.gossip.active_quests = vec![active_quest];
    state
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|entry| entry.quest_id == quest_id)
        .expect("seeded mixed-choice quest entry")
        .is_complete = true;
}

fn load_addon_dir(env: &WowLuaEnv, ui: &std::path::Path, name: &str) {
    let toc = ui.join(name);
    let toc = wow_ui_sim::loader::find_toc_file(&toc).expect("addon toc");
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).expect("load addon");
}

fn ensure_world_map_loaded(env: &WowLuaEnv) {
    let loaded: bool = env.eval("return WorldMapFrame ~= nil").unwrap();
    if loaded {
        return;
    }
    let ui = env.state().borrow().addon_base_paths[0].clone();
    // Blizzard_WorldMap.toc declares these RequiredDep addons; load them in
    // declared order so MapCanvasMixin exists before WorldMapFrame OnLoad.
    for name in [
        "Blizzard_MapCanvas",
        "Blizzard_SharedMapDataProviders",
        "Blizzard_HelpPlate",
        "Blizzard_WorldMap",
    ] {
        load_addon_dir(env, &ui, name);
    }
}

fn open_quest_map_details(env: &WowLuaEnv, quest_id: i32) {
    ensure_world_map_loaded(env);
    env.exec(&format!(
        "ToggleQuestLog(); QuestMapFrame_OpenToQuestDetails({quest_id})"
    ))
    .unwrap();
}

fn open_npc_reward_panel(env: &WowLuaEnv, quest_id: i32) {
    env.exec(&format!("C_GossipInfo.SelectActiveQuest({quest_id})"))
        .unwrap();
}

const HOVER_HELPER_LUA: &str = r#"
__qcHover = function(button, getterName, currencyID, amount)
    local chain = {}
    local node = button
    while node do
        chain[#chain + 1] = (node:GetName() or '?') .. ' vis=' .. tostring(node:IsVisible()) .. ' ea=' .. string.format('%.3g', node:GetEffectiveAlpha())
        node = node:GetParent()
    end
    assert(button:GetParent() ~= nil and button:IsVisible() and button:GetEffectiveAlpha() > 0, 'hovered button chain must be visible with positive effective alpha :: ' .. table.concat(chain, ' <- '))
    button:OnEnter()
    local info = GameTooltip:GetPrimaryTooltipInfo()
    local data = GameTooltip:GetPrimaryTooltipData()
    assert(info and info.getterName == getterName, 'hover must select ' .. getterName .. ', got ' .. tostring(info and info.getterName))
    assert(data and data.type == Enum.TooltipDataType.Currency and data.id == currencyID, 'hover tooltip identity')
    assert(data.lines[3].leftText == XP .. ': ' .. amount, 'hover amount must use its own row')
    assert(GameTooltip:GetOwner() == button, 'tooltip owner must be the hovered button')
    button:OnLeave()
end
"#;

fn install_hover_helper(env: &WowLuaEnv) {
    env.exec(HOVER_HELPER_LUA).unwrap();
}

const LOG_CHOICE_ASSERTS_LUA: &str = r#"
local details = QuestMapFrame.DetailsFrame
local rf = QuestInfoFrame.rewardsFrame
assert(details ~= nil and details:IsVisible() and details.questID ~= nil, 'map details must be opened for a quest')
assert(rf == MapQuestInfoRewardsFrame, 'map display must use the map rewards frame')
assert(rf:GetParent() == details.RewardsFrameContainer.RewardsFrame, 'map rewards frame must stay under the details rewards container')
local seen = {}
local rewardButton = nil
for _, b in ipairs(rf.RewardButtons) do
    if b.type == 'choice' then seen[#seen + 1] = b end
    if b.type == 'reward' and b.objectType == 'currency' then rewardButton = b end
end
assert(#seen == 3, 'mixed choice panel must show item plus two currencies')
assert(seen[1].objectType == 'item' and seen[1]:GetID() == 1, 'item choice keeps item ordinal')
assert(seen[2].objectType == 'currency' and seen[2]:GetID() == 1, 'first currency choice gets currency-only ID 1')
assert(seen[3].objectType == 'currency' and seen[3]:GetID() == 2, 'second currency choice gets currency-only ID 2')
assert(seen[2]:GetParent() == rf and seen[3]:GetParent() == rf, 'log choice buttons stay in the map rewards frame')
__qcHover(seen[2], 'GetQuestLogCurrency', 2245, '9')
__qcHover(seen[3], 'GetQuestLogCurrency', 515, '99')
__qcHover(seen[2], 'GetQuestLogCurrency', 2245, '9')
assert(rewardButton ~= nil, 'map panel must show the reward currency button')
__qcHover(rewardButton, 'GetQuestLogCurrency', 515, '7')
"#;

const NPC_CHOICE_ASSERTS_LUA: &str = r#"
local rf = QuestInfoFrame.rewardsFrame
assert(rf == QuestInfoRewardsFrame, 'NPC display must use the NPC rewards frame')
local currencies = {}
for _, b in ipairs(rf.RewardButtons) do
    if b.type == 'choice' and b.objectType == 'currency' then currencies[b:GetID()] = b end
end
assert(currencies[2] and currencies[3], 'Forever NPC mixed choices keep combined IDs')
assert(currencies[2]:GetParent() == rf and currencies[3]:GetParent() == rf, 'NPC choice buttons stay in the NPC rewards frame')
__qcHover(currencies[2], 'GetQuestCurrency', 2245, '9')
__qcHover(currencies[3], 'GetQuestCurrency', 515, '99')
"#;

fn assert_direct_log_required(env: &WowLuaEnv) {
    env.exec(
        r#"
        GameTooltip:SetQuestLogCurrency('required', 1)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data and data.id == 2245 and data.lines[3].leftText == XP .. ': 5', 'required hover must read the required record')
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
fn fixed_quality_reward_item() -> wow_ui_sim::lua_api::state::QuestRewardItem {
    wow_ui_sim::lua_api::state::QuestRewardItem {
        name: "Fixed Reward".into(),
        texture: "Interface\\Icons\\INV_Misc_Coin_01".into(),
        count: 1,
        quality: 3,
        is_usable: true,
        item_id: Some(2840),
    }
}

#[cfg(feature = "client-wowforever")]
fn seed_best_quality_case(env: &WowLuaEnv, quest_id: i32) {
    let mut state = env.state().borrow_mut();
    state.selected_quest_log_id = Some(quest_id as u32);
    state.player.level = 42;
    let entry = find_quest_entry(
        &mut state.quest_log_entries.entries,
        quest_id,
        "seeded quest entry",
    );
    // One fixed quality-3 reward; the choice item stays quality 1.
    entry.reward_items = vec![fixed_quality_reward_item()];
    entry.reward_choices = vec![choice_item()];
    seed_best_quality_currency_choices(&mut state, quest_id);
}

#[cfg(feature = "client-wowforever")]
fn seed_best_quality_currency_choices(state: &mut wow_ui_sim::lua_api::SimState, quest_id: i32) {
    state
        .quest_log_entries
        .currency_reward_choices
        .insert((quest_id, 2), quest_currency_row(2245, 900));
    state
        .quest_log_entries
        .currency_reward_choices
        .insert((quest_id, 3), quest_currency_row(515, 9_900));
}

#[cfg(feature = "client-wowforever")]
fn assert_best_quality_choices(env: &WowLuaEnv, quest_id: i32) {
    env.exec(&format!(
        r#"
        assert(GetNumQuestLogChoices({quest_id}) == 1, 'one-arg count must be item-only')
        assert(GetNumQuestLogChoices({quest_id}, true) == 3, 'true count must include currency choices')
        assert(GetNumQuestLogChoices({quest_id}, false) == 1, 'false count must be item-only')
        assert(GetQuestLogChoiceInfoLootType(2, {quest_id}) == 1, 'currency slot loot type')
        assert(GetQuestLogChoiceInfoLootType(1, {quest_id}) == 0, 'item slot loot type')
        local ok, index, rewardType = pcall(QuestUtils_GetBestQualityItemRewardIndex, {quest_id})
        assert(ok, 'best-quality consumer must not error: ' .. tostring(index))
        assert(index == 1 and rewardType == 'reward', 'fixed quality-3 reward must win')
        local link = GetQuestLogItemLink('reward', 1, {quest_id})
        assert(link and link:find('|Hitem:2840:', 1, true), 'reward item link id')
        local own = '42:' .. C_SpecializationInfo.GetSpecializationInfo(C_SpecializationInfo.GetSpecialization())
        assert(link == '|cnIQ1:|Hitem:2840::::::::' .. own .. ':::::::::|h[Copper Bar]|h|r', 'link level must come from player state: ' .. tostring(link))
        "#
    ))
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_best_quality_item_reward_ignores_currency_choices() {
    let env = startup_env();
    let quest_id = mixed_quest_id(&env);
    seed_best_quality_case(&env, quest_id);
    seed_mixed_currency_inputs(&env);
    assert_best_quality_choices(&env, quest_id);
}

#[cfg(feature = "client-retail")]
#[test]
fn mixed_choice_hover_uses_currency_only_button_ids() {
    let env = startup_env();
    let quest_id = mixed_quest_id(&env);
    seed_mixed_choices(&env, quest_id);
    install_hover_helper(&env);
    open_quest_map_details(&env, quest_id);
    env.exec(LOG_CHOICE_ASSERTS_LUA).unwrap();
    assert_direct_log_required(&env);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_mixed_choice_hover_uses_currency_only_button_ids() {
    let env = startup_env();
    let quest_id = mixed_quest_id(&env);
    seed_mixed_choices(&env, quest_id);
    seed_active_dialog(&env, quest_id);
    install_hover_helper(&env);
    open_npc_reward_panel(&env, quest_id);
    env.exec(NPC_CHOICE_ASSERTS_LUA).unwrap();
    open_quest_map_details(&env, quest_id);
    env.exec(LOG_CHOICE_ASSERTS_LUA).unwrap();
    assert_direct_log_required(&env);
}

fn seed_single_log_currency(env: &WowLuaEnv, quest_id: i32) {
    let mut state = env.state().borrow_mut();
    state.selected_quest_log_id = Some(quest_id as u32);
    state.currency_tooltip_inputs.insert(2245, xp_inputs(true));
    let entry = state
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|entry| entry.quest_id == quest_id)
        .expect("seeded quest entry");
    entry.currency_rewards = vec![quest_currency_row(2245, 999)];
}

fn clear_log_currencies(env: &WowLuaEnv, quest_id: i32) {
    env.state()
        .borrow_mut()
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|entry| entry.quest_id == quest_id)
        .expect("seeded quest entry")
        .currency_rewards
        .clear();
}

#[cfg(feature = "client-retail")]
#[test]
fn quest_log_currency_absent_records_return_no_values() {
    let env = startup_env();
    let quest_id = mixed_quest_id(&env);
    seed_single_log_currency(&env, quest_id);
    env.exec(&format!(
        "local get = C_TooltipInfo.GetQuestLogCurrency; local data = get('reward', 1, {quest_id}); assert(select('#', get('reward', 1, {quest_id})) == 1 and data and data.id == 2245, 'positive control: present record must return its currency')"
    ))
    .unwrap();
    clear_log_currencies(&env, quest_id);
    env.exec(
        r#"
        local get = C_TooltipInfo.GetQuestLogCurrency
        assert(select('#', get('reward', 1)) == 0, 'absent reward record must return no values')
        assert(select('#', get('choice', 1)) == 0, 'absent choice record must return no values')
        assert(select('#', get('required', 1)) == 0, 'absent required record must return no values')
        assert(select('#', get('reward', 1, 999999)) == 0, 'absent quest must return no values')
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn currency_base_honor_transfer_label() {
    check_base_transfer_label(1792);
}

#[cfg(feature = "client-retail")]
#[test]
fn currency_base_valorstones_transfer_label() {
    check_base_transfer_label(3008);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_currency_hover_does_not_synthesize_zero_amount() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    for id in [515, 1792] {
        let mut inputs = xp_inputs(false);
        inputs.flags_0 = Some(0);
        env.state()
            .borrow_mut()
            .currency_tooltip_inputs
            .insert(id, inputs);
    }
    env.exec(FOREVER_OPTIONAL_AMOUNT).unwrap();
}

#[cfg(feature = "client-wowforever")]
const FOREVER_OPTIONAL_AMOUNT: &str = r#"
A_Admin.SetManualClock(100)
local popup=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if popup then popup:GetButton2():Click() end
for _, id in ipairs({515,1792}) do
    A_Admin.SetMerchantCurrencies('['..id..']')
    A_Admin.OpenMerchant(false); A_Admin.AdvanceTime(.6)
    local f=MerchantToken1
    assert(f:IsVisible() and f.currencyID==id)
    A_Admin.SetMouseOverFrame(f); f:GetScript('OnEnter')(f)
    local data=GameTooltip:GetPrimaryTooltipData()
    assert(data.id==id and #data.lines==2, 'omitted amount produced an amount-dependent row')
    GameTooltip:SetCurrencyByID(id,99)
    data=GameTooltip:GetPrimaryTooltipData()
    assert(data.id==id and data.lines[3] and data.lines[3].leftText==XP..': 99')
    GameTooltip:Hide(); HideUIPanel(MerchantFrame)
end
"#;
