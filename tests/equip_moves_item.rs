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
