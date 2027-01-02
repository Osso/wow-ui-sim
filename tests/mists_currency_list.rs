#![cfg(feature = "client-mists")]

#[path = "common/blizzard_addon_closure.rs"]
mod blizzard_addon_closure;

use wow_ui_sim::loader::BlizzardAddonOverride;
use wow_ui_sim::lua_api::WowLuaEnv;

fn log_error_boundary(case: &str, error: &str) {
    // Inspect only a bounded first line; never emit error text or source excerpts.
    let first_line: String = error
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(512)
        .collect();
    let nil_access = first_line.contains("nil value");
    let class = if nil_access {
        "nil-access"
    } else if first_line.contains("convert") || first_line.contains("conversion") {
        "conversion"
    } else {
        "other"
    };
    eprintln!("[currency-diagnostic] case={case} error_class={class}");
}

fn load_mists_token_ui_env() -> WowLuaEnv {
    // TokenUI's bare TOC omits its implicit Game startup dependencies, including
    // the chat and item-button addons that receive its currency links.
    let (env, _) = blizzard_addon_closure::build_blizzard_addon_closure_env(
        &blizzard_addon_closure::blizzard_ui_dir(),
        &["Blizzard_TokenUI"],
        &[
            BlizzardAddonOverride {
                addon: "Blizzard_TokenUI",
                extra_roots: &[
                    "Blizzard_UIPanels_Game",
                    "Blizzard_MoneyFrame",
                    "Blizzard_ChatFrame",
                    "Blizzard_ItemButton",
                ],
            },
            // CharacterFrame.lua registers into UIPanelWindows on load.
            BlizzardAddonOverride {
                addon: "Blizzard_CharacterFrame",
                extra_roots: &["Blizzard_UIParentPanelManager"],
            },
        ],
    );
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded("Blizzard_TokenUI"))
        assert(TokenFrame:GetObjectType() == "Frame")
        assert(TokenFrameContainer:GetObjectType() == "ScrollFrame")
        assert(type(HybridScrollFrame_GetOffset) == "function")
        assert(type(HybridScrollFrame_Update) == "function")
        -- Mists loads Cata/Blizzard_TokenUI.lua, whose TokenFrame_OnShow creates the
        -- rows (lines 41-57); TokenFrame starts hidden, so none exist after load.
        assert(TokenFrameContainer.buttons == nil)
        ToggleCharacter("TokenFrame")
        assert(TokenFrame:IsVisible())
        assert(#TokenFrameContainer.buttons > 0)
        "#,
    )
    .expect("profile addon closure should create TokenUI and HybridScroll widgets");
    env
}

#[test]
fn token_frame_update_reproduces_missing_currency_list_size() {
    let env = load_mists_token_ui_env();

    // Exclude bootstrap/addon-load observations from the fault-injection interval.
    let previous_accesses = std::mem::take(&mut env.state().borrow_mut().nil_symbol_accesses);
    let result = env.eval::<(bool, String)>(
        r#"
        local handler = TokenFrame_Update
        local previousSize = rawget(_G, "GetCurrencyListSize")
        local previousDedupe = debug.getregistry().__wow_logged_nil_symbols
        rawset(_G, "GetCurrencyListSize", nil)
        debug.getregistry().__wow_logged_nil_symbols = {}
        local ok, err = pcall(handler)
        rawset(_G, "GetCurrencyListSize", previousSize)
        debug.getregistry().__wow_logged_nil_symbols = previousDedupe
        return ok, tostring(err)
        "#,
    );
    let accesses = std::mem::replace(
        &mut env.state().borrow_mut().nil_symbol_accesses,
        previous_accesses,
    );
    let (ok, err) = result
        .inspect_err(|err| log_error_boundary("missing-size-eval", &err.to_string()))
        .expect("TokenFrame_Update pcall should return a status");

    eprintln!("[currency-diagnostic] case=missing-size pcall_ok={ok}");
    if !ok {
        log_error_boundary("missing-size-pcall", &err);
    }
    assert!(!ok, "TokenFrame_Update should reproduce the nil global");
    assert!(
        err.contains("attempt to call global 'GetCurrencyListSize' (a nil value)"),
        "expected a nil-call failure"
    );
    assert_eq!(
        accesses.len(),
        1,
        "expected only the injected global lookup"
    );
    assert_eq!(accesses[0].container, "_G");
    assert_eq!(accesses[0].key, "GetCurrencyListSize");
}

#[test]
fn legacy_currency_list_size_returns_one_numeric_backing_count() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");

    let (size_type, arity, legacy_size, namespaced_size): (String, i32, i32, i32) = env
        .eval(
            r#"
            return type(GetCurrencyListSize()),
                select('#', GetCurrencyListSize()),
                GetCurrencyListSize(), C_CurrencyInfo.GetCurrencyListSize()
            "#,
        )
        .expect("legacy currency size should return the backing count");

    assert_eq!(size_type, "number");
    assert_eq!(
        arity, 1,
        "legacy currency size must return exactly one value"
    );
    assert_eq!(legacy_size, namespaced_size);
    assert_eq!(
        legacy_size,
        wow_ui_sim::lua_api::globals::currency_data::currency_list_size(),
        "legacy currency size must match the existing currency backing"
    );
}

