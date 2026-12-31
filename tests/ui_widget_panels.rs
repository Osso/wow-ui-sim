#![cfg(not(feature = "client-wrath"))]
//! Every widget type of `Enum.UIWidgetVisualizationType` in the stock top-center panel:
//! a record that `A_Admin.SetUIWidgetSet` supplies shows, and a second record replaces it.
//! Wrath has no `Blizzard_UIWidgets`.

use serde_json::{Value, json};
use std::collections::BTreeMap;
use wow_ui_sim::lua_api::WowLuaEnv;

const FIRST_WIDGET: usize = 780_000;

/// The record fields and the expected text of one round.
type Round = fn(u32) -> (Value, String);

struct Case {
    name: &'static str,
    /// Lua expression of what the player sees; `w` is the widget frame.
    seen: &'static str,
    round: Round,
}

const fn case(name: &'static str, seen: &'static str, round: Round) -> Case {
    Case { name, seen, round }
}

fn currency(text: String) -> Value {
    json!({
        "iconFileID": 134400, "leadingText": "", "text": text, "tooltip": "",
        "isCurrencyMaxed": false, "textFontType": 0, "textSizeType": 0,
        "textEnabledState": 1, "iconSizeType": 0, "updateAnimType": 0
    })
}

/// `n + 1` currencies, and their texts as `pool_texts` returns them.
fn currencies(n: u32) -> (Value, String) {
    let texts: Vec<String> = (0..=n).map(|index| format!("{n}0{index}")).collect();
    let records = texts.iter().cloned().map(currency).collect();
    (Value::Array(records), texts.join(","))
}

fn zone(n: u32) -> Value {
    json!({
        "state": 0, "activeState": 1, "fillType": 0, "min": 0, "max": 100,
        "current": 20 * n, "capturePoint": 75, "tooltip": format!("Zone {n}")
    })
}

fn tug_icon() -> Value {
    json!({"sourceType": 0, "sourceID": 0, "sizeType": 0, "tooltip": "", "tooltipLoc": 0})
}

fn spell(n: u32) -> Value {
    json!({
        "spellID": 133, "shownState": 1, "enabledState": 1, "tooltip": "",
        "text": format!("Spell {n}"), "stackDisplay": n, "iconSizeType": 0,
        "iconDisplayType": 0, "textShownState": 0, "borderColor": 0, "textFontType": 0,
        "textSizeType": 0, "hAlignType": 0, "tint": 0, "showGlowState": 0,
        "showAsEarned": false
    })
}

fn item(n: u32) -> Value {
    json!({
        "itemID": 6948, "stackCount": null, "overrideItemName": format!("Item {n}"),
        "infoText": format!("Info {n}"), "overrideTooltip": null, "textDisplayStyle": 1,
        "tooltipEnabled": true, "iconSizeType": 0, "infoTextEnabledState": 1,
        "showAsEarned": false, "itemNameTextFontType": 0, "itemNameTextSizeType": 0,
        "infoTextFontType": 0, "infoTextSizeType": 0, "itemNameCustomColor": 0,
        "itemNameCustomColorOverrideState": 0
    })
}

