//! A right click on a weapon in the vendor bag window wears it, and the vendor
//! character window shows it. A typed `/use` of its name wears it too. Each client
//! runs its own frames.

use crate::common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::lua_api::WowLuaEnv;

/// Gives `openBackpack`, `bagButton` and `drawBags` over the Mainline container frames.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn vendor_env() -> WowLuaEnv {
    // The backpack token frame is made on the ADDON_LOADED of Blizzard_TokenUI.
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        function openBackpack()
            OpenBackpack()
            A_Admin.AdvanceTime(.6)
        end
        -- The Mainline bag window draws a changed bag on its next OnUpdate.
        function drawBags() A_Admin.AdvanceTime(.1) end
        function bagButton(bag, slot)
            local frame = assert(ContainerFrameUtil_GetShownFrameForID(bag), "bag is not shown")
            for _, button in frame:EnumerateValidItems() do
                if button:GetBagID() == bag and button:GetID() == slot then return button end
            end
            error("no button for bag "..bag.." slot "..slot)
        end
        "#,
    )
    .expect("bag helpers");
    env
}

/// Gives `openBackpack`, `bagButton` and `drawBags` over the classic container frames.
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
fn vendor_env() -> WowLuaEnv {
    let env = crate::classic_bags_bank::classic_env();
    env.exec("openBackpack, bagButton, drawBags = showBackpack, slotButton, function() end")
        .expect("bag helpers");
    env
}

/// Compact Hammer (1009) replaces the Worn Shortsword (25). The shield keeps the
/// off hand, so a character that can dual wield also gets the main hand.
const RIGHT_CLICK_WEAPON: &str = r#"
    local function icon(button)
        return (button.icon or _G[button:GetName().."IconTexture"]):GetTexture()
    end
    A_Admin.ClearBags()
    A_Admin.EquipItem(16, 25)
    A_Admin.EquipItem(17, 876)
    A_Admin.AddBagItem(0, 1, 1009)
    openBackpack()
    ToggleCharacter("PaperDollFrame")
    local carried, hand = bagButton(0, 1), CharacterMainHandSlot
    assert(carried:IsVisible() and hand:IsVisible(), "both windows are open")
    local newIcon, oldIcon = icon(carried), icon(hand)
    assert(newIcon ~= oldIcon, "the two weapons have their own icons")

    carried:Click("RightButton")
    drawBags()

    assert(GetInventoryItemID("player", 16) == 1009, "main hand")
    assert(GetInventoryItemID("player", 17) == 876, "off hand")
    assert(C_Container.GetContainerItemID(0, 1) == 25, "the old weapon takes the bag slot")
    assert(icon(hand) == newIcon, "character window")
    assert(icon(bagButton(0, 1)) == oldIcon, "bag window")
"#;

#[test]
fn right_click_on_a_bag_weapon_shows_it_in_the_character_window() {
    let env = vendor_env();
    clear_recorded_lua_errors(&env);
    env.exec(RIGHT_CLICK_WEAPON)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// The Mainline bag window sends the type of its bank panel with each right click.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const RIGHT_CLICK_AROUND_A_BANK_VISIT: &str = r#"
    local function weaponInBag()
        A_Admin.ClearBags()
        A_Admin.EquipItem(16, 25)
        A_Admin.EquipItem(17, 876)
        A_Admin.AddBagItem(0, 1, 1009)
        openBackpack()
        return bagButton(0, 1)
    end
    local bank, tab = Enum.BankType.Character, Enum.BagIndex.CharacterBankTab_1
    A_Admin.SetBankViewableTypes({bank})
    A_Admin.SetPurchasedBankTabData(bank, {{ID=tab, name='Materials', icon=134400, depositFlags=0,
        tabCleanupConfirmation='Clean', tabNameEditBoxHeader='Rename'}})
    A_Admin.SetBankAccess(bank, '{}')
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Banker)
    assert(BankFrame:IsVisible() and BankFrame:GetActiveBankType() == bank, "the bank is open")
    local carried = weaponInBag()
    assert(C_Container.GetContainerItemID(tab, 1) == nil, "the bank tab is empty")
    carried:Click("RightButton")
    assert(C_Container.GetContainerItemID(tab, 1) == 1009, "an open bank takes the item")
    assert(GetInventoryItemID("player", 16) == 25, "an open bank does not equip")

    HideUIPanel(BankFrame)
    assert(not BankFrame:IsShown() and not C_Bank.CanViewBank(bank), "the bank is closed")
    weaponInBag():Click("RightButton")
    assert(GetInventoryItemID("player", 16) == 1009, "a closed bank does not take the click")
    assert(C_Container.GetContainerItemID(tab, 2) == nil, "a closed bank takes no item")
