//! The stock `CONFIRM_MAIL_ITEM_UNREFUNDABLE` dialog of each client, from the attach to the answer.
//! See `docs/specs/mail-draft-attachment-swap.md`.

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;
#[cfg(modern_retail_api)]
#[path = "common/token_ui_fixtures.rs"]
mod token_ui_fixtures;

use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::c_api::container_purchase::PurchaseRecord;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::WowFontSystem;

/// The send tab of an open mailbox. No simulator code writes a refund record, so the test
/// supplies the one of the item in backpack slot 1.
fn env_with_refundable_item() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    // `wow-sim` always has fonts. The letter body needs them for its cursor event.
    let fonts = WowFontSystem::new_without_casc();
    env.set_font_system(Rc::new(RefCell::new(fonts)));
    // The mail tab opens the bags. The Mainline bag frame needs its token tracker.
    #[cfg(modern_retail_api)]
    token_ui_fixtures::load_token_ui(&env);
    env.state().borrow_mut().lua_errors.clear();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.ClearInbox()
        A_Admin.AddBagItem(0, 1, 117, 2)
        A_Admin.OpenMailbox()
        MailFrameTab_OnClick(nil, 2)
        "#,
    )
    .expect("open the send tab");
    let mut guard = env.state().borrow_mut();
    let sim = &mut *guard;
    let item = sim.bag_items.get_mut(&(0, 1)).expect("bag item");
    let identity = *item.owned_identity.get_or_insert(9_000_001);
    sim.purchase_inputs
        .records
        .insert(identity, PurchaseRecord::default());
    drop(guard);
    env
}

/// Attaches the item, clicks a button of the dialog and checks that the dialog is gone.
fn answer_with_button(button: u32) -> WowLuaEnv {
    let env = env_with_refundable_item();
    env.exec(&format!(
        r#"
        local function findDialog()
            for index = 1, 4 do
                local dialog = _G["StaticPopup" .. index]
                if dialog and dialog:IsShown() and dialog.which == "CONFIRM_MAIL_ITEM_UNREFUNDABLE" then
                    return dialog
                end
            end
        end
        C_Container.PickupContainerItem(0, 1)
        ClickSendMailItemButton(1)
        local dialog = assert(findDialog(), "no dialog after the attach")
        assert(dialog.data.slot == 1 and dialog.data.link == GetSendMailItemLink(1))
        assert(SendMailFrameLockSendMail:IsShown(), "the letter is not covered")
        _G[dialog:GetName() .. "Button{button}"]:Click()
        assert(not findDialog(), "the dialog stays open")
        assert(not SendMailFrameLockSendMail:IsShown(), "the letter stays covered")
        "#
    ))
    .expect("answer the dialog");
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "{errors:?}");
    env
}

#[test]
fn the_accept_button_keeps_the_item_in_the_letter() {
    let env = answer_with_button(1);
    env.exec(
        "assert(HasSendMailItem(1) and C_Container.GetContainerItemInfo(0, 1).isLocked == true)",
    )
    .expect("the item is attached");
}

#[test]
fn the_cancel_button_gives_the_item_back() {
    let env = answer_with_button(2);
    env.exec(
        "assert(not HasSendMailItem(1) and not GetCursorInfo()) \
         assert(C_Container.GetContainerItemInfo(0, 1).isLocked == false)",
    )
    .expect("the item is free");
}
