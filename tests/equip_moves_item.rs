//! A right click on a weapon in the vendor bag window wears it, and the vendor
//! character window shows it. A typed `/use` of its name does not wear a carried
//! item. Each client runs its own frames.

use crate::common::item_use::take_used;
use crate::common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::c_api::item_spell::item_equip::OwnedItemEquipInputs;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BagItem;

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

/// Mists: the popout button of a slot lists the items that the slot takes, and a click wears one.
#[cfg(feature = "client-mists")]
#[test]
fn the_slot_flyout_lists_and_wears_a_carried_weapon() {
    let env = vendor_env();
    clear_recorded_lua_errors(&env);
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.EquipItem(16, 25)
        A_Admin.EquipItem(17, 876)
        A_Admin.AddBagItem(0, 1, 1009)
        A_Admin.AddBagItem(0, 2, 6948)
        ToggleCharacter("PaperDollFrame")
        EquipmentFlyoutPopoutButton_OnClick(CharacterMainHandSlot.popoutButton)
        local found
        for _, button in ipairs(EquipmentFlyoutFrame.buttons) do
            if button:IsShown() and button.location < EQUIPMENTFLYOUT_FIRST_SPECIAL_LOCATION then
                assert(not found, "only the carried weapon")
                found = button
            end
        end
        assert(found and EquipmentManager_GetItemInfoByLocation(found.location) == 1009)
        found:Click()
        "#,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    env.process_timers().unwrap();
    env.exec(
        r#"
        assert(GetInventoryItemID("player", 16) == 1009, "main hand")
        assert(C_Container.GetContainerItemID(0, 1) == 25, "the old weapon is in the bag")
        "#,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// Records the events of one right click; `ITEM_LOCKED` sees the lock.
const LOCK_CYCLE: &str = r#"
    A_Admin.ClearBags()
    A_Admin.EquipItem(16, 25)
    A_Admin.EquipItem(17, 876)
    A_Admin.AddBagItem(0, 1, 1009)
    local seen, listener = {}, CreateFrame("Frame")
    for _, event in ipairs({"ITEM_LOCK_CHANGED", "ITEM_LOCKED", "ITEM_UNLOCKED"}) do
        listener:RegisterEvent(event)
    end
    listener:SetScript("OnEvent", function(_, event, bag, slot)
        if event == "ITEM_LOCKED" then
            assert(C_Container.GetContainerItemInfo(0, 1).isLocked, "locked at the event")
        end
        seen[#seen + 1] = event..","..bag..","..slot
    end)
    C_Container.UseContainerItem(0, 1)
    listener:UnregisterAllEvents()
    lockEvents = table.concat(seen, ";")
    assert(not C_Container.GetContainerItemInfo(0, 1).isLocked, "the old weapon is free")
"#;

/// The Wrath interface code has no `ITEM_LOCKED`; its EquipmentManager uses `ITEM_UNLOCKED`.
#[test]
fn an_equip_request_sends_one_lock_and_unlock_cycle() {
    let env = vendor_env();
    clear_recorded_lua_errors(&env);
    env.exec(LOCK_CYCLE)
        .unwrap_or_else(|error| panic!("{error}"));
    let locked = if cfg!(feature = "client-wrath") {
        ""
    } else {
        "ITEM_LOCKED,0,1;"
    };
    let expected = format!("ITEM_LOCK_CHANGED,0,1;{locked}ITEM_LOCK_CHANGED,0,1;ITEM_UNLOCKED,0,1");
    assert_eq!(env.eval::<String>("return lockEvents").unwrap(), expected);
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// `/equip` of a carried Traveler's Backpack (4500), then of a weapon. No modeled
/// slot takes a bag, so nothing moves and the lock of the request ends.
const EQUIP_A_CARRIED_BAG: &str = r#"
    A_Admin.ClearBags()
    A_Admin.EquipItem(16, 25)
    A_Admin.EquipItem(17, 876)
    A_Admin.AddBagItem(0, 2, 1009)
    A_Admin.AddBagItem(0, 5, 4500)
    local seen, listener = {}, CreateFrame("Frame")
    listener:RegisterEvent("ITEM_LOCK_CHANGED")
    listener:RegisterEvent("ITEM_UNLOCKED")
    listener:SetScript("OnEvent", function(_, event, bag, slot)
        seen[#seen + 1] = event..","..bag..","..slot
    end)
    typeLine("/equip Traveler's Backpack")
    listener:UnregisterAllEvents()
    lockEvents = table.concat(seen, ";")
    assert(C_Container.GetContainerItemID(0, 5) == 4500, "the bag stays")
    assert(not C_Container.GetContainerItemInfo(0, 5).isLocked, "the bag is free")
    typeLine("/equip Compact Hammer")
    assert(GetInventoryItemID("player", 16) == 1009, "the weapon is equipped")
    typeLine("/equip Traveler's Backpack")
    assert(not C_Container.GetContainerItemInfo(0, 5).isLocked, "the bag is free again")
"#;

fn requested_items(env: &WowLuaEnv) -> Vec<u32> {
    let sim = env.state().borrow();
    let requests = sim.item_equip.requests.iter();
    requests.map(|request| request.item_id).collect()
}

#[test]
fn an_equip_line_for_a_bag_leaves_no_lock() {
    let env = vendor_env();
    env.exec(TYPE_LINE).expect("chat helper");
    clear_recorded_lua_errors(&env);
    env.exec(EQUIP_A_CARRIED_BAG)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        env.eval::<String>("return lockEvents").unwrap(),
        "ITEM_LOCK_CHANGED,0,5;ITEM_LOCK_CHANGED,0,5;ITEM_UNLOCKED,0,5"
    );
    assert_eq!(requested_items(&env), [4500, 1009, 4500]);
    // Only the Mainline clients and Forever model the bag sort.
    if cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )) {
        env.exec(
            "C_Container.SortBags() \
             assert(C_Container.GetContainerItemID(0, 5) == nil, 'the sort takes the bag')",
        )
        .unwrap_or_else(|error| panic!("{error}"));
    }
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// The client checks the level before it asks for a binding.
#[test]
fn a_weapon_above_the_player_level_asks_no_binding_question() {
    let env = vendor_env();
    let row = wow_ui_sim::items::get_item(1009).unwrap().clone();
    let bind_on_equip = wow_ui_sim::items::ItemInfo {
        bonding: 2,
        required_level: 60,
        ..row
    };
    env.state()
        .borrow_mut()
        .item_overrides
        .insert(1009, bind_on_equip);
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 1009)
        asked = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("EQUIP_BIND_CONFIRM")
        listener:SetScript("OnEvent", function() asked = asked + 1 end)
        "#,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    for (level, asked) in [(10, 0), (60, 1)] {
        env.state().borrow_mut().player.level = level;
        env.exec("(C_Container.UseContainerItem or UseContainerItem)(0, 1)")
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(env.eval::<i32>("return asked").unwrap(), asked);
    }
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
fn right_click_on_a_bag_hearthstone_uses_it() {
    let env = vendor_env();
    env.exec(
        "A_Admin.ClearBags() A_Admin.AddBagItem(0, 1, 6948) openBackpack() \
         bagButton(0, 1):Click('RightButton')",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(take_used(&env), Some((Some(0), 1)));
}

/// The chat edit box of the client. Wrath sends it through `ChatEdit_SendText`.
const TYPE_LINE: &str = if cfg!(feature = "client-wrath") {
    "function typeLine(text) ChatFrame1EditBox:SetText(text) ChatEdit_SendText(ChatFrame1EditBox) end"
} else {
    "function typeLine(text) DEFAULT_CHAT_FRAME.editBox:SetText(text) DEFAULT_CHAT_FRAME.editBox:SendText() end"
};

/// Records what the player can see of an item use or an equip.
const WATCH_USE: &str = r#"
    seen = {}
    local listener = CreateFrame("Frame")
    for _, event in ipairs({"UI_ERROR_MESSAGE", "ITEM_LOCK_CHANGED", "PLAYER_EQUIPMENT_CHANGED",
            "USE_BIND_CONFIRM", "CONFIRM_BEFORE_USE", "USE_NO_REFUND_CONFIRM"}) do
        listener:RegisterEvent(event)
    end
    listener:SetScript("OnEvent", function(_, event, ...)
        seen[#seen + 1] = event == "UI_ERROR_MESSAGE" and select(-1, ...) or event
    end)
"#;

/// Types `/use <name>` for an item in the first bag slot. Returns what the player sees.
fn typed_use(env: &WowLuaEnv, name: &str, item_id: u32) -> String {
    env.exec(TYPE_LINE).expect("chat helper");
    env.exec(&format!(
        "A_Admin.ClearBags() A_Admin.EquipItem(16, 25) A_Admin.AddBagItem(0, 1, {item_id})"
    ))
    .expect("carried item");
    env.exec(WATCH_USE).expect("listener");
    clear_recorded_lua_errors(env);
    env.exec(&format!("typeLine('/use {name}')"))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
    env.exec(&format!(
        "assert(C_Container.GetContainerItemID(0, 1) == {item_id}, 'the item stays in the bag') \
         assert(GetInventoryItemID('player', 16) == 25, 'main hand')"
    ))
    .unwrap_or_else(|error| panic!("{error}"));
    env.eval("return table.concat(seen, ';')").expect("events")
}

/// A weapon without a use effect: a typed name does not equip it and says nothing.
fn assert_use_line_ignores(name: &str, item_id: u32) {
    let env = vendor_env();
    assert_eq!(typed_use(&env, name, item_id), "");
    let sim = env.state().borrow();
    assert!(sim.item_equip.requests.is_empty());
    assert!(sim.casting.is_none());
}

#[test]
fn typed_use_line_does_nothing_for_an_unworn_weapon() {
    assert_use_line_ignores("Compact Hammer", 1009);
}

/// Shadow Sword (945) has no row in the Retail specialization table.
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn typed_use_line_does_nothing_for_a_weapon_that_only_classic_data_lists() {
    assert_use_line_ignores("Shadow Sword", 945);
}

/// Talisman of Ephemeral Power (18820) is a trinket with a use effect. Mainline goes on
/// to the use; the Classic clients say that it must be equipped. A bag click equips it.
#[test]
fn typed_use_line_with_an_unworn_on_use_trinket() {
    const TRINKET: u32 = 18820;
    let env = vendor_env();
    let seen = typed_use(&env, "Talisman of Ephemeral Power", TRINKET);
    // The use spell is instant: a use starts the cooldown of the item.
    let used = env.state().borrow().item_cooldowns.contains_key(&TRINKET);
    if cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )) {
        assert_eq!(seen, "");
        assert!(used);
    } else {
        let must_equip: String = env.eval("return ERR_MUST_EQUIP_ITEM").unwrap();
        assert_eq!(seen, must_equip);
        assert!(!used);
    }
    assert!(env.state().borrow().item_equip.requests.is_empty());

    env.exec(
        "(C_Container.UseContainerItem or UseContainerItem)(0, 1) \
         assert(GetInventoryItemID('player', 13) == 18820 \
             or GetInventoryItemID('player', 14) == 18820, 'the bag click equips it')",
    )
    .unwrap_or_else(|error| panic!("{error}"));
}

/// Clean room answer 164: a bag click on a refundable bind-on-use item asks only the
/// binding.
#[test]
fn a_bag_click_asks_the_first_use_prompt_that_applies() {
    const HEARTHSTONE: u32 = 6948;
    let env = vendor_env();
    {
        let mut sim = env.state().borrow_mut();
        let row = wow_ui_sim::items::get_item(HEARTHSTONE).unwrap().clone();
        let bind_on_use = wow_ui_sim::items::ItemInfo { bonding: 3, ..row };
        sim.item_overrides.insert(HEARTHSTONE, bind_on_use);
        let item = BagItem {
            owned_identity: Some(63),
            item_id: HEARTHSTONE,
            stack_count: 1,
            hyperlink: None,
            durability: None,
            applied_transmog: None,
        };
        sim.bag_items.insert((0, 1), item);
        let refundable = OwnedItemEquipInputs {
            refund_timer_delta: Some(0),
            ..Default::default()
        };
        sim.item_equip.inputs.insert(63, refundable);
    }
    env.exec(WATCH_USE).expect("listener");
    clear_recorded_lua_errors(&env);
    env.exec("C_Container.UseContainerItem(0, 1)")
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    let seen: String = env.eval("return table.concat(seen, ';')").expect("events");
    assert_eq!(seen, "USE_BIND_CONFIRM");
    assert_eq!(take_used(&env), None);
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
