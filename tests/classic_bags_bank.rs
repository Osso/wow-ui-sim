//! Bags, bank and keyring of the classic clients through the original vendor
//! frames. Item icons come from the item catalog, bank bag slot prices from
//! `BankBagSlotPrices`.
#![cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::common;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BagItem;
use wow_ui_sim::screen::ScreenKind;

/// Traveler's Backpack, a 16 slot bag with icon 133633.
const SPARE_BAG: u32 = 4500;
/// A key that Era, Anniversary and Wrath have.
#[cfg(not(feature = "client-mists"))]
const KEY: u32 = 2719;

/// Wrath `GetTexture` gives the path of a file.
const ICONS: &str = if cfg!(feature = "client-wrath") {
    r"
BAG_ICON = [[Interface\Icons\inv_misc_bag_08]]
HEARTHSTONE_ICON = [[Interface\Icons\INV_MISC_RUNE_01]]
WATER_ICON = [[Interface\Icons\INV_DRINK_07]]
KEY_ICON = [[Interface\Icons\INV_Relics_Warpring]]
BRASS_KEY_ICON = [[Interface\Icons\INV_Misc_Key_04]]
"
} else {
    "BAG_ICON, HEARTHSTONE_ICON, WATER_ICON, KEY_ICON, BRASS_KEY_ICON = 133633, 134414, 132794, 526765, 134238"
};

const HELPERS: &str = r#"
function shownBag(bag)
    for index = 1, NUM_CONTAINER_FRAMES do
        local frame = _G["ContainerFrame"..index]
        if frame:IsShown() and frame:GetID() == bag then return frame end
    end
end
-- BankFrame_OnShow opens every bag (TBC and Vanilla BankFrame.lua:304), the Wrath one does not.
function showBackpack()
    if not shownBag(0) then ToggleBackpack() end
end
function slotButton(bag, slot)
    local frame = assert(shownBag(bag), "bag "..bag.." is not shown")
    for index = 1, frame.size do
        local button = _G[frame:GetName().."Item"..index]
        if button:GetID() == slot then return button end
    end
    error("no button for bag "..bag.." slot "..slot)
end
function bankBagButton(index)
    return _G["BankFrameBag"..index] or BankSlotsFrame["Bag"..index]
end
function icon(button)
    local texture = button.icon or _G[button:GetName().."IconTexture"]
    return texture:IsShown() and texture:GetTexture() or nil
end
function countText(button)
    local count = button.Count or _G[button:GetName().."Count"]
    return count:IsShown() and count:GetText() or ""
end
function hoverName(button)
    button:GetScript("OnEnter")(button)
    local name = GameTooltipTextLeft1:GetText()
    GameTooltip:Hide()
    return name
end
function click(button, mouse) button:Click(mouse or "LeftButton") end
function drag(from, to)
    from:GetScript("OnDragStart")(from, "LeftButton")
    to:GetScript("OnReceiveDrag")(to)
end
"#;

/// The classic game screen as production starts it, with a spare bag in the
/// backpack's fifth slot.
pub(crate) fn classic_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create classic Lua environment");
    env.set_screen_size(1024.0, 768.0);
    add_bag_item(&env, 5, SPARE_BAG);
    common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.exec(ICONS).expect("icons");
    env.exec(HELPERS).expect("helpers");
    clear_recorded_lua_errors(&env);
    env
}

