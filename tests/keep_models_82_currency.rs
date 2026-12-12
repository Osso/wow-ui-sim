//! keep-models-82-currency: Forever account-wide currency flags seeded from the
//! pinned CurrencyTypes catalog. Native account query masks are VERIFIED
//! (R88h285): flag word 0 bit 24 OR flag word 1 bit 3. The CSV column
//! mapping (Flags_0/Flags_1 to words 0/1) is INFERRED. In the 70707 CSV
//! only 3485 sets an account bit (Flags_0 bit 24); 3402 sets bits 13+25
//! and Flags_1 bit 2, 1792 sets bit 21. All three account routes read the
//! seeded CurrencyInfo state: IsAccountWideCurrency, GetCurrencyInfo's
//! isAccountWide field, and the Camelot list projection. Explicit
//! A_Admin.SetCurrencyAccountWide overrides must win over the seed.

#[cfg(feature = "client-wowforever")]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-wowforever")]
fn forever_env() -> WowLuaEnv {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(
        "local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); \
         if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)",
    )
    .unwrap();
    env
}

#[cfg(feature = "client-wowforever")]
fn legacy_rank_entry() -> wow_ui_sim::lua_api::globals::currency_data::CurrencyEntry {
    use wow_ui_sim::lua_api::globals::currency_data::CurrencyEntry;
    CurrencyEntry {
        currency_id: 3485,
        name: "Renown - Legacy Rank",
        quantity: 0,
        max_quantity: 90,
        icon_file_id: 0,
        quality: 0,
        is_header: false,
        is_header_expanded: false,
        depth: 0,
        is_discovered: true,
        is_show_in_backpack: false,
    }
}

