//! A right click on a weapon in the vendor bag window wears it, and the vendor
//! character window shows it. A typed `/use` of its name wears it too. Each client
//! runs its own frames.

use crate::common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

/// Gives `openBackpack` and `bagButton` over the Mainline container frames.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn vendor_env() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    env.exec(
        r#"
        function openBackpack()
            OpenBackpack()
            A_Admin.AdvanceTime(.6)
        end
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

/// Gives `openBackpack` and `bagButton` over the classic container frames.
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
fn vendor_env() -> WowLuaEnv {
    let env = crate::classic_bags_bank::classic_env();
    env.exec("openBackpack, bagButton = showBackpack, slotButton")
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

/// The Wrath interface code has no `ITEM_LOCKED`.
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
        env.exec("C_Container.UseContainerItem(0, 1)")
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(env.eval::<i32>("return asked").unwrap(), asked);
    }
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