const CASES: &[Case] = &[
    case(
        "CaptureBar",
        "w.tooltip .. '/' .. math.floor(w.LeftBar:GetWidth() + 0.5)",
        |n| {
            let center = 25 * n;
            let fields = json!({
                "barValue": 60, "barMinValue": 0, "barMaxValue": 100, "neutralZoneSize": 0,
                "neutralZoneCenter": center, "tooltip": format!("Capture {n}"),
                "glowAnimType": 0, "fillDirectionType": 1, "tooltipLoc": 0
            });
            // The stock bar is 124 wide; its left part ends at the neutral zone.
            (fields, format!("Capture {n}/{}", 31 * n))
        },
    ),
    case(
        "StatusBar",
        "w.Label:GetText() .. '/' .. w.Bar.Label:GetText()",
        |n| {
            let fields = json!({
                "barMin": 0, "barMax": 100, "barValue": 30 * n, "text": format!("Status {n}"),
                "tooltip": "", "barValueTextType": 2, "overrideBarText": "",
                "overrideBarTextShownType": 0, "colorTint": 0, "partitionValues": [],
                "tooltipLoc": 0, "fillMotionType": 0, "barTextEnabledState": 1,
                "barTextFontType": 0, "barTextSizeType": 0, "textEnabledState": 1,
                "textFontType": 0, "textSizeType": 0, "glowAnimType": 0, "showGlowState": 0,
                "fillMinOpacity": 0, "fillMaxOpacity": 0
            });
            (fields, format!("Status {n}/{}", 30 * n))
        },
    ),
    case(
        "DoubleStatusBar",
        "w.Label:GetText() .. '/' .. w.LeftBar:GetValue() .. '/' .. w.RightBar:GetValue()",
        |n| {
            let fields = json!({
                "leftBarMin": 0, "leftBarMax": 100, "leftBarValue": 10 * n,
                "leftBarTooltip": "", "rightBarMin": 0, "rightBarMax": 100,
                "rightBarValue": 40 * n, "rightBarTooltip": "", "barValueTextType": 2,
                "text": format!("Double {n}"), "leftBarTooltipLoc": 0,
                "rightBarTooltipLoc": 0, "fillMotionType": 0
            });
            (fields, format!("Double {n}/{}/{}", 10 * n, 40 * n))
        },
    ),
    case("UnitPowerBar", "w.Label:GetText()", |n| {
        let fields = json!({
            "barMin": 0, "barMax": 100, "barValue": 25 * n, "tooltip": "",
            "barValueTextType": 2, "overrideBarText": "", "overrideBarTextShownType": 0,
            "tooltipLoc": 0, "fillMotionType": 0, "flashBlendModeType": 0,
            "sparkBlendModeType": 0, "flashMomentType": 0,
            "textureKit": "bastionanima-horizontal"
        });
        (fields, (25 * n).to_string())
    }),
    case(
        "FillUpFrames",
        "w.fillUpFramePool:GetNumActive() .. '/' .. w.tooltip",
        |n| {
            let fields = json!({
                "fillMin": 0, "fillMax": 100, "fillValue": 50, "numTotalFrames": n + 2,
                "numFullFrames": n, "pulseFillingFrame": false,
                "tooltip": format!("Fill {n}"), "tooltipLoc": 0,
                "textureKit": "dragonriding_vigor"
            });
            (fields, format!("{}/Fill {n}", n + 2))
        },
    ),
    case("TugOfWar", "w.currentValue .. '/' .. w.tooltip", |n| {
        let fields = json!({
            "minValue": 0, "maxValue": 100, "currentValue": 30 * n,
            "neutralZoneCenter": 50, "neutralZoneSize": 20, "leftIconInfo": tug_icon(),
            "rightIconInfo": tug_icon(), "glowAnimType": 0, "tooltip": format!("Tug {n}"),
            "tooltipLoc": 0, "neutralFillStyle": 0, "markerArrowShownState": 0
        });
        (fields, format!("{}/Tug {n}", 30 * n))
    }),
    case(
        "DiscreteProgressSteps",
        "shown_steps(w) .. '/' .. w.tooltip",
        |n| {
            let fields = json!({
                "tooltip": format!("Steps {n}"), "progressMin": 0, "progressMax": 100,
                "progressVal": 25 * n, "numSteps": 4, "tooltipLoc": 0
            });
            (fields, format!("{n}/Steps {n}"))
        },
    ),
    case("IconAndText", "w.Text:GetText()", |n| {
        let fields = json!({
            "state": 1, "text": format!("Icon text {n}"), "tooltip": "",
            "dynamicTooltip": "", "tooltipLoc": 0, "shiftTextType": 0
        });
        (fields, format!("Icon text {n}"))
    }),
    case("IconTextAndBackground", "w.Text:GetText()", |n| {
        let text = format!("Background {n}");
        (json!({"text": text}), text)
    }),
    case(
        "DoubleIconAndText",
        "text_of(w.Label, w.Left.Text, w.Right.Text)",
        |n| {
            let fields = json!({
                "label": format!("Label {n}"), "leftText": format!("L{n}"), "leftTooltip": "",
                "rightText": format!("R{n}"), "rightTooltip": "", "tooltipLoc": 0
            });
            (fields, format!("Label {n}/L{n}/R{n}"))
        },
    ),
    case("TextWithState", "w.Text:GetText()", |n| {
        let fields = json!({
            "enabledState": 1, "text": format!("State {n}"), "tooltip": "",
            "textSizeType": 0, "fontType": 0, "bottomPadding": 0, "tooltipLoc": 0,
            "hAlign": 0
        });
        (fields, format!("State {n}"))
    }),
    case("TextWithSubtext", "text_of(w.Text, w.SubText)", |n| {
        let fields = json!({
            "enabledState": 1, "text": format!("Main {n}"), "widgetWidth": 0,
            "tooltip": "", "textSizeType": 0, "fontType": 0, "tooltipLoc": 0, "hAlign": 0,
            "subText": format!("Sub {n}"), "subTextSizeType": 0, "subTextFontType": 0,
            "subTextHAlign": 0, "subTextEnabledState": 1, "spacing": 0
        });
        (fields, format!("Main {n}/Sub {n}"))
    }),
    case("BulletTextList", "pool_texts(w.linePool)", |n| {
        let lines: Vec<String> = (0..=n).map(|index| format!("Line {n}{index}")).collect();
        (json!({"enabledState": 1, "lines": lines}), lines.join(","))
    }),
    case("TextureAndText", "w.Text:GetText()", |n| {
        let fields = json!({
            "text": format!("Texture {n}"), "tooltip": "", "tooltipLoc": 0,
            "textSizeType": 0, "textFormatType": 0, "updateAnimType": 0
        });
        (fields, format!("Texture {n}"))
    }),
    case("TextureAndTextRow", "pool_texts(w.entryPool)", |n| {
        let entries = json!([
            {"text": format!("Row {n}a"), "tooltip": ""},
            {"text": format!("Row {n}b"), "tooltip": ""}
        ]);
        let fields = json!({
            "entries": entries, "textSizeType": 0, "groupAlignment": 0,
            "fixedWidth": null, "tooltipLoc": 0
        });
        (fields, format!("Row {n}a,Row {n}b"))
    }),
    case("TextColumnRow", "pool_texts(w.entryPool)", |n| {
        let column = |side| {
            let text = format!("Column {n}{side}");
            json!({"text": text, "enabledState": 1, "hAlign": 0, "columnWidth": 80})
        };
        let fields = json!({
            "entries": [column("a"), column("b")], "textSizeType": 0, "fontType": 0,
            "tooltip": "", "tooltipLoc": 0, "bottomPadding": 0
        });
        (fields, format!("Column {n}a,Column {n}b"))
    }),
    case("HorizontalCurrencies", "pool_texts(w.currencyPool)", |n| {
        let (records, texts) = currencies(n);
        (json!({"currencies": records, "tooltipLoc": 0}), texts)
    }),
    case(
        "IconTextAndCurrencies",
        "w.Text:GetText() .. '/' .. pool_texts(w.currencyPool)",
        |n| {
            let (records, texts) = currencies(n);
            let fields = json!({
                "enabledState": 1, "descriptionShownState": 0,
                "descriptionEnabledState": 1, "text": format!("Cost {n}"),
                "description": "", "currencies": records, "tooltipLoc": 0
            });
            (fields, format!("Cost {n}/{texts}"))
        },
    ),
    case(
        "StackedResourceTracker",
        "pool_texts(w.resourcePool)",
        |n| {
            let (records, texts) = currencies(n);
            (json!({"resources": records, "tooltipLoc": 0}), texts)
        },
    ),
    case(
        "ScenarioHeaderCurrenciesAndBackground",
        "w.HeaderText:GetText() .. '/' .. pool_texts(w.currencyPool)",
        |n| {
            let (records, texts) = currencies(n);
            let fields = json!({"currencies": records, "headerText": format!("Stage {n}")});
            (fields, format!("Stage {n}/{texts}"))
        },
    ),
    case(
        "ScenarioHeaderTimer",
        "text_of(w.HeaderText, w.Timer.Text)",
        |n| {
            let fields = json!({
                "timerMin": 0, "timerMax": 600, "timerValue": 60 * n + 5,
                "headerText": format!("Timer {n}"), "timerTooltip": ""
            });
            (fields, format!("Timer {n}/0{n}:05"))
        },
    ),
    case(
        "ScenarioHeaderDelves",
        "text_of(w.HeaderText, w.TierFrame.Text)",
        |n| {
            let (records, _) = currencies(n);
            let reward = json!({"shownState": 0, "earnedTooltip": "", "unearnedTooltip": ""});
            let fields = json!({
                "headerText": format!("Delve {n}"), "tooltip": "", "tooltipLoc": 0,
                "tierText": n.to_string(), "tierTooltipSpellID": 133, "currencies": records,
                "spells": [], "rewardInfo": reward
            });
            (fields, format!("Delve {n}/{n}"))
        },
    ),
    case("DoubleStateIconRow", "w.iconPool:GetNumActive()", |n| {
        let icon = json!({"iconState": 1, "state1Tooltip": "One", "state2Tooltip": "Two"});
        let left = vec![icon.clone(); n as usize];
        let fields = json!({"leftIcons": left, "rightIcons": [icon], "tooltipLoc": 0});
        (fields, (n + 1).to_string())
    }),
    case("ZoneControl", "w.entryPool:GetNumActive()", |n| {
        let zones = vec![zone(n); n as usize];
        let fields = json!({
            "mode": 0, "leadingEdgeType": 0, "dangerFlashType": 0, "zoneEntries": zones,
            "tooltipLoc": 0
        });
        (fields, n.to_string())
    }),
    case(
        "CaptureZone",
        "w.lastVals.current .. '/' .. w.Zone.tooltip",
        |n| {
            let fields = json!({
                "mode": 0, "leadingEdgeType": 0, "dangerFlashType": 0, "zoneInfo": zone(n),
                "tooltipLoc": 0
            });
            (fields, format!("{}/Zone {n}", 20 * n))
        },
    ),
    case(
        "SpellDisplay",
        "text_of(w.Spell.Text, w.Spell.StackCount)",
        |n| {
            (
                json!({"spellInfo": spell(n), "tooltipLoc": 0}),
                format!("Spell {n}/{n}"),
            )
        },
    ),
    case(
        "ItemDisplay",
        "text_of(w.Item.ItemName, w.Item.InfoText)",
        |n| {
            (
                json!({"itemInfo": item(n), "tooltipLoc": 0}),
                format!("Item {n}/Info {n}"),
            )
        },
    ),
    case(
        "ButtonHeader",
        "w.HeaderText:GetText() .. '/' .. w.buttonPool:GetNumActive()",
        |n| {
            let button = json!({
                "spellID": 133, "tooltip": "", "icon": 134400, "enabledState": 1,
                "cooldownType": 0
            });
            let fields = json!({
                "headerText": format!("Buttons {n}"), "tooltip": "", "tooltipLoc": 0,
                "buttons": vec![button; n as usize]
            });
            (fields, format!("Buttons {n}/{n}"))
        },
    ),
    case(
        "PreyHuntProgress",
        "w.StateTexture:GetAtlas():lower() .. '/' .. w.tooltip",
        |n| {
            let atlas = [
                "ui-prey-targeticon-regular",
                "ui-prey-targeticon-inprogress",
            ];
            let fields = json!({
                "progressState": n - 1, "tooltip": format!("Prey {n}"), "tooltipLoc": 0
            });
            (fields, format!("{}/Prey {n}", atlas[n as usize - 1]))
        },
    ),
    case("TextureWithAnimation", "w.tooltip", |n| {
        let tooltip = format!("Animated {n}");
        (json!({"tooltip": tooltip, "tooltipLoc": 0}), tooltip)
    }),
    case(
        "MapPinAnimation",
        "math.floor(w.Background:GetWidth() - UIParent:GetWidth() + 0.5) - glow_padding",
        |n| {
            let fields = json!({"animType": 0, "widgetSizeSetting": 10 * n});
            (fields, (10 * n).to_string())
        },
    ),
    case("Spacer", "w:GetWidth() .. 'x' .. w:GetHeight()", |n| {
        let fields = json!({"widgetWidth": 20 * n, "widgetHeight": 10 * n});
        (fields, format!("{}x{}", 20 * n, 10 * n))
    }),
];