"#;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn right_click_deposits_at_an_open_bank_and_equips_after_it_closes() {
    let env = vendor_env();
    clear_recorded_lua_errors(&env);
    // PTR takes the size of a bank tab from its bag record.
    #[cfg(feature = "client-ptr")]
    env.state().borrow_mut().bag_info.insert(
        6, // Enum.BagIndex.CharacterBankTab_1
        wow_ui_sim::c_api::bag_info::BagInfo {
            num_slots: 98,
            family: 0,
            name: None,
            inventory_slot: None,
            item_id: None,
            hyperlink: None,
            owned_identity: None,
        },
    );
    env.exec(RIGHT_CLICK_AROUND_A_BANK_VISIT)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// Hearthstone (6948) has no equipment slot.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn right_click_on_a_bag_hearthstone_requests_its_use() {
    let env = vendor_env();
    env.state()
        .borrow_mut()
        .container_actions
        .usable_items
        .insert(6948);
    env.exec(
        "A_Admin.ClearBags() A_Admin.AddBagItem(0, 1, 6948) openBackpack() \
         bagButton(0, 1):Click('RightButton')",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let requests: Vec<_> = env
        .state()
        .borrow()
        .container_actions
        .use_requests
        .iter()
        .map(|request| (request.bag, request.slot, request.item_id))
        .collect();
    assert_eq!(requests, [(0, 1, 6948)]);
}

/// The chat edit box of the client. Wrath sends it through `ChatEdit_SendText`.
const TYPE_LINE: &str = if cfg!(feature = "client-wrath") {
    "function typeLine(text) ChatFrame1EditBox:SetText(text) ChatEdit_SendText(ChatFrame1EditBox) end"
} else {
    "function typeLine(text) DEFAULT_CHAT_FRAME.editBox:SetText(text) DEFAULT_CHAT_FRAME.editBox:SendText() end"
};

/// The shield keeps the off hand, as in `RIGHT_CLICK_WEAPON`.
fn assert_use_line_wears(name: &str, item_id: u32) {
    let env = vendor_env();
    env.exec(TYPE_LINE).expect("chat helper");
    env.exec(&format!(
        "A_Admin.ClearBags() A_Admin.EquipItem(16, 25) A_Admin.EquipItem(17, 876) \
         A_Admin.AddBagItem(0, 1, {item_id})"
    ))
    .expect("carried weapon");
    clear_recorded_lua_errors(&env);
    env.exec(&format!("typeLine('/use {name}')"))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    env.exec(&format!(
        "assert(GetInventoryItemID('player', 16) == {item_id}, 'main hand') \
         assert(C_Container.GetContainerItemID(0, 1) == 25, 'the old weapon takes the bag slot')"
    ))
    .unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn typed_use_line_with_an_item_name_wears_the_weapon() {
    assert_use_line_wears("Compact Hammer", 1009);
}

/// Shadow Sword (945) has no row in the Retail specialization table.
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn typed_use_line_wears_a_weapon_that_only_classic_data_lists() {
    assert_use_line_wears("Shadow Sword", 945);
}

/// Skinning Knife (7005) is one-handed on these clients. It goes beside the sword only
/// with a known Dual Wield spell, and else replaces it.
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn right_click_fills_an_empty_off_hand_with_a_known_dual_wield() {
    let env = vendor_env();
    env.state().borrow_mut().player.equipped_items.clear();
    env.exec(
        r#"
        local function rightClickKnife()
            A_Admin.ClearBags()
            A_Admin.EquipItem(16, 25)
            A_Admin.AddBagItem(0, 1, 7005)
            C_Container.UseContainerItem(0, 1)
        end
        rightClickKnife()
        assert(GetInventoryItemID("player", 16) == 7005, "replaces the main hand")
        assert(GetInventoryItemID("player", 17) == nil, "off hand stays empty")

        A_Admin.LearnSpell(674)
        rightClickKnife()
        assert(GetInventoryItemID("player", 16) == 25, "main hand")
        assert(GetInventoryItemID("player", 17) == 7005, "off hand")
        "#,
    )
    .unwrap_or_else(|error| panic!("{error}"));
}

/// Two belts that bind on equip: Silver Defias Belt (832) and Support Girdle (1215).
#[cfg(any(classic_client_api, feature = "client-wrath"))]
const BIND_QUESTION: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 832)
    A_Admin.AddBagItem(0, 2, 1215)
    openBackpack()
    oldBelt = assert(GetInventoryItemID("player", 6), "a belt is worn")
    function askToWear(slot)
        bagButton(0, slot):Click("RightButton")
        local name = assert(StaticPopup_Visible("EQUIP_BIND"), "the question opens")
        assert(GetInventoryItemID("player", 6) == oldBelt, "nothing is worn before the answer")
        return name
    end
    function assertBelts(worn, first, second)
        assert(not StaticPopup_Visible("EQUIP_BIND"), "the question is closed")
        assert(GetInventoryItemID("player", 6) == worn, "worn belt")
        assert(C_Container.GetContainerItemID(0, 1) == first, "first bag slot")
        assert(C_Container.GetContainerItemID(0, 2) == second, "second bag slot")
        assert(not CursorHasItem(), "the cursor is empty")
    end
"#;

#[cfg(any(classic_client_api, feature = "client-wrath"))]
#[test]
fn a_right_click_on_a_bind_on_equip_item_asks_and_each_answer_closes_the_question() {
    let env = vendor_env();
    clear_recorded_lua_errors(&env);
    let run = |lua: &str| env.exec(lua).unwrap_or_else(|error| panic!("{error}"));
    run(BIND_QUESTION);

    run(r#"_G[askToWear(1).."Button2"]:Click() assertBelts(oldBelt, 832, 1215)"#);
    run("askToWear(1)");
    env.send_key_press("ESCAPE", None).expect("press Escape");
    run("assertBelts(oldBelt, 832, 1215)");
    run(r#"_G[askToWear(2).."Button1"]:Click() assertBelts(1215, 832, oldBelt)"#);

    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}