#[test]
fn legacy_list_info_publishes_the_watched_flag_and_the_maximum() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r#"
        local watched = {GetCurrencyListInfo(2)}
        assert(watched[1] == "Lesser Charm of Good Fortune" and watched[5] == true)
        local other = {GetCurrencyListInfo(3)}
        assert(other[1] == "Elder Charm of Good Fortune" and other[5] == false)
        assert(other[8] == 3, "maximum")
        "#,
    )
    .unwrap();
}

/// The builder keeps the last link: a header row has no currency and repeats it.
#[test]
fn list_links_follow_the_rows_and_a_header_repeats_the_last_link() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r#"
        local link = C_CurrencyInfo.GetCurrencyListLink
        assert(link(1) == "", "the buffer starts empty")
        local charm = "|cnIQ1:|Hcurrency:738:0|h[Lesser Charm of Good Fortune]|h|r"
        assert(link(2) == charm, link(2))
        assert(link(1) == charm, link(1))
        local past = GetCurrencyListSize() + 1
        assert(select('#', link(past)) == 1 and link(past) == nil)
        "#,
    )
    .unwrap();
}

#[test]
fn a_currency_without_data_leaves_the_list_and_the_backpack_row_empty() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.state().borrow_mut().currency_info.remove(&738).unwrap();
    env.exec(
        r#"
        assert(GetCurrencyListSize() == 16)
        assert(select('#', GetCurrencyListInfo(2)) == 0)
        assert(select('#', GetBackpackCurrencyInfo(1)) == 4)
        assert(GetBackpackCurrencyInfo(1) == nil)
        assert(select(4, GetBackpackCurrencyInfo(2)) == 776)
        assert(select('#', C_CurrencyInfo.GetCurrencyInfo(738)) == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn legacy_currency_display_updates_preserve_static_rows_and_backpack_membership() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r#"
        currencyPreservationBaseline = {
            size = GetCurrencyListSize(),
            header = { GetCurrencyListInfo(1) },
            unwatched = { GetCurrencyListInfo(3) },
            neighbor = { GetBackpackCurrencyInfo(2) },
        }
        assert(currencyPreservationBaseline.neighbor[4] == 776)
        "#,
    )
    .expect("static currency rows should be available without loading addons");

    for (name, quantity, max_quantity, icon_file_id) in [
        ("Updated Lesser Charm", 123, 456, 134400),
        ("Zero Lesser Charm", 0, 0, 134401),
    ] {
        {
            let state = env.state();
            let mut state = state.borrow_mut();
            let info = state
                .currency_info
                .get_mut(&738)
                .expect("The Lesser Charm should already exist in the currency map");
            info.name = name.to_string();
            info.quantity = quantity;
            info.max_quantity = max_quantity;
            info.icon_file_id = icon_file_id;
            info.is_show_in_backpack = false;
        }

        env.exec(&format!(
            r#"
            local legacy = {{ GetCurrencyListInfo(2) }}
            assert(select('#', GetCurrencyListInfo(2)) == 12)
            assert(legacy[1] == "{name}")
            assert(legacy[5] == true)
            assert(legacy[6] == {quantity})
            assert(legacy[7] == {icon_file_id})
            assert(legacy[8] == {max_quantity})
            assert(legacy[12] == 738)
            assert(legacy[2] == false)
            assert(legacy[3] == false)
            assert(legacy[4] == false and legacy[11] == false)

            local legacyBackpack = {{ GetBackpackCurrencyInfo(1) }}
            assert(select('#', GetBackpackCurrencyInfo(1)) == 4)
            assert(legacyBackpack[1] == "{name}")
            assert(legacyBackpack[2] == {quantity})
            assert(legacyBackpack[3] == {icon_file_id})
            assert(legacyBackpack[4] == 738)

            local baseline = currencyPreservationBaseline
            assert(GetCurrencyListSize() == baseline.size)
            for _, row in ipairs({{ {{1, baseline.header, 5}}, {{3, baseline.unwatched, 12}} }}) do
                local unchanged = {{ GetCurrencyListInfo(row[1]) }}
                assert(select('#', GetCurrencyListInfo(row[1])) == row[3])
                for slot = 1, 12 do
                    assert(unchanged[slot] == row[2][slot])
                end
            end
            local neighbor = {{ GetBackpackCurrencyInfo(2) }}
            assert(select('#', GetBackpackCurrencyInfo(2)) == 4)
            for slot = 1, 4 do
                assert(neighbor[slot] == baseline.neighbor[slot])
            end
            "#,
        ))
        .expect("legacy display tuples should update without changing static currency rows");
    }
}