// Supply only the visible account row. The seeded currency_info record for
// 3485 stays untouched so the account queries read the catalog seed.
#[cfg(feature = "client-wowforever")]
fn supply_legacy_rank_entry(env: &WowLuaEnv) {
    env.state()
        .borrow_mut()
        .currency_list
        .complete_account_request(vec![legacy_rank_entry()]);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_currency_pickup_tracks_projected_account_rows() {
    let env = WowLuaEnv::new().unwrap();
    supply_legacy_rank_entry(&env);
    env.exec(
        r#"
        local pickup = C_CurrencyInfo.PickupCurrency
        pickup(515)
        pickup(3485)
        assert(select(2, GetCursorInfo()) == 515, 'catalog alone is insufficient')
        C_CurrencyInfo.SetCurrencyFilter(2)
        pickup(3485)
        assert(select(2, GetCursorInfo()) == 3485, 'projected account currency')
        C_CurrencyInfo.SetCurrencyFilter(1)
        pickup(515)
        pickup(3485)
        assert(select(2, GetCursorInfo()) == 515, 'account projection removed')
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
const SEEDED_QUERIES: &str = r#"
assert(C_CurrencyInfo.IsAccountWideCurrency(3485) == true,
    "seeded 3485 must be account-wide (Flags_0 bit 24)")
assert(C_CurrencyInfo.GetCurrencyInfo(3485).isAccountWide == true,
    "by-ID 3485 isAccountWide must follow the catalog bit")
assert(C_CurrencyInfo.GetCurrencyInfo(3485).discovered == false,
    "seeded 3485 must stay undiscovered outside the shipped list")
assert(C_CurrencyInfo.IsAccountWideCurrency(3402) == false,
    "3402 sets neither account bit and must stay non-account-wide")
assert(C_CurrencyInfo.GetCurrencyInfo(3402).isAccountWide == false,
    "by-ID 3402 isAccountWide must stay false")
assert(C_CurrencyInfo.IsAccountWideCurrency(1792) == false,
    "1792 sets only bit 21 and must stay non-account-wide")
assert(C_CurrencyInfo.GetCurrencyInfo(1792).isAccountWide == false,
    "by-ID 1792 isAccountWide must stay false")
assert(C_CurrencyInfo.GetCurrencyInfo(3485).transferPercentage == nil
    and C_CurrencyInfo.GetCurrencyInfo(3402).transferPercentage == nil,
    "account seeding must not invent transfer percentages")
C_CurrencyInfo.SetCurrencyFilter(2)
local found3485, found3402 = false, false
for i = 1, C_CurrencyInfo.GetCurrencyListSize() do
    local row = C_CurrencyInfo.GetCurrencyListInfo(i)
    if row and row.currencyTypesID == 3485 then
        found3485 = true
        assert(row.isAccountWide == true,
            "list projection for seeded 3485 must be account-wide")
    end
    if row and row.currencyTypesID == 3402 then
        found3402 = true
        assert(row.isAccountWide == false,
            "list projection for 3402 must stay non-account-wide")
    end
end
assert(found3485 and found3402, "both rows must project under filter 2")
C_CurrencyInfo.SetCurrencyFilter(1)
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_seeded_currency_account_flags_follow_catalog_bits() {
    let env = forever_env();
    supply_legacy_rank_entry(&env);
    env.exec(SEEDED_QUERIES).unwrap();
}

#[cfg(feature = "client-wowforever")]
const OVERRIDE_QUERIES: &str = r#"
assert(C_CurrencyInfo.IsAccountWideCurrency(3485) == true,
    "seeded 3485 starts account-wide before any override")
A_Admin.SetCurrencyAccountWide(3485, false)
assert(C_CurrencyInfo.IsAccountWideCurrency(3485) == false,
    "explicit false override must clear seeded 3485")
assert(C_CurrencyInfo.GetCurrencyInfo(3485).isAccountWide == false,
    "by-ID 3485 must follow the explicit false override")
A_Admin.SetCurrencyAccountWide(3485, true)
assert(C_CurrencyInfo.IsAccountWideCurrency(3485) == true
    and C_CurrencyInfo.GetCurrencyInfo(3485).isAccountWide == true,
    "explicit true override must restore seeded 3485")
assert(C_CurrencyInfo.IsAccountWideCurrency(3402) == false,
    "seeded 3402 starts non-account-wide before any override")
A_Admin.SetCurrencyAccountWide(3402, true)
assert(C_CurrencyInfo.GetCurrencyInfo(3402).isAccountWide == true,
    "explicit true override must set 3402")
A_Admin.SetCurrencyAccountWide(3402, false)
assert(C_CurrencyInfo.IsAccountWideCurrency(3402) == false
    and C_CurrencyInfo.GetCurrencyInfo(3402).isAccountWide == false,
    "explicit false override must clear 3402 again")
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_currency_account_override_wins_over_catalog_seed() {
    let env = forever_env();
    env.exec(OVERRIDE_QUERIES).unwrap();
}

// Original Camelot consumers (Blizzard_TokenUI.toc selects Camelot):
// TokenEntryMixin:RefreshAccountCurrencyIcon prefers isAccountWide
// (warbands-icon) over isAccountTransferable, but only when the row is
// selected or mouseover. TokenDetailFrameMixin:Refresh checks
// isAccountTransferable first, then isAccountWide (ACCOUNT_LEVEL_CURRENCY).
#[cfg(feature = "client-wowforever")]
const CAMELOT_HELPERS: &str = r#"
local function findRow(currency_id)
    ToggleCharacter('TokenFrame')
    A_Admin.AdvanceTime(.4)
    local row = TokenFrame.ScrollBox:FindFrameByPredicate(
        function(_, data) return data.currencyID == currency_id end)
    assert(row and row:IsVisible(), "currency row missing: " .. currency_id)
    return row
end
local function detailHas(currency_id)
    local pool = TokenFrame.DetailFrame.rowPools:GetPool(
        'CharacterFrameSidePaneWrappedRowTemplate')
    for wrapped in pool:EnumerateActive() do
        if wrapped.Label:GetText() == ACCOUNT_LEVEL_CURRENCY then
            return true
        end
    end
    return false
end
local function selectRow(row)
    A_Admin.SetMouseOverFrame(row)
    row:GetScript('OnEnter')(row)
    row:Click()
    A_Admin.AdvanceTime(.4)
end
"#;

#[cfg(feature = "client-wowforever")]
const CAMELOT_VIEWS: &str = r#"
C_CurrencyInfo.SetCurrencyFilter(2)
local row3485 = findRow(3485)
assert(row3485.elementData.isAccountWide == true,
    "Camelot list elementData for seeded 3485 must be account-wide")
assert(row3485.Content.AccountWideIcon:IsShown() == false,
    "account icon must stay hidden before selection or mouseover")
selectRow(row3485)
assert(row3485.Content.AccountWideIcon:IsShown(),
    "account icon must show once the seeded 3485 row is selected")
assert(row3485.Content.AccountWideIcon.Icon:GetAtlas() == "warbands-icon",
    "seeded 3485 must show the warbands icon, got: "
        .. tostring(row3485.Content.AccountWideIcon.Icon:GetAtlas()))
assert(detailHas(3485),
    "detail pane must publish the account-wide row for seeded 3485")
A_Admin.SetCurrencyAccountWide(3485, false)
ToggleCharacter('TokenFrame')
A_Admin.AdvanceTime(.4)
row3485 = findRow(3485)
assert(row3485.elementData.isAccountWide == false,
    "Camelot list must follow the explicit false override for 3485")
selectRow(row3485)
assert(row3485.Content.AccountWideIcon:IsShown() == false,
    "account icon must stay hidden after the false override")
assert(not detailHas(3485),
    "detail pane must drop the account row after the false override")
A_Admin.SetCurrencyAccountWide(3402, true)
ToggleCharacter('TokenFrame')
A_Admin.AdvanceTime(.4)
local row3402 = findRow(3402)
selectRow(row3402)
assert(row3402.Content.AccountWideIcon.Icon:GetAtlas() == "warbands-icon",
    "explicit true override must show the warbands icon for 3402")
assert(detailHas(3402),
    "detail pane must publish the account row after the true override")
HideUIPanel(CharacterFrame)
A_Admin.AdvanceTime(.4)
C_CurrencyInfo.SetCurrencyFilter(1)
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_camelot_token_views_follow_seeded_and_overridden_flags() {
    let env = forever_env();
    supply_legacy_rank_entry(&env);
    env.exec(&format!("{CAMELOT_HELPERS}{CAMELOT_VIEWS}"))
        .unwrap();
}
