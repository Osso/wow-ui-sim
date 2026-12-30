use std::path::PathBuf;

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, find_toc_file};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;
use wow_ui_sim::toc::TocFile;

#[path = "common/toc_layout.rs"]
mod toc_layout;

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available")
}

fn token_ui_dir() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_TokenUI")
}

fn token_ui_toc() -> PathBuf {
    find_toc_file(&token_ui_dir()).expect("Blizzard_TokenUI TOC resolves")
}

const ALL_GLUE_SCREENS: &[ScreenKind] = &[
    ScreenKind::Login,
    ScreenKind::CharacterSelect,
    ScreenKind::CharacterCreate,
];

const TOKEN_UI_MIXINS: &[&str] = &[
    "TokenHeaderMixin",
    "TokenEntryMixin",
    "TokenEntryAccountWideIconMixin",
    "TokenSubHeaderMixin",
    "TokenSubHeaderToggleCollapseButtonMixin",
    "TokenFrameMixin",
    "TokenFramePopupMixin",
    "InactiveCurrencyCheckboxMixin",
    "BackpackCurrencyCheckboxMixin",
    "BackpackTokenFrameMixin",
    "BackpackTokenMixin",
];

const CURRENCY_TRANSFER_MIXINS: &[&str] = &[
    "CurrencyTransferSystemMixin",
    "CurrencyTransferToggleButtonMixin",
    "CurrencyTransferMenuMixin",
    "CurrencyTransferBalancePreviewMixin",
    "CurrencyTransferConfirmButtonMixin",
    "CurrencyTransferCancelButtonMixin",
    "CurrencyTransferAmountSelectorMixin",
    "CurrencyTransferAmountInputBoxMixin",
    "CurrencyTransferCostDisplayMixin",
    "CurrencyTransferSourceSelectorMixin",
    "CurrencyTransferLogMixin",
    "CurrencyTransferLogEntryMixin",
    "CurrencyTransferLogToggleButtonMixin",
];

const NAMED_TOPLEVEL_FRAMES: &[&str] = &[
    "TokenFrame",
    "CurrencyTransferLog",
    "TokenFramePopup",
    "CurrencyTransferMenu",
    "BackpackTokenFrame",
];

fn fresh_game_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }
    wow_ui_sim::xml::register_intrinsic_templates();
    env
}

fn load_full_game_ui() -> WowLuaEnv {
    let env = fresh_game_env();

    let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Game);
    for (name, toc_path) in &addons {
        load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }

    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