/// The fields that every record has, below the fields of the type.
fn complete_record(order: usize, fields: Value) -> Value {
    let mut record = json!({
        "widgetSizeSetting": 0, "textureKit": "", "frameTextureKit": "", "hasTimer": false,
        "orderIndex": order, "widgetTag": "", "inAnimType": 0, "outAnimType": 0,
        "widgetScale": 0, "layoutDirection": 0, "modelSceneLayer": 0,
        "scriptedAnimationEffectID": 0
    });
    let target = record.as_object_mut().expect("record object");
    // `IconAndText` has the field `state` in place of `shownState`; `SpellDisplay` has it in `spellInfo`.
    if fields.get("state").is_none() && fields.get("spellInfo").is_none() {
        target.insert("shownState".into(), json!(1));
    }
    let Value::Object(fields) = fields else {
        panic!("the fields of a record are an object");
    };
    target.extend(fields);
    record
}

/// Supplies the record `n` of each case that `is_supplied` names.
fn supply(env: &WowLuaEnv, n: u32, is_supplied: fn(&Case) -> bool) {
    let widget = |(index, case): (usize, &Case)| {
        let record = complete_record(index, (case.round)(n).0);
        let mut visualization = serde_json::Map::new();
        visualization.insert(case.name.into(), record);
        json!({"widgetID": FIRST_WIDGET + index, "visualization": visualization})
    };
    let cases = CASES.iter().enumerate();
    let supplied = cases.filter(|(_, case)| is_supplied(case));
    let widgets: Vec<Value> = supplied.map(widget).collect();
    let set = json!({"layoutDirection": 0, "verticalPadding": 0, "widgets": widgets});
    env.exec(&format!("A_Admin.SetUIWidgetSet(1, [==[{set}]==])"))
        .expect("supply the widget set");
}