#[test]
fn legacy_currency_list_size_wraps_c_currency_info() {
    let env = load_mists_token_ui_env();

    let (legacy_size, namespaced_size, update_ok, err): (i32, i32, bool, String) = env
        .eval(
            r#"
            local legacySize = GetCurrencyListSize()
            local namespacedSize = C_CurrencyInfo.GetCurrencyListSize()
            local ok, err = pcall(TokenFrame_Update)
            if ok then
                local populatedRows = 0
                for _, button in ipairs(TokenFrameContainer.buttons) do
                    local name = button.name:GetText()
                    if button:IsShown() and name and name ~= "" then
                        populatedRows = populatedRows + 1
                    end
                end
                assert(populatedRows > 0, "TokenFrame should populate currency rows")
                assert(TokenFrameContainer.totalHeight > 0)
            end
            return legacySize, namespacedSize, ok, tostring(err)
            "#,
        )
        .inspect_err(|err| log_error_boundary("wrapper-eval", &err.to_string()))
        .expect("legacy currency wrapper should support TokenFrame_Update");

    eprintln!("[currency-diagnostic] case=wrapper pcall_ok={update_ok}");
    if !update_ok {
        log_error_boundary("wrapper-pcall", &err);
    }
    assert_eq!(
        legacy_size, namespaced_size,
        "legacy GetCurrencyListSize should delegate to C_CurrencyInfo.GetCurrencyListSize"
    );
    assert!(
        update_ok,
        "TokenFrame_Update should complete with the legacy compatibility wrapper"
    );
}

#[test]
fn token_row_chat_link_click_inserts_supplied_currency_link_into_chat() {
    let env = load_mists_token_ui_env();
    {
        let state = env.state();
        let mut state = state.borrow_mut();
        state
            .currency_info
            .get_mut(&738)
            .expect("The Lesser Charm should already exist in the currency map")
            .name = "Seeded Lesser Charm".to_string();
        state.modifier_keys.shift = true;
    }

    // Consumers: TokenButton_OnClick (Cata/Blizzard_TokenUI.lua:242) and the row's
    // LinkButton OnClick (Cata/Blizzard_TokenUI.xml:109) pass
    // C_CurrencyInfo.GetCurrencyListLink(index) to HandleModifiedItemClick, which
    // inserts it into the active chat edit box.
    let (row_text, link_button_text, other_text, other_id): (String, String, String, i32) = env
        .eval(
            r#"
            TokenFrame_Update()
            ChatFrameUtil.OpenChat("")
            local editBox = ChatFrameUtil.GetActiveWindow()
            assert(editBox, "chat edit box should be active")
            assert(IsModifiedClick("CHATLINK"))
            local rows = TokenFrameContainer.buttons
            assert(rows[2].name:GetText() == "Seeded Lesser Charm")
            rows[2]:Click("LeftButton")
            local rowText = editBox:GetText()
            editBox:SetText("")
            rows[2].LinkButton:Click("LeftButton")
            local linkButtonText = editBox:GetText()
            editBox:SetText("")
            rows[3]:Click("LeftButton")
            return rowText, linkButtonText, editBox:GetText(),
                (select(12, GetCurrencyListInfo(3)))
            "#,
        )
        .inspect_err(|err| log_error_boundary("chat-link-eval", &err.to_string()))
        .expect("modified TokenUI row clicks should reach the chat edit box");

    assert!(
        row_text.contains("|Hcurrency:738:0|h[Seeded Lesser Charm]|h"),
        "row click should insert the seeded Lesser Charm link: {row_text:?}"
    );
    assert_eq!(
        link_button_text, row_text,
        "LinkButton click should insert the same row link"
    );
    assert_ne!(other_id, 738);
    assert!(
        other_text.contains(&format!(
            "|Hcurrency:{other_id}:0|h[Elder Charm of Good Fortune]|h"
        )),
        "third row click should insert its own currency link: {other_text:?}"
    );
}

#[test]
fn a_header_closes_and_an_unused_currency_moves_to_its_own_header() {
    let env = load_mists_token_ui_env();
    env.exec(
        r#"
        local size = GetCurrencyListSize()
        local function row(index) return TokenFrameContainer.buttons[index] end
        local header = row(1).name:GetText()
        row(1):Click()
        assert(GetCurrencyListSize() < size and row(1).isHeader and not row(1).isExpanded)
        assert(row(2).isHeader, 'the next row is the next header')
        row(1):Click()
        assert(GetCurrencyListSize() == size and row(1).isExpanded)

        local name = row(2).name:GetText()
        row(2):Click()
        assert(TokenFramePopup:IsShown())
        TokenFramePopupInactiveCheckbox:Click()
        assert(GetCurrencyListSize() == size + 1)
        assert(GetCurrencyListInfo(size) == UNUSED and GetCurrencyListInfo(size + 1) == name)
        assert(select(4, GetCurrencyListInfo(size + 1)) == true)
        assert(TokenFrame.selectedToken == name and row(1).name:GetText() == header)
        SetCurrencyUnused(size + 1, 0)
        assert(GetCurrencyListSize() == size and GetCurrencyListInfo(2) == name)
        assert(GetCurrencyLink(738) == C_CurrencyInfo.GetCurrencyListLink(2))
        "#,
    )
    .unwrap();
}