fn add_bag_item(env: &WowLuaEnv, slot: i32, item_id: u32) {
    let item = BagItem {
        owned_identity: None,
        item_id,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    };
    env.state().borrow_mut().bag_items.insert((0, slot), item);
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn every_carried_bag_opens_with_its_items_counts_and_tooltips() {
    let env = classic_env();
    run(
        &env,
        r#"
        ToggleBackpack()
        for bag = 1, 4 do ToggleBag(bag) end
        for bag = 0, 4 do
            local frame = assert(shownBag(bag), "bag "..bag)
            local title = bag == 0 and BACKPACK_TOOLTIP or "Traveler's Backpack"
            assert(_G[frame:GetName().."Name"]:GetText() == title, "title "..bag)
            assert(frame.size == 16, "size "..bag)
        end
        local portrait = _G[shownBag(1):GetName().."Portrait"]
        assert(portrait:GetTexture() == BAG_ICON, tostring(portrait:GetTexture()))
        assert(icon(slotButton(0, 1)) == HEARTHSTONE_ICON, "hearthstone icon")
        assert(icon(slotButton(0, 2)) == WATER_ICON, "water icon")
        assert(countText(slotButton(0, 2)) == "5", "water count")
        assert(hoverName(slotButton(0, 1)) == "Hearthstone")
        assert(icon(slotButton(1, 1)) == nil, "empty slot")
        drag(slotButton(0, 1), slotButton(1, 3))
        assert(GetContainerItemID(1, 3) == 6948 and not GetContainerItemID(0, 1))
        assert(icon(slotButton(1, 3)) == HEARTHSTONE_ICON and icon(slotButton(0, 1)) == nil)
    "#,
    );
}

#[test]
fn bank_items_move_between_bags_and_bank_by_click_and_drag() {
    let env = classic_env();
    run(
        &env,
        r#"
        A_Admin.OpenBank()
        assert(BankFrame:IsShown(), "bank frame")
        showBackpack()
        click(slotButton(0, 1))
        assert(CursorHasItem())
        click(BankFrameItem1)
        assert(GetContainerItemID(-1, 1) == 6948 and not GetContainerItemID(0, 1))
        assert(icon(BankFrameItem1) == HEARTHSTONE_ICON, "bank icon")
        assert(hoverName(BankFrameItem1) == "Hearthstone", "bank tooltip")
        drag(slotButton(0, 2), BankFrameItem2)
        assert(countText(BankFrameItem2) == "5", "bank count")
        drag(BankFrameItem2, slotButton(0, 1))
        assert(GetContainerItemID(0, 1) == 159 and not GetContainerItemID(-1, 2))
        click(slotButton(0, 1), "RightButton")
        assert(GetContainerItemID(-1, 2) == 159, "right click deposits")
        click(BankFrameItem2, "RightButton")
        assert(GetContainerItemID(0, 1) == 159, "right click withdraws")
        CloseBankFrame()
        assert(not BankFrame:IsShown(), "bank closed")
    "#,
    );
}

#[test]
fn buying_a_bank_slot_charges_money_and_takes_a_bag() {
    let env = classic_env();
    env.state().borrow_mut().player.money = 1_000_000;
    run(
        &env,
        r#"
        A_Admin.OpenBank()
        assert(GetNumBankSlots() == 0)
        assert(BankFrameDetailMoneyFrameSilverButton:GetText() == "10", "price")
        click(BankFramePurchaseButton)
        local popup = assert(StaticPopup_FindVisible("CONFIRM_BUY_BANK_SLOT"))
        click(_G[popup:GetName().."Button1"])
        assert(GetNumBankSlots() == 0 and GetMoney() == 1000000, "no reply yet")
    "#,
    );
    env.process_timers().expect("purchase reply");
    run(
        &env,
        r#"
        assert(GetNumBankSlots() == 1 and GetMoney() == 999000)
        showBackpack()
        click(slotButton(0, 5))
        click(bankBagButton(1))
        local slot = bankBagButton(1):GetInventorySlot()
        assert(not CursorHasItem() and not GetContainerItemID(0, 5), "bag left backpack")
        assert(GetInventoryItemID("player", slot) == 4500, "bag slot item")
        assert(icon(bankBagButton(1)) == BAG_ICON, "bag slot icon")
        assert(hoverName(bankBagButton(1)) == "Traveler's Backpack", "bag tooltip")
        click(bankBagButton(1))
        local frame = assert(shownBag(5), "bank bag opens")
        assert(frame.size == 16)
        click(slotButton(0, 2))
        click(slotButton(5, 1))
        assert(GetContainerItemID(5, 1) == 159 and not GetContainerItemID(0, 2))
        assert(countText(slotButton(5, 1)) == "5")
        drag(slotButton(5, 1), BankFrameItem1)
        assert(GetContainerItemID(-1, 1) == 159 and not GetContainerItemID(5, 1))
    "#,
    );
}

/// Clean-room VERIFIED for Mists (request 109, Lua error 306), INFERRED for the others.
#[test]
fn a_bank_slot_that_costs_too_much_gives_the_bank_error() {
    let env = classic_env();
    env.state().borrow_mut().player.money = 999;
    let number = if cfg!(feature = "client-mists") {
        "306"
    } else {
        "LE_GAME_ERR_BANKSLOT_INSUFFICIENT_FUNDS"
    };
    let expected = if cfg!(feature = "client-wrath") {
        "#errors[1] == 1 and errors[1][1] == text".to_owned()
    } else {
        format!("#errors[1] == 2 and errors[1][1] == {number} and errors[1][2] == text")
    };
    run(
        &env,
        &format!(
            r#"
        local errors, text = {{}}, ERR_BANKSLOT_INSUFFICIENT_FUNDS
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UI_ERROR_MESSAGE")
        frame:SetScript("OnEvent", function(_, _, ...) errors[#errors + 1] = {{ ... }} end)
        A_Admin.OpenBank()
        PurchaseSlot()
        assert(#errors == 1 and text and {expected}, "bank error")
        assert(GetMoney() == 999 and GetNumBankSlots() == 0)
    "#
        ),
    );
}

#[cfg(not(feature = "client-mists"))]
#[test]
fn a_key_goes_into_the_keyring_and_shows_there() {
    let env = classic_env();
    add_bag_item(&env, 6, KEY);
    env.exec("ToggleBackpack()").unwrap();
    clear_recorded_lua_errors(&env);
    run(
        &env,
        r#"
        click(slotButton(0, 1))
        click(KeyRingButton)
        assert(CursorHasItem() and not GetContainerItemID(-2, 1), "keys only")
        ClearCursor()
        assert(GetContainerItemID(0, 1) == 6948)
        click(slotButton(0, 6))
        click(KeyRingButton)
        assert(GetContainerItemID(-2, 1) == 2719 and not CursorHasItem())
        assert(HasKey())
        click(KeyRingButton)
        assert(icon(slotButton(-2, 1)) == BRASS_KEY_ICON, "key icon")
        assert(hoverName(slotButton(-2, 1)) == "Small Brass Key")
    "#,
    );
}

/// The tooltip of a bag button names the item type of the bag, but not for a profession bag.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_bag_button_names_the_item_type_of_an_ordinary_bag() {
    let env = classic_env();
    run(
        &env,
        r#"
        C_Container.SetBagSlotFlag(1, LE_BAG_FILTER_FLAG_EQUIPMENT, true)
        local expected = BAG_FILTER_ASSIGNED_TO:format(BAG_FILTER_LABELS[LE_BAG_FILTER_FLAG_EQUIPMENT])
        local function namesType()
            local found = false
            CharacterBag0Slot:GetScript("OnEnter")(CharacterBag0Slot)
            for line = 1, GameTooltip:NumLines() do
                found = found or _G["GameTooltipTextLeft"..line]:GetText() == expected
            end
            GameTooltip:Hide()
            return found
        end
        assert(namesType())
        A_Admin.SetGlobalObservations('{"professionBagItemIds":[4500]}')
        assert(IsInventoryItemProfessionBag("player", C_Container.ContainerIDToInventoryID(1)))
        assert(not namesType())
    "#,
    );
}

/// Mists has no keyring button to open its keyring with.
#[cfg(feature = "client-mists")]
#[test]
fn mists_shows_no_keyring_button() {
    let env = classic_env();
    run(
        &env,
        "assert(not IsKeyRingEnabled() and not KeyRingButton:IsShown())
         assert(C_Container.GetContainerNumSlots(-2) == 32)
         assert(KeyRingButtonIDToInvSlotID(1) == 107)",
    );
}