const READERS: &str = r#"
    local glow_padding = 16 -- DEFAULT_GLOW_PADDING of the template
    local function text_of(...)
        local texts = {}
        for index, region in ipairs({...}) do texts[index] = tostring(region:GetText()) end
        return table.concat(texts, '/')
    end
    local function pool_texts(pool)
        local texts = {}
        for frame in pool:EnumerateActive() do table.insert(texts, frame.Text:GetText()) end
        table.sort(texts)
        return table.concat(texts, ',')
    end
    local function shown_steps(w)
        local count = 0
        for _, step in ipairs(w.Steps.EnabledArray) do
            if step:IsShown() then count = count + 1 end
        end
        return count
    end
"#;

fn seen(env: &WowLuaEnv, index: usize, case: &Case) -> String {
    let id = FIRST_WIDGET + index;
    let Case { name, seen, .. } = case;
    env.eval(&format!(
        r#"{READERS}
        local w = UIWidgetTopCenterContainerFrame.widgetFrames[{id}]
        if not w then return 'no frame' end
        if w.widgetType ~= Enum.UIWidgetVisualizationType.{name} then return 'wrong type' end
        if not w:IsVisible() then return 'not visible' end
        return tostring({seen})"#
    ))
    .unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn game_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    let game = wow_ui_sim::screen::ScreenKind::Game;
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, game);
    env
}