#[test]
fn find_toc_file_resolves_bare_toc() {
    let resolved = find_toc_file(&token_ui_dir()).expect("TokenUI TOC resolves");
    assert_eq!(
        resolved.file_name().and_then(|name| name.to_str()),
        Some(toc_layout::expected_toc_name("Blizzard_TokenUI").as_str()),
        "find_toc_file resolves the active profile's TokenUI TOC: Retail ships the bare \
         `Blizzard_TokenUI.toc`, PTR/Forever the unified bare TOC, Mists the `_Mists` \
         companion and Era/Anniversary the bare classic TOC"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn hidden_currency_transfer_input_waits_for_menu_visibility() {
    let env = load_full_game_ui();
    let menu_state: (bool, Option<i32>) = env
        .eval("return CurrencyTransferMenu:IsShown(), CurrencyTransferMenu:GetCurrencyID()")
        .expect("the original transfer menu should load hidden without a selected currency");
    assert_eq!(menu_state, (false, None));
    let maxima: (f64, f64) = env
        .eval("return C_CurrencyInfo.GetMaxTransferableAmountFromQuantity(1560, 100), C_CurrencyInfo.GetMaxTransferableAmountFromQuantity(1792, 100)")
        .expect("supplied transferable currencies retain their calculated maxima");
    assert_eq!(maxima, (76.0, 79.0));
    let errors = env.state().borrow().lua_errors.clone();
    assert!(
        !errors
            .iter()
            .any(|error| error.contains("GetMaxTransferableAmountFromQuantity")),
        "the hidden original input must not dispatch before currency initialization: {errors:?}"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn load_currency_transfer(currency: i32) -> WowLuaEnv {
    let env = load_full_game_ui();
    env.exec(&format!(
        r#"
        A_Admin.SetAccountCurrencyTransferEnabled(true)
        A_Admin.SetCurrencyTransferRules({currency}, {{
            award_condition_met = true, quantity_cap_reached = false, weekly_cap_reached = false,
        }})
        C_CurrencyInfo.RequestCurrencyDataForAccountCharacters()
        A_Admin.SetAccountCharacterCurrencyData({currency}, {{{{
            characterGUID = 'Player-2-00000002', characterName = 'Source',
            fullCharacterName = 'Source-Realm', quantity = 100,
        }}}})
        "#,
    ))
    .unwrap();
    #[cfg(feature = "client-retail")]
    env.complete_account_currency_request(Vec::new()).unwrap();
    #[cfg(feature = "client-wowforever")]
    env.exec("A_Admin.CompleteAccountCurrencyData()").unwrap();
    open_currency_transfer_input(&env, currency);
    env
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_original_currency_input_clamp(currency: i32, expected: i32) {
    let env = load_currency_transfer(currency);
    assert_currency_input_clamp(&env, currency, expected);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const CREATE_TRANSFER_INPUT: &str = r#"
    TransferProbe = CreateFrame('EditBox', nil, UIParent, 'CurrencyTransferAmountInputEditBoxTemplate')
    assert(TransferProbe:IsVisible() and TransferProbe:GetText() == '')
    TransferEdits = {}
    TransferProbe:HookScript('OnTextSet', function(self)
        TransferEdits[#TransferEdits + 1] = 'set:' .. self:GetText()
    end)
    TransferProbe:HookScript('OnTextChanged', function(self, origin)
        TransferEdits[#TransferEdits + 1] = 'changed:' .. self:GetText() .. ':' .. tostring(origin)
    end)
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_transfer_editbox_notifies_for_changes_not_empty_or_equal_writes() {
    let env = load_currency_transfer(1560);
    env.exec(CREATE_TRANSFER_INPUT).unwrap();
    env.fire_on_update(0.016).unwrap();
    let initial: (String, Option<i32>, String) = env.eval(
        "return TransferProbe:GetText(), TransferProbe.currentValue, table.concat(TransferEdits, ',')",
    ).unwrap();
    // R88h259: the constructor has a pending change even without SetText.
    assert_eq!((&initial.0[..], initial.1), ("0", Some(0)));
    assert!(initial.2.contains("changed:0:false"));
    // The stock handler writes "0" in that callback. Its own change is sent in the next update.
    env.fire_on_update(0.016).unwrap();
    env.exec("TransferEdits = {}; TransferProbe:SetText(TransferProbe:GetText())")
        .unwrap();
    env.fire_on_update(0.016).unwrap();
    assert!(env.eval::<bool>("return #TransferEdits == 0").unwrap());
    for number in [11, 29] {
        assert_transfer_edit(&env, number);
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_transfer_edit(env: &WowLuaEnv, number: i32) {
    env.exec(&format!(
        "TransferEdits = {{}}; TransferProbe:SetNumber({number}); \
        TransferProbe:SetText('{number}'); TransferProbe:SetNumber({number})"
    ))
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    let observed: (i32, String) = env
        .eval("return TransferProbe.currentValue, table.concat(TransferEdits, ',')")
        .unwrap();
    assert_eq!(
        observed,
        (number, format!("set:{number},changed:{number}:false"))
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn open_currency_transfer_input(env: &WowLuaEnv, currency: i32) {
    env.exec(&format!(
        r#"
        local menu = CurrencyTransferMenu
        menu:OnCurrencyTransferRequested({currency})
        assert(menu:IsVisible() and menu:GetCurrencyID() == {currency})
        assert(menu:GetSourceCharacterCurrencyQuantity() == 100)
        local input = menu.Content.AmountSelector.InputBox
        input:SetFocus()
        input:HighlightText()
        "#,
    ))
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_currency_input_clamp(env: &WowLuaEnv, currency: i32, expected: i32) {
    for digit in ["9", "9", "9"] {
        env.send_key_press(digit, Some(digit)).unwrap();
        env.fire_on_update(0.016).unwrap();
    }
    let (amount, enabled): (i32, bool) = env
        .eval(
            "local content = CurrencyTransferMenu.Content; \
             return content.AmountSelector.InputBox:GetNumber(), content.ConfirmButton:IsEnabled()",
        )
        .unwrap();
    assert_eq!((amount, enabled), (expected, true), "currency {currency}");
    let state = env.state().borrow();
    assert!(
        !state
            .lua_errors
            .iter()
            .any(|error| error.contains("GetMaxTransferableAmountFromQuantity")),
        "currency {currency}: hidden startup or typed input logged a Usage error: {:?}",
        state.lua_errors
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_currency_transfer_input_clamps_war_resources() {
    assert_original_currency_input_clamp(1560, 76);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_currency_transfer_input_clamps_honor() {
    assert_original_currency_input_clamp(1792, 79);
}

#[cfg(feature = "client-wowforever")]
fn load_forever_game_ui() -> WowLuaEnv {
    let env = fresh_game_env();
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_currency_catalog_matches_camelot_panel_and_backpack() {
    let env = load_forever_game_ui();
    env.exec(r#"
        TokenFrame:Update()
        BackpackTokenFrame:Update()
        local provider = TokenFrame.ScrollBox:GetDataProvider()
        local expected = {[515]={'Darkmoon Prize Ticket',3}, [3402]={"Merchant's Favor",2}}
        for id, values in pairs(expected) do
            local row = assert(provider:FindElementDataByPredicate(function(data) return data.currencyID == id end))
            assert(row.name == values[1] and row.quantity == values[2])
        end
        assert(not provider:FindByPredicate(function(data) return data.currencyID == 2245 end))
        for index, id in ipairs({515,3402}) do
            local button = assert(BackpackTokenFrame.Tokens[index])
            assert(button.currencyID == id and tonumber(button.Count:GetText()) == expected[id][2])
        end
    "#).unwrap();
}

#[cfg(feature = "client-wowforever")]
const FOREVER_CURRENCY_LIST: &str = r#"
        -- The hidden original Camelot instance still exposes its list projection.
        TokenFrame:Update()
        assert(TokenFrame.DetailFrame and TokenFrame.ScrollBox:GetDataProvider():GetSize() > 0)
        local C = C_CurrencyInfo
        local initial = C.GetCurrencyListSize()
        assert(C.GetCurrencyListInfo(1).isHeaderExpanded)
        C.ExpandCurrencyList(1, false)
        TokenFrame:Update()
        assert(TokenFrame.ScrollBox:GetDataProvider():GetSize() < initial)
        assert(not C.GetCurrencyListInfo(1).isHeaderExpanded)
        C.ExpandCurrencyList(1, true)
        TokenFrame:Update()
        assert(TokenFrame.ScrollBox:GetDataProvider():GetSize() == initial)
        local function find(id)
            for i=1,C.GetCurrencyListSize() do
                if C.GetCurrencyListInfo(i).currencyID == id then return i end
            end
        end
        for _, id in ipairs({515, 3402}) do C.SetCurrencyBackpackByID(id, false) end
        for _, id in ipairs({3468, 3469}) do
            local index = assert(find(id))
            assert(TokenFrame:SetTokenWatched(index, true))
            assert(C.GetBackpackCurrencyInfo(1).currencyTypesID == id)
            C.SetCurrencyBackpackByID(id, false)
            assert(C.GetBackpackCurrencyInfo(1) == nil)
            C.SetCurrencyUnused(index, true)
            TokenFrame:Update()
            local moved = assert(find(id))
            assert(moved ~= index and C.GetCurrencyListInfo(moved).isTypeUnused)
            assert(C.GetCurrencyListInfo(moved - 1).name == 'Unused')
            assert(TokenFrame.ScrollBox:GetDataProvider():Find(moved).isTypeUnused)
            C.SetCurrencyUnused(moved, false)
            TokenFrame:Update()
            assert(find(id) == index and not C.GetCurrencyListInfo(index).isTypeUnused)
            assert(not TokenFrame.ScrollBox:GetDataProvider():Find(index).isTypeUnused)
        end
    "#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_currency_list_uses_original_character_panel() {
    let env = load_forever_game_ui();
    env.exec(FOREVER_CURRENCY_LIST)
        .expect("selected Camelot currency list, watch and checkbox behavior");
}

#[cfg(feature = "client-wowforever")]
const FOREVER_CURRENCY_ACCOUNT: &str = r#"
        local C = C_CurrencyInfo
        A_Admin.SetAccountCurrencyTransferEnabled(true)
        TokenFrame:Update()
        local baseCount = C.GetCurrencyListSize()
        C.SetCurrencyFilter(Enum.CurrencyFilterType.DiscoveredAndAllAccountTransferable)
        assert(C.GetCurrencyFilter() == Enum.CurrencyFilterType.DiscoveredAndAllAccountTransferable)
        assert(C.DoesCurrentFilterRequireAccountCurrencyData())
        C.RequestCurrencyDataForAccountCharacters()
        assert(not C.IsAccountCharacterCurrencyDataReady())
        TokenFrame:Update()
        assert(TokenFrame.LoadingSpinner:IsShown() and not TokenFrame.ScrollBox:IsShown())
        A_Admin.SetAccountCharacterCurrencyData(1792, {{characterGUID='Player-2-00000002', characterName='Source', fullCharacterName='Source-Realm', quantity=100}})
        A_Admin.SetAccountCharacterCurrencyData(1560, {{characterGUID='Player-2-00000002', characterName='Source', fullCharacterName='Source-Realm', quantity=55}})
        A_Admin.CompleteAccountCurrencyData()
        assert(C.IsAccountCharacterCurrencyDataReady())
        TokenFrame:Update()
        assert(not TokenFrame.LoadingSpinner:IsShown() and TokenFrame.ScrollBox:IsShown())
        assert(TokenFrame.ScrollBox:GetDataProvider():GetSize() == baseCount + 1)
        assert(TokenFrame.ScrollBox:GetDataProvider():Find(baseCount + 1).currencyID == 1560)
        C.SetCurrencyFilter(Enum.CurrencyFilterType.DiscoveredOnly)
        assert(C.GetCurrencyListSize() == baseCount)
        assert(not C.DoesCurrentFilterRequireAccountCurrencyData())
        assert(C.GetCurrencyFilter() == Enum.CurrencyFilterType.DiscoveredOnly)
        assert(C.IsAccountTransferableCurrency(1792))
        assert(not C.IsAccountTransferableCurrency(999999))
        A_Admin.SetCurrencyTransferRules(1792, {award_condition_met=true, quantity_cap_reached=false, weekly_cap_reached=false})
        assert(C.CanTransferCurrency(1792))
        A_Admin.SetCurrencyTransferInProgress(true)
        assert(C.IsCurrencyTransferInProgress())
        assert(not C.CanTransferCurrency(1792))
        A_Admin.SetCurrencyTransferInProgress(false)
        assert(not C.IsCurrencyTransferInProgress())
        assert(C.CanTransferCurrency(1792))
    "#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_currency_account_filters_and_transfer_state() {
    let env = load_forever_game_ui();
    env.exec(FOREVER_CURRENCY_ACCOUNT)
        .expect("original Camelot currency filter waits for supplied response and transfer state");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_currency_container_alert_uses_amount_threshold() {
    let env = load_forever_game_ui();
    env.exec(
        r#"
        local alert = CurrencyContainerUtil.GetCurrencyContainerInfoForAlert
        local expected = C_CurrencyInfo.GetCurrencyContainerInfo(2003, 25)
        assert(C_CurrencyInfo.IsCurrencyContainer(2003, 25))
        local name, icon, amount, quality = alert(2003, 25, 'raw', 123, 7)
        assert(name == expected.name and name ~= 'raw' and icon == expected.icon)
        assert(amount == expected.displayAmount and quality == expected.quality)
        assert(not C_CurrencyInfo.IsCurrencyContainer(2003, 24))
        name, icon, amount, quality = alert(2003, 24, 'raw', 123, 7)
        assert(name == 'raw' and icon == 123 and amount == 24 and quality == 7)
        assert(not C_CurrencyInfo.IsCurrencyContainer(999999, 100))
    "#,
    )
    .expect("selected CurrencyContainerUtil preserves the amount-dependent display branch");
}

#[cfg(feature = "client-retail")]
#[test]
fn currency_transfer_menu_clamps_to_account_source_quantity_and_cost() {
    let env = load_full_game_ui();
    let rate_examples: (f64, f64, f64) = env
        .eval(
            "return C_CurrencyInfo.GetMaxTransferableAmountFromQuantity(1560, 100), \
             C_CurrencyInfo.GetCostToTransferCurrency(1560, 76), \
             C_CurrencyInfo.GetCostToTransferCurrency(1560, 77)",
        )
        .expect("currency transfer APIs should use the supplied rate row");
    assert_eq!(rate_examples, (76.0, 99.0, 101.0));
    env.exec(
        r#"
            A_Admin.SetAccountCurrencyTransferEnabled(true)
            A_Admin.SetCurrencyTransferRules(1792, {
                award_condition_met = true,
                quantity_cap_reached = false,
                weekly_cap_reached = false,
            })
            ToggleCharacter("TokenFrame")
        "#,
    )
    .expect("the original CharacterFrame path should open TokenFrame");
    env.fire_on_update(0.016)
        .expect("the first update should lay out the TokenFrame ScrollBox");
    env.fire_on_update(0.016)
        .expect("the second update should materialize the TokenFrame rows");
    env.exec(
        r#"
            local scrollBox = TokenFrame.ScrollBox
            assert(TokenFrame:IsShown(), "ToggleCharacter should show TokenFrame")
            assert(scrollBox:GetWidth() > 0 and scrollBox:GetHeight() > 0,
                "TokenFrame ScrollBox should have its laid-out size")
            local provider = assert(scrollBox:GetDataProvider())
            assert(provider:GetSize() > 0, "TokenFrame provider should contain currency rows")
            local foundCurrency = false
            scrollBox:ForEachFrame(function(button)
                if button.elementData.currencyID == 1792 then
                    foundCurrency = true
                    button:Click()
                end
            end)
            assert(foundCurrency, "the laid-out ScrollBox should materialize currency 1792")
            assert(TokenFramePopup:IsShown(), "selecting the currency should open its popup")
            A_Admin.SetAccountCharacterCurrencyData(1792, {
                { characterGUID = 'Player-3-00000003', characterName = 'SourceB', fullCharacterName = 'SourceB-Realm', quantity = 200 },
                { characterGUID = 'Player-2-00000002', characterName = 'SourceA', fullCharacterName = 'SourceA-Realm', quantity = 100 },
            })
        "#,
    )
    .expect("the original TokenFrame should request account currency data");
    env.complete_account_currency_request(Vec::new())
        .expect("account currency completion should publish supplied sources");
    env.exec("TokenFramePopup.CurrencyTransferToggleButton:Click()")
        .expect("the original TokenFrame toggle should open CurrencyTransferMenu");
    let menu_state: (bool, bool, Option<i32>) = env
        .eval(
            "return TokenFramePopup.CurrencyTransferToggleButton:IsEnabled(), \
             CurrencyTransferMenu:IsShown(), CurrencyTransferMenu:GetCurrencyID()",
        )
        .expect("the original toggle should open the selected currency menu");
    assert_eq!(menu_state, (true, true, Some(1792)));

    env.exec("CurrencyTransferMenu.Content.SourceSelector.Dropdown:OpenMenu()")
        .expect("the original source dropdown should open");
    env.exec("CurrencyTransferMenu.Content.AmountSelector.MaxQuantityButton:Click()")
        .expect("the original max button should request the first source maximum");
    env.fire_on_update(0.016)
        .expect("the first frame update should send OnTextChanged, which clamps the amount");
    let first_amount_and_cost: (f64, f64) = env
        .eval(
            "return CurrencyTransferMenu.Content.AmountSelector.InputBox:GetNumber(), \
             CurrencyTransferMenu:GetTotalCurrencyTransferCost()",
        )
        .expect("the first deferred clamp should publish its amount and cost");
    env.exec(
        r#"
            for _, entry in CurrencyTransferMenu.Content.SourceSelector.Dropdown:GetMenuDescription():EnumerateElementDescriptions() do
                local source = entry:GetData()
                if source.characterGUID == 'Player-2-00000002' then
                    entry:Pick({})
                end
            end
        "#,
    )
    .expect("the original source dropdown should select the second account source");
    env.exec("CurrencyTransferMenu.Content.AmountSelector.MaxQuantityButton:Click()")
        .expect("the original max button should request the second source maximum");
    env.fire_on_update(0.016)
        .expect("the second frame update should send OnTextChanged, which clamps the amount");
    let second_amount_and_cost: (f64, f64) = env
        .eval(
            "return CurrencyTransferMenu.Content.AmountSelector.InputBox:GetNumber(), \
             CurrencyTransferMenu:GetTotalCurrencyTransferCost()",
        )
        .expect("the second deferred clamp should publish its amount and cost");
    assert_eq!(first_amount_and_cost, (159.0, 199.0));
    assert_eq!(second_amount_and_cost, (79.0, 99.0));
}

#[test]
fn toc_has_only_title_directive_with_no_dependencies() {
    let toc = TocFile::from_file(&token_ui_toc()).expect("TOC parses");

    assert!(
        !toc.is_load_on_demand(),
        "No `## LoadOnDemand` — TokenUI is eager but the addon \
         attaches its TokenFrame to CharacterFrame which only exists \
         in-game, so `## AllowLoad` (absent) defaults to Game-only \
         which serves the same gating purpose"
    );
    assert!(
        toc.dependencies().is_empty(),
        "No `## Dependencies` / `## RequiredDep` — TokenUI is a \
         minimum-metadata TOC (Title-only); CurrencyTransferMenu \
         inherits from CallbackRegistryMixin which is provided by \
         FrameXML core, no addon-level dep needed. Got: {:?}",
        toc.dependencies()
    );
    assert!(toc.optional_deps().is_empty());
    assert!(toc.saved_variables().is_empty());
    assert!(toc.saved_variables_per_character().is_empty());
    assert!(!toc.is_load_first());
    assert!(!toc.is_secure_env());
    assert!(
        !toc.is_game_type_restricted(),
        "AllowLoadGameType absent → not restricted (false)"
    );
    assert!(toc.default_enabled());
}

#[test]
fn allow_load_absent_defaults_to_game_only_screen() {
    let toc = TocFile::from_file(&token_ui_toc()).expect("TOC parses");

    assert!(
        toc.allows_screen(ScreenKind::Game),
        "AllowLoad absent → toc.rs:305-313 None branch defaults to \
         Game-only — TokenFrame parents to CharacterFrame which only \
         exists in-world"
    );

    for screen in ALL_GLUE_SCREENS {
        assert!(
            !toc.allows_screen(*screen),
            "AllowLoad absent must EXCLUDE glue screen {screen:?} — \
             CharacterFrame and the in-game CharacterFrame token tab \
             do not exist on glue screens"
        );
    }
}

#[test]
fn toc_raw_bytes_pin_single_metadata_directive_and_five_body_files() {
    let raw = std::fs::read_to_string(token_ui_toc()).expect("TOC reads utf-8");

    let expected_lines: &[&str] = if toc_layout::wrath() {
        &[
            "## Interface: 30300",
            "## Title: Blizzard_TokenUI",
            "## Secure: 1",
            "Blizzard_TokenUI.lua",
            "Blizzard_TokenUI.xml",
            "Localization.lua",
        ]
    } else if toc_layout::mists() {
        &[
            "## Title: Blizzard Token UI",
            "## Secure: 1",
            "## AllowLoad: game",
            "## AllowLoadGameType: mists",
            "Cata\\Blizzard_TokenUI.lua",
            "Cata\\Blizzard_TokenUI.xml",
            "Localization.lua",
        ]
    } else if toc_layout::classic_cache() {
        &[
            "## Title: Blizzard Token UI",
            "## Secure: 1",
            "Blizzard_TokenUI.lua",
            "Blizzard_TokenUI.xml",
            "Localization.lua",
        ]
    } else if toc_layout::forever() {
        &[
            "## Title: Blizzard_TokenUI",
            "Blizzard_CurrencyTransfer.lua",
            "Blizzard_CurrencyTransfer.xml",
            "Mainline/Blizzard_TokenUI.lua [ExcludeLoadGameType camelot]",
            "Mainline/Blizzard_TokenUI.xml [ExcludeLoadGameType camelot]",
            "Camelot/Blizzard_TokenUI.lua [AllowLoadGameType camelot]",
            "Camelot/Blizzard_TokenUI.xml [AllowLoadGameType camelot]",
            "Localization.lua",
        ]
    } else if toc_layout::unified_toc_tree() {
        &[
            "## Title: Blizzard_TokenUI",
            "## AllowLoadGameType: standard, camelot, wowhack",
            "Blizzard_CurrencyTransfer.lua",
            "Blizzard_CurrencyTransfer.xml",
            "Mainline/Blizzard_TokenUI.lua",
            "Mainline/Blizzard_TokenUI.xml",
            "Camelot/Blizzard_TokenUI.lua",
            "Localization.lua",
        ]
    } else {
        &[
            "## Title: Blizzard_TokenUI",
            "Blizzard_CurrencyTransfer.lua",
            "Blizzard_CurrencyTransfer.xml",
            "Blizzard_TokenUI.lua",
            "Blizzard_TokenUI.xml",
            "Localization.lua",
        ]
    };

    for directive in expected_lines {
        assert!(
            raw.contains(directive),
            "Raw TOC must pin `{directive}` — minimum-viable shape: the Title \
             directive plus the CurrencyTransfer lua/xml pair first, then the \
             TokenUI family lua/xml pair, then Localization. The unified PTR \
             TOC gates each family entry on its game type"
        );
    }

    assert!(!raw.contains("## DefaultState"));
    assert!(!raw.contains("## LoadOnDemand"));
    assert!(!raw.contains("## Dependencies"));
    assert!(!raw.contains("## RequiredDep"));
    assert!(!raw.contains("## OptionalDep"));
    assert!(!raw.contains("## SavedVariables"));
    assert!(!raw.contains("## UseSecureEnvironment"));
    assert!(!raw.contains("## LoadFirst"));
    if toc_layout::wrath() {
        assert!(raw.contains("## Interface: 30300"));
        assert!(raw.contains("## Secure: 1"));
        assert!(!raw.contains("## AllowLoad"));
    } else if toc_layout::classic_cache() {
        assert!(raw.contains("## Author: Blizzard Entertainment"));
        assert!(raw.contains("## Version: 1.0"));
    } else {
        assert!(!raw.contains("## Author"));
        assert!(!raw.contains("## AllowLoad:"));
        if !toc_layout::unified_toc_tree() || toc_layout::forever() {
            assert!(!raw.contains("## AllowLoadGameType"));
        }
    }
}

#[test]
fn body_resolves_to_five_entries_in_declared_order() {
    let toc = TocFile::from_file(&token_ui_toc()).expect("TOC parses");

    let body: Vec<String> = toc
        .files
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();

    let token_files = if cfg!(feature = "client-mists") {
        ["Cata/Blizzard_TokenUI.lua", "Cata/Blizzard_TokenUI.xml"]
    } else if toc_layout::forever() {
        // Forever's TOC excludes Mainline entries and selects Camelot files.
        [
            "Camelot/Blizzard_TokenUI.lua",
            "Camelot/Blizzard_TokenUI.xml",
        ]
    } else if toc_layout::ptr() {
        // PTR selects the Mainline TokenUI implementation.
        [
            "Mainline/Blizzard_TokenUI.lua",
            "Mainline/Blizzard_TokenUI.xml",
        ]
    } else {
        // Retail, Wrath, Era and Anniversary keep the TokenUI files at the addon root.
        ["Blizzard_TokenUI.lua", "Blizzard_TokenUI.xml"]
    };
    let expected: &[&str] = &[
        // The Classic clients and Wrath ship no currency transfer.
        #[cfg(not(any(classic_client_api, feature = "client-wrath")))]
        "Blizzard_CurrencyTransfer.lua",
        #[cfg(not(any(classic_client_api, feature = "client-wrath")))]
        "Blizzard_CurrencyTransfer.xml",
        token_files[0],
        token_files[1],
        "Localization.lua",
    ];

    assert_eq!(
        body, expected,
        "Body must have the entries of the active TOC in declared order. \
         CurrencyTransfer-lua-then-xml is loaded BEFORE TokenUI-lua-then-xml \
         because TokenUI.xml line 179 has `<Frame name=\"CurrencyTransferLog\" \
         inherits=\"CurrencyTransferLogTemplate\">` which requires \
         CurrencyTransfer.xml's virtual template to already be \
         registered. Got: {body:?}"
    );
}

#[test]
fn present_in_game_screen_eager_discovery_only() {
    let game = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Game);
    let in_game = game.iter().any(|(name, _)| name == "Blizzard_TokenUI");
    assert!(
        in_game,
        "Blizzard_TokenUI must appear in Game eager discovery — eager \
         (no LoadOnDemand) + AllowLoad-absent defaults to Game-only"
    );

    for screen in ALL_GLUE_SCREENS {
        let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), *screen);
        let found = addons.iter().any(|(name, _)| name == "Blizzard_TokenUI");
        assert!(
            !found,
            "Blizzard_TokenUI must NOT appear in {screen:?} eager \
             discovery — AllowLoad-absent excludes glue screens"
        );
    }
}

#[test]
fn token_frame_load_ui_is_absent_and_wow_token_ui_owns_secure_token_flow() {
    let env = fresh_game_env();
    if cfg!(feature = "client-wrath") {
        crate::common::load_profile_framexml(&env);
        env.exec(
            r#"
            assert(type(TokenFrame_LoadUI) == "function")
            TokenFrame_LoadUI()
            assert(C_AddOns.IsAddOnLoaded("Blizzard_TokenUI"))
            ToggleCharacter("TokenFrame")
            assert(TokenFrame:IsVisible())
            ToggleCharacter("TokenFrame")
            assert(not TokenFrame:IsVisible())
        "#,
        )
        .expect("12340 currency-token panel lifecycle");
        return;
    }
    let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Game);
    for (name, toc_path) in &addons {
        if name == "Blizzard_TokenUI" {
            continue;
        }
        load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }

    let classic_legacy_token = matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Mists
            | wow_ui_sim::client_profile::ClientProfile::Era
            | wow_ui_sim::client_profile::ClientProfile::Anniversary
    );
    let kind: String = env
        .eval("return type(TokenFrame_LoadUI)")
        .expect("TokenFrame_LoadUI probe");
    if classic_legacy_token {
        assert_eq!(
            kind, "function",
            "Classic UIParent pins the legacy token flow: `Blizzard_UIParent/Shared/UIParent.lua:304` \
             defines `TokenFrame_LoadUI` for Mists, Era and Anniversary"
        );
    } else {
        assert_eq!(
            kind, "nil",
            "Retail 12.1.0.69497 no longer publishes the legacy TokenFrame_LoadUI global"
        );
    }

    let secure_toc_path = blizzard_ui_dir().join("Blizzard_WowTokenUI/Blizzard_WowTokenUI.toc");
    let secure_toc =
        TocFile::from_file(&secure_toc_path).expect("Blizzard_WowTokenUI secure TOC should parse");
    assert!(
        secure_toc.is_secure_env(),
        "Retail token redemption flow belongs to Blizzard_WowTokenUI, which declares \
         UseSecureEnvironment: 1"
    );
    let expected_deps: Vec<String> = if classic_legacy_token {
        vec![
            "Blizzard_SharedXML".to_string(),
            "Blizzard_UIParent".to_string(),
        ]
    } else {
        vec!["Blizzard_SharedXML".to_string()]
    };
    assert_eq!(
        secure_toc.dependencies(),
        expected_deps,
        "Blizzard_WowTokenUI declares the profile's pinned `## RequiredDep` set; Mists, Era and \
         Anniversary add Blizzard_UIParent (`Blizzard_WowTokenUI/Blizzard_WowTokenUI.toc:2`)"
    );
    let secure_body: Vec<String> = secure_toc
        .files
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect();
    assert_eq!(
        secure_body,
        vec![
            "Blizzard_WowTokenUI.xml".to_string(),
            "Blizzard_WowTokenUIInsecure.xml".to_string(),
        ],
        "Current secure token addon owns the token flow through its secure and insecure XML entrypoints"
    );
}

prefork_full_ui_case! {
fn explicit_load_publishes_eleven_token_ui_mixins(env: &WowLuaEnv) {

    for mixin in TOKEN_UI_MIXINS {
        let kind: String = env
            .eval(&format!("return type({mixin})"))
            .unwrap_or_else(|err| panic!("{mixin} probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "{mixin} must be a table after eager Game-screen sweep \
             loads TokenUI — TokenHeaderMixin/EntryMixin/SubHeaderMixin \
             family powers the ScrollBoxList at TokenFrame; \
             FrameMixin/PopupMixin drive the main panel + filter popup; \
             InactiveCurrencyCheckboxMixin/BackpackCurrencyCheckboxMixin \
             drive the currency-show toggles"
        );
    }
}
}

prefork_full_ui_case! {
fn explicit_load_publishes_thirteen_currency_transfer_mixins(env: &WowLuaEnv) {

    for mixin in CURRENCY_TRANSFER_MIXINS {
        let kind: String = env
            .eval(&format!("return type({mixin})"))
            .unwrap_or_else(|err| panic!("{mixin} probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "{mixin} must be a table after TokenUI loads — \
             CurrencyTransferSystemMixin is the base, ToggleButton + \
             Menu + ConfirmButton + CancelButton + AmountSelector + \
             AmountInputBox + CostDisplay + SourceSelector + \
             BalancePreview compose the transfer dialog; Log + \
             LogEntry + LogToggleButton drive the history panel"
        );
    }
}
}

prefork_full_ui_case! {
fn explicit_load_creates_five_named_toplevel_frames(env: &WowLuaEnv) {

    for frame_name in NAMED_TOPLEVEL_FRAMES {
        let exists: bool = env
            .eval(&format!("return _G['{frame_name}'] ~= nil"))
            .unwrap_or_else(|err| panic!("{frame_name} probe failed: {err}"));
        assert!(
            exists,
            "{frame_name} must exist as a named global after Game-screen \
             load — TokenFrame (parent=CharacterFrame, the currency tab); \
             CurrencyTransferLog (parent=TokenFrame, transfer history); \
             TokenFramePopup (parent=TokenFrame, filter dropdown); \
             CurrencyTransferMenu (toplevel, parent=UIParent, the \
             transfer dialog); BackpackTokenFrame (created by \
             ContainerFrameSettingsManager.OnAddonLoaded ADDON_LOADED \
             callback at ContainerFrame.lua:2173-2178 when \
             addonName==\"Blizzard_TokenUI\")"
        );
    }
}
}

prefork_full_ui_case! {
fn explicit_load_emits_no_addon_specific_errors(env: &WowLuaEnv) {

    let errors: Vec<String> = env.state().borrow().lua_errors.clone();
    let addon_specific: Vec<&String> = errors
        .iter()
        .filter(|e| {
            e.contains("Blizzard_TokenUI")
                || e.contains("Blizzard_CurrencyTransfer")
                || e.contains("TokenFrame")
                || e.contains("CurrencyTransfer")
        })
        .collect();

    assert!(
        addon_specific.is_empty(),
        "Loading Blizzard_TokenUI as part of the eager Game sweep must \
         emit zero addon-specific errors. Found {}: {:#?}",
        addon_specific.len(),
        addon_specific
    );
}
}

prefork_full_ui_case! {
fn token_ui_is_addon_loaded_after_game_sweep(env: &WowLuaEnv) {

    let loaded: bool = env
        .eval("return C_AddOns.IsAddOnLoaded('Blizzard_TokenUI')")
        .expect("IsAddOnLoaded probe");
    assert!(
        loaded,
        "C_AddOns.IsAddOnLoaded must return true after the Game-screen \
         eager sweep — TokenUI has no LoadOnDemand and \
         AllowLoad-absent defaults to Game-only, so the eager \
         discovery loop loads it directly"
    );
}
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_currency_detail_displays_distinct_descriptions() {
    let env = load_forever_game_ui();
    for (id, description) in [
        (515, "First currency description"),
        (1792, "Second currency description"),
    ] {
        env.state()
            .borrow_mut()
            .currency_info
            .get_mut(&id)
            .unwrap()
            .description = description.into();
    }
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(FOREVER_CURRENCY_DESCRIPTIONS).unwrap();
    assert!(
        env.state().borrow().lua_errors.is_empty(),
        "{:?}",
        env.state().borrow().lua_errors
    );
}

#[cfg(feature = "client-wowforever")]
const FOREVER_CURRENCY_DESCRIPTIONS: &str = r#"
    ToggleCharacter('TokenFrame')
    assert(TokenFrame:IsVisible())
    local expected = {[515]='First currency description', [1792]='Second currency description'}
    for id, description in pairs(expected) do
        for index=1,C_CurrencyInfo.GetCurrencyListSize() do
            local row = C_CurrencyInfo.GetCurrencyListInfo(index)
            if row.currencyID == id then
                TokenFrame.selectedID = index
                TokenFrame.selectedToken = row.name
                break
            end
        end
        TokenFrame.DetailFrame:Refresh()
        assert(TokenFrame.DetailFrame.Description:IsShown())
        assert(TokenFrame.DetailFrame.Description:GetFontString():GetText() == description, "description differs for "..id)
    end
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_skills_panel_shows_profession_ranks_and_selection() {
    let env = load_forever_game_ui();
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(SKILLS_PANEL_SCENARIO).unwrap();
    assert!(
        env.state().borrow().lua_errors.is_empty(),
        "{:?}",
        env.state().borrow().lua_errors
    );
}

#[cfg(feature = "client-wowforever")]
const SKILLS_PANEL_SCENARIO: &str = r#"
    ToggleCharacter('SkillsFrame')
    assert(SkillsFrame:IsVisible())
    CharacterFrame:SetRightPaneCollapsed(false)
    local detail = SkillsFrame.SkillDetailFrame
    for id, expected in pairs({[164]={'Blacksmithing','80 / 100'}, [186]={'Mining','90 / 100'}}) do
        local button = SkillsFrame.ScrollBox:FindFrameByPredicate(function(_,data) return data.skillID == id end)
        assert(button, 'profession entry not visible')
        button:Click()
        assert(detail.Title:GetText() == expected[1])
        assert(detail.RankBar.Text:GetText() == expected[2])
    end
"#;

#[cfg(feature = "client-wowforever")]
fn pvp_rank_fixture(
    level: i32,
    earned: i32,
) -> wow_ui_sim::c_api::c_major_factions::MajorFactionData {
    use wow_ui_sim::c_api::c_major_factions::{MajorFactionData, ProgressionCaps};
    MajorFactionData {
        faction_id: 2800,
        renown_level: level,
        renown_reputation_earned: earned,
        renown_level_threshold: 1000,
        max_level: 5,
        progression: Some(ProgressionCaps {
            previous_week_max: 3,
            current_week_max: 4,
            week_number: 2,
            total_reputation_by_level: (0..=5).map(|n| (n, n * 1000)).collect(),
        }),
        ..Default::default()
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_pvp_rank_panel_displays_changed_progress() {
    let env = load_forever_game_ui();
    env.state()
        .borrow_mut()
        .major_factions
        .insert(2800, pvp_rank_fixture(1, 300));
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec("ToggleCharacter('PVPRankFrame'); assert(PVPRankFrame:IsVisible())")
        .unwrap();
    for (rank, points) in [(1, 300), (2, 700)] {
        env.state()
            .borrow_mut()
            .major_factions
            .insert(2800, pvp_rank_fixture(rank, points));
        env.exec("A_Admin.FireEvent('UPDATE_FACTION')").unwrap();
        let visible: (String, String) = env.eval("return PVPRankFrame.MainInfoFrame.RankProgressBarDisplay.NextRewardLevel.LevelLabel:GetText(), PVPRankFrame.MainInfoFrame.CurrentRankProgressField:GetText()").unwrap();
        assert_eq!(visible.0, rank.to_string());
        let expected: String = env
            .eval(&format!(
                "return string.format(PVP_RANK_CURRENT_PROGRESS, {points}, 1000)"
            ))
            .unwrap();
        assert_eq!(visible.1, expected);
    }
    assert!(
        env.state().borrow().lua_errors.is_empty(),
        "{:?}",
        env.state().borrow().lua_errors
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_settings_preset_header_updates_after_observation_change() {
    let env = load_forever_game_ui();
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(SETTINGS_PRESET_HEADER).unwrap();
    assert!(
        env.state().borrow().lua_errors.is_empty(),
        "{:?}",
        env.state().borrow().lua_errors
    );
}

#[cfg(feature = "client-wowforever")]
const SETTINGS_PRESET_HEADER: &str = r#"
    A_Admin.SetForeverExperiencePresetObservation(Enum.ForeverExperiencePreset.Classic)
    SettingsPanel:Open()
    local presetCategory
    for _, category in ipairs(SettingsPanel:GetAllCategories()) do
        if category:GetName() == PRESET_LABEL then presetCategory = category; break end
    end
    assert(presetCategory, "missing original Preset category")
    Settings.OpenToCategory(presetCategory:GetID())
    assert(SettingsPanel:IsVisible())
    local header = assert(SettingsPanel:GetSettingsList().ScrollBox:FindFrameByPredicate(function(frame)
        return frame.Title and frame.Title.GetText and frame.Title:GetText() == CURRENT_SETTING_TEXT_CLASSIC_LABEL
    end))
    assert(header:IsVisible())
    C_GameRules.SetForeverExperiencePresetPostLogin(Enum.ForeverExperiencePreset.Enhanced)
    assert(header.Title:GetText() == CURRENT_SETTING_TEXT_ENHANCED_LABEL)
    A_Admin.SetForeverExperiencePresetObservation(Enum.ForeverExperiencePreset.Classic)
    assert(header.Title:GetText() == CURRENT_SETTING_TEXT_CLASSIC_LABEL)
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_transmogrifier_custom_set_button_uses_actor_preview() {
    let env = load_forever_game_ui();
    env.exec("A_Admin.AddTransmogAppearance(99123, 1, 221125)")
        .unwrap();
    env.state()
        .borrow_mut()
        .transmog_collectable_sources
        .insert(99123, true);
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(TRANSMOG_PREVIEW_SCENARIO).unwrap();
    assert!(
        env.state().borrow().lua_errors.is_empty(),
        "{:?}",
        env.state().borrow().lua_errors
    );
}

#[cfg(feature = "client-wowforever")]
const TRANSMOG_PREVIEW_SCENARIO: &str = r#"
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Transmogrifier)
    assert(TransmogFrame:IsVisible())
    assert(TransmogFrame.CharacterPreview:IsEventRegistered('VIEWED_TRANSMOG_OUTFIT_SLOT_OPTION_CHANGED'))
    local actor = assert(TransmogFrame.CharacterPreview.ModelScene:GetPlayerActor())
    local wardrobe = TransmogFrame.WardrobeCollection
    wardrobe:SetTab(wardrobe.customSetsTabID)
    local pane = wardrobe.TabContent.CustomSetsFrame
    assert(pane:IsVisible())
    actor:UndressSlot(INVSLOT_HEAD)
    pane:RefreshNewCustomSetButton()
    assert(not pane.NewCustomSetButton:IsEnabled())
    actor:SetItemTransmogInfo(ItemUtil.CreateItemTransmogInfo(99123,0,0),INVSLOT_HEAD)
    pane:RefreshNewCustomSetButton()
    assert(pane.NewCustomSetButton:IsEnabled())
    actor:UndressSlot(INVSLOT_HEAD)
    pane:RefreshNewCustomSetButton()
    assert(not pane.NewCustomSetButton:IsEnabled())
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_pvp_rank_panel_displays_current_season() {
    let env = load_forever_game_ui();
    env.state()
        .borrow_mut()
        .major_factions
        .insert(2800, pvp_rank_fixture(1, 300));
    env.exec(
        r#"
        A_Admin.SetCurrentArenaSeason(38)
        ToggleCharacter('PVPRankFrame')
        local field = PVPRankFrame.MainInfoFrame.CurrentSeasonField
        assert(field:IsVisible() and field:GetText() == EXPANSION_SEASON_NAME:format('',38))
        A_Admin.SetCurrentArenaSeason(39)
        A_Admin.FireEvent('UPDATE_FACTION')
        assert(field:IsVisible() and field:GetText() == EXPANSION_SEASON_NAME:format('',39))
        A_Admin.SetCurrentArenaSeason(0)
        A_Admin.FireEvent('UPDATE_FACTION')
        assert(not field:IsShown())
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_pvp_rank_detail_uses_reputation_difference() {
    let env = load_forever_game_ui();
    env.exec("A_Admin.SetManualClock(1000)").unwrap();
    for (previous, current, week) in [(280, 730, 7), (280, 280, 107), (100, 900, 107)] {
        let mut row = pvp_rank_fixture(1, 33);
        row.renown_level_threshold = 44;
        let caps = row.progression.as_mut().unwrap();
        caps.week_number = week;
        caps.total_reputation_by_level.insert(3, previous);
        caps.total_reputation_by_level.insert(4, current);
        env.state().borrow_mut().major_factions.insert(2800, row);
        env.exec(&format!(
            "local increase, week = {}, {week}; {PVP_CAP_DETAILS}",
            current - previous
        ))
        .unwrap();
    }
    let mut row = pvp_rank_fixture(2, 12);
    row.renown_level_threshold = 120;
    env.state().borrow_mut().major_factions.insert(2800, row);
    env.exec(PVP_BAR_ONLY).unwrap();
}

#[cfg(feature = "client-wowforever")]
const PVP_CAP_DETAILS: &str = r#"
    PVPRankFrame:Update()
    local row = C_MajorFactions.GetMajorFactionProgressionInfo(2800)
    local count=0; for _ in pairs(row) do count=count+1 end
    assert(count==7 and row.weekNumber==week)
    assert(row.renownLevel==1 and row.previousWeekProgressiveMaxLevel==3 and row.currentWeekProgressiveMaxLevel==4 and row.maxLevel==5)
    assert(row.renownReputationEarned==33 and row.renownLevelThreshold==44)
    local found = false
    local expected = format(PVP_RANK_WEEKLY_CAP_INCREASE, increase)
    local pool = PVPRankFrame.DetailFrame.rowPools:GetPool('CharacterFrameSidePaneWrappedRowTemplate')
    for frame in pool:EnumerateActive() do
        if frame.Label:GetText() == expected then found=true end
    end
    assert(found == (increase>0), 'weekly reputation point increase')
    assert(PVPRankFrame.MainInfoFrame.CurrentRankProgressField:GetText()==format(PVP_RANK_CURRENT_PROGRESS,33,44))
"#;

#[cfg(feature = "client-wowforever")]
const PVP_BAR_ONLY: &str = r#"
    local bar = PVPRankFrame.MainInfoFrame.RankProgressBarDisplay
    bar:Update()
    assert(bar.NextRewardLevel.LevelLabel:GetText()=='2')
    local start, duration=bar:GetCooldownTimes()
    assert(math.abs(start-(GetTime()-10)*1000)<1 and duration==100000)
    assert(PVPRankFrame.MainInfoFrame.CurrentRankProgressField:GetText()==format(PVP_RANK_CURRENT_PROGRESS,33,44))
"#;