/// The stock template of `UnitPowerBar` is a plain Frame, but `DisplayBarValue`
/// (`Blizzard_UIWidgetTemplateBase.lua`) calls `GetStatusBarTexture` on it. The error stops the
/// panel, so this type has its own test.
fn stops_the_stock_panel(case: &Case) -> bool {
    case.name == "UnitPowerBar"
}

#[test]
fn stock_top_center_panel_shows_two_supplied_records_of_every_other_widget_type() {
    crate::common::with_timeout(120, || {
        let env = game_env();
        let types: i64 = env
            .eval("local n = 0 for _ in pairs(Enum.UIWidgetVisualizationType) do n = n + 1 end return n")
            .unwrap();
        assert_eq!(CASES.len() as i64, types, "one case per widget type");
        env.state().borrow_mut().lua_errors.clear();
        for n in [1, 2] {
            supply(&env, n, |case| !stops_the_stock_panel(case));
            let mut observed = BTreeMap::new();
            let mut expected = BTreeMap::new();
            let cases = CASES.iter().enumerate();
            for (index, case) in cases.filter(|(_, case)| !stops_the_stock_panel(case)) {
                observed.insert(case.name, seen(&env, index, case));
                expected.insert(case.name, (case.round)(n).1);
            }
            assert_eq!(observed, expected, "round {n}");
        }
        let errors = env.state().borrow().lua_errors.clone();
        assert!(errors.is_empty(), "{errors:?}");
    });
}

#[test]
fn the_unit_power_bar_shows_its_value_before_the_error_of_the_stock_template() {
    crate::common::with_timeout(120, || {
        let env = game_env();
        env.state().borrow_mut().lua_errors.clear();
        supply(&env, 1, stops_the_stock_panel);
        let mut cases = CASES.iter().enumerate();
        let (index, case) = cases
            .find(|(_, case)| stops_the_stock_panel(case))
            .expect("the case of UnitPowerBar");
        assert_eq!(seen(&env, index, case), "25");
        let errors = env.state().borrow().lua_errors.clone();
        let is_stock_error = |error: &String| error.contains("'GetStatusBarTexture' (a nil value)");
        assert!(
            !errors.is_empty() && errors.iter().all(is_stock_error),
            "{errors:?}"
        );
    });
}
