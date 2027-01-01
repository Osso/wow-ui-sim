//! Integration tests for `src/lua_api/globals/mail_verbs.rs`.

use crate::common::event_log;
use wow_ui_sim::c_api::container_purchase::PurchaseRecord;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── SendMail ──────────────────────────────────────────────────────────────────

#[test]
fn send_mail_appends_to_inbox_and_fires_send_success() {
    let env = env();
    event_log::install(&env);
    env.exec(
        r#"A_Admin.ClearInbox()
           A_Admin.SetMoney(GetSendMailPrice())
           SendMail("Recipient", "Hello", "Body text")"#,
    )
    .unwrap();
    let st = env.state().borrow();
    let inbox = &st.player.inbox;
    assert_eq!(inbox.len(), 1);
    assert_eq!(inbox[0].sender, "Recipient");
    assert_eq!(inbox[0].subject, "Hello");
    assert_eq!(inbox[0].body, "Body text");
    drop(st);

    assert_eq!(
        event_log::take(&env)
            .into_iter()
            .filter(|event| event.starts_with("MAIL_"))
            .collect::<Vec<_>>(),
        ["MAIL_SEND_SUCCESS", "MAIL_INBOX_UPDATE"]
    );
}

#[test]
fn send_mail_with_empty_recipient_is_noop() {
    let env = env();
    let before = env.state().borrow().player.inbox.len();
    env.exec(r#"SendMail("", "Hello", "Body")"#).unwrap();
    assert_eq!(env.state().borrow().player.inbox.len(), before);
}

#[test]
fn unpaid_send_mail_reports_failure_without_an_item() {
    let env = env();
    event_log::install(&env);
    env.exec(r#"A_Admin.SetMoney(0); SendMail("Recipient", "Hello", "Body")"#)
        .unwrap();
    let failed = "MAIL_FAILED|nil".to_owned();
    let expected = if cfg!(feature = "client-wrath") {
        vec!["MAIL_FAILED".to_owned()]
    } else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
        vec![failed]
    } else if cfg!(feature = "client-mists") {
        vec![money_error(), failed]
    } else {
        vec![failed, money_error()]
    };
    assert_eq!(take_refusal_events(&env), expected);
}

/// The attached money alone is affordable, and the postage makes the price too high.
#[test]
fn unpaid_postage_keeps_the_money_and_the_draft() {
    let env = env();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.ClearInbox()
        A_Admin.SetMoney(100)
        A_Admin.AddBagItem(0, 1, 117, 1)
        C_Container.PickupContainerItem(0, 1)
        ClickSendMailItemButton(1)
        assert(SetSendMailMoney(100) == true)
        SendMail("Recipient", "Subject", "")
        assert(GetMoney() == 100 and GetSendMailMoney() == 100)
        assert(HasSendMailItem(1) and GetInboxNumItems() == 0)
        "#,
    )
    .unwrap();
}

/// The refusal of the client itself. Wrath sends the text only.
fn money_error() -> String {
    let text = "You don't have enough money.";
    if cfg!(feature = "client-wrath") {
        format!("UI_ERROR_MESSAGE|{text}")
    } else if cfg!(classic_client_api) {
        format!("UI_ERROR_MESSAGE|43|{text}")
    } else {
        format!("UI_ERROR_MESSAGE|48|{text}")
    }
}

/// The events of `SetSendMailMoney` since the last read.
fn take_money_events(env: &WowLuaEnv) -> Vec<String> {
    event_log::take(env)
        .into_iter()
        .filter(|event| {
            ["MAIL_", "UI_ERROR_MESSAGE|", "SEND_MAIL_MONEY_CHANGED"]
                .iter()
                .any(|prefix| event.starts_with(prefix))
        })
        .collect()
}

/// The refusal is clean-room VERIFIED for Mists and Retail (request 109). The event of a success
/// is VERIFIED for Mists only.
#[test]
fn set_send_mail_money_keeps_the_amount_when_the_player_cannot_pay() {
    let env = env();
    event_log::install(&env);
    env.exec("A_Admin.SetMoney(100) assert(SetSendMailMoney(100) == true)")
        .unwrap();
    assert_eq!(take_money_events(&env), ["SEND_MAIL_MONEY_CHANGED"]);
    env.exec("assert(SetSendMailMoney(101) == false and GetSendMailMoney() == 100)")
        .unwrap();
    assert_eq!(take_money_events(&env), [money_error()]);
}

/// Clean-room VERIFIED for Mists (request 109); the exact Retail limit is INFERRED.
#[test]
fn set_send_mail_money_refuses_the_limit_without_an_event() {
    let limit: i64 = if cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )) {
        100_000_000_000
    } else {
        10_000_000_000
    };
    let env = env();
    env.state().borrow_mut().player.money = limit;
    event_log::install(&env);
    env.exec(&format!(
        "assert(SetSendMailMoney({limit}) == false and GetSendMailMoney() == 0)"
    ))
    .unwrap();
    assert!(take_money_events(&env).is_empty());
    env.exec(&format!("assert(SetSendMailMoney({}) == true)", limit - 1))
        .unwrap();
}

/// Clean-room VERIFIED for Mists and Retail (request 109).
#[test]
fn send_mail_price_is_the_money_and_the_postage_of_each_attachment() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetMoney(1000)
        A_Admin.ClearBags()
        assert(GetSendMailPrice() == 30)
        SetSendMailMoney(500)
        assert(GetSendMailPrice() == 530)
        for slot = 1, 2 do
            A_Admin.AddBagItem(0, slot, 117, 1)
            C_Container.PickupContainerItem(0, slot)
            ClickSendMailItemButton(slot)
            assert(GetSendMailPrice() == 500 + 30 * slot)
        end
        SendMail("Recipient", "Subject", "")
        assert(GetMoney() == 1000 - 560)
        "#,
    )
    .unwrap();
}

/// The mail and error events since the last read, with their arguments.
fn take_refusal_events(env: &WowLuaEnv) -> Vec<String> {
    event_log::take(env)
        .into_iter()
        .filter(|event| event.starts_with("MAIL_") || event.starts_with("UI_ERROR_MESSAGE|"))
        .collect()
}

/// Clean-room VERIFIED order for Retail, Forever, PTR and Mists.
#[test]
fn full_bags_report_the_refused_mail_item() {
    for claim in ["TakeInboxItem(1, 1)", "AutoLootMailItem(1)"] {
        let env = env();
        env.exec(
            r#"A_Admin.ClearBags()
               A_Admin.ClearInbox()
               for bag = 0, 5 do
                   for slot = 1, C_Container.GetContainerNumSlots(bag) do
                       A_Admin.AddBagItem(bag, slot, 6948, 1)
                   end
               end
               A_Admin.AddMail("Thrall", "Copper", "Take it", 0, {{ item_id = 2840, count = 1 }})"#,
        )
        .unwrap();
        event_log::install(&env);
        env.exec(claim).unwrap();
        assert_eq!(env.state().borrow().player.inbox[0].items.len(), 1);
        let failed = "MAIL_FAILED|2840".to_owned();
        let error = "UI_ERROR_MESSAGE|3|Inventory is full.".to_owned();
        let expected = if cfg!(feature = "client-wrath") {
            vec![]
        } else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
            vec![failed]
        } else if cfg!(feature = "client-mists") {
            vec![error, failed]
        } else {
            vec![failed, error]
        };
        assert_eq!(take_refusal_events(&env), expected, "{claim}");
    }
}

/// The client refuses the claim itself, so there is no `MAIL_FAILED` (clean-room VERIFIED for
/// Mists, and for `AutoLootMailItem` on Retail; INFERRED for the other cases).
#[test]
fn unaffordable_cod_claims_report_only_the_error() {
    let expected = if cfg!(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    )) {
        Vec::new()
    } else {
        vec![money_error()]
    };
    for claim in ["TakeInboxItem(1, 1)", "AutoLootMailItem(1)"] {
        let env = env();
        env.exec(
            r#"A_Admin.ClearBags()
               A_Admin.ClearInbox()
               A_Admin.SetMoney(99)
               A_Admin.AddMail("Thrall", "Copper", "Pay me", 0, {{ item_id = 2840, count = 1 }})"#,
        )
        .unwrap();
        env.state().borrow_mut().player.inbox[0].cod_amount = 100;
        event_log::install(&env);
        env.exec(claim).unwrap();
        let state = env.state().borrow();
        assert_eq!(state.player.inbox[0].items.len(), 1);
        assert_eq!(state.player.money, 99);
        drop(state);
        assert_eq!(take_refusal_events(&env), expected, "{claim}");
    }
}

#[test]
fn send_mail_clears_pending_attachments_and_money() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetMoney(5000 + GetSendMailPrice())
        A_Admin.AddBagItem(0, 1, 117, 2)
        C_Container.PickupContainerItem(0, 1)
        ClickSendMailItemButton(1)
        SetSendMailMoney(5000)
        SendMail("Recipient", "Subj", "")
        "#,
    )
    .unwrap();
    let st = env.state().borrow();
    assert_eq!(st.player.send_mail_money, 0);
    assert_eq!(st.player.send_mail_cod, 0);
    assert_eq!(st.player.inbox.last().map(|m| m.money), Some(5000));
    assert!(st.player.send_mail_items.iter().all(Option::is_none));
    let attachments = &st.player.inbox.last().unwrap().items;
    assert_eq!(attachments.len(), 1);
    assert_eq!((attachments[0].item_id, attachments[0].count), (117, 2));
    assert_eq!(st.player.money, 0);
}

// ── DeleteMail ────────────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn delete_mail_removes_indexed_entry_and_fires_inbox_update() {
    let env = env();
    env.exec(
        r#"A_Admin.ClearInbox()
               A_Admin.SetInboxCount(3)"#,
    )
    .unwrap();
    let before = env.state().borrow().player.inbox.len();
    assert_eq!(before, 3);
    event_log::install(&env);
    env.exec("DeleteMail(2)").unwrap();
    let st = env.state().borrow();
    assert_eq!(st.player.inbox.len(), 2);
    drop(st);
    env.process_timers().unwrap();
    assert_eq!(event_log::take(&env), ["MAIL_INBOX_UPDATE"]);
}

#[test]
#[cfg(not(modern_retail_api))]
fn delete_mail_out_of_range_is_noop() {
    let env = env();
    env.exec(
        r#"A_Admin.ClearInbox()
               A_Admin.SetInboxCount(1)"#,
    )
    .unwrap();
    env.exec("DeleteMail(99)").unwrap();
    assert_eq!(env.state().borrow().player.inbox.len(), 1);
}

// ── ForwardMail ───────────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn forward_mail_replaces_sender_and_keeps_body() {
    let env = env();
    env.exec(
        r#"A_Admin.ClearInbox()
           A_Admin.AddMail("Thrall", "Warning", "Lok-tar!")"#,
    )
    .unwrap();
    env.exec(r#"ForwardMail(1, "Jaina")"#).unwrap();
    let st = env.state().borrow();
    let inbox = &st.player.inbox;
    assert_eq!(inbox.len(), 1, "forward keeps exactly one entry");
    assert_eq!(inbox[0].sender, "Jaina");
    assert!(
        inbox[0].subject.starts_with("Fwd: "),
        "default subject must prepend Fwd:, got {:?}",
        inbox[0].subject
    );
    assert_eq!(inbox[0].body, "Lok-tar!");
}

#[test]
#[cfg(not(modern_retail_api))]
fn forward_mail_custom_subject_wins() {
    let env = env();
    env.exec(
        r#"A_Admin.ClearInbox()
           A_Admin.AddMail("Thrall", "Warning", "Lok-tar!")
           ForwardMail(1, "Jaina", "Custom Subject")"#,
    )
    .unwrap();
    let st = env.state().borrow();
    assert_eq!(st.player.inbox[0].subject, "Custom Subject");
}

#[test]
#[cfg(not(modern_retail_api))]
fn forward_mail_missing_recipient_is_noop() {
    let env = env();
    env.exec(
        r#"A_Admin.ClearInbox()
           A_Admin.AddMail("Thrall", "S", "B")"#,
    )
    .unwrap();
    let before_sender = env.state().borrow().player.inbox[0].sender.clone();
    env.exec(r#"ForwardMail(1, "")"#).unwrap();
    assert_eq!(env.state().borrow().player.inbox[0].sender, before_sender);
}

// ── CloseMail ─────────────────────────────────────────────────────────────────

/// Events of one open and one close. The vendor MailFrame closes on the first close event.
/// VERIFIED for Mists (clean room requests 114 and 121) and for the Retail close (121); the
/// other clients are INFERRED.
const MAILBOX_EVENTS: (&[&str], &[&str]) = if cfg!(feature = "client-wrath") {
    (&["MAIL_SHOW"], &["MAIL_CLOSED"])
} else if cfg!(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)) {
    (
        &["MAIL_SHOW", "PLAYER_INTERACTION_MANAGER_FRAME_SHOW|17"],
        MANAGER_CLOSE_EVENTS,
    )
} else {
    (
        &["PLAYER_INTERACTION_MANAGER_FRAME_SHOW|17"],
        MANAGER_CLOSE_EVENTS,
    )
};

const MANAGER_CLOSE_EVENTS: &[&str] = &[
    "SECURE_TRANSFER_CANCEL",
    "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|17",
    "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|0",
];

/// The event that hides the vendor MailFrame, and how often one close sends it.
const HIDE_EVENT: (&str, usize) = if cfg!(feature = "client-wrath") {
    ("MAIL_CLOSED", 1)
} else {
    ("PLAYER_INTERACTION_MANAGER_FRAME_HIDE", 2)
};

#[test]
fn mailbox_events_are_in_the_client_order_on_each_close_path() {
    let (open, close) = MAILBOX_EVENTS;
    let env = env();
    event_log::install(&env);
    for close_call in [
        "CloseMail()",
        "A_Admin.CloseMailbox()",
        "C_PlayerInteractionManager.ClearInteraction(17)",
    ] {
        env.exec("A_Admin.OpenMailbox()").unwrap();
        assert_eq!(event_log::take(&env), open, "open before {close_call}");
        env.exec(close_call).unwrap();
        assert_eq!(event_log::take(&env), close, "{close_call}");
    }
}

/// Clean-room VERIFIED for Retail, Forever, PTR and Mists: no `CloseInbox` function, and
/// `CloseMail` returns when no mailbox is open.
#[test]
fn close_mail_without_a_mailbox_sends_nothing() {
    let env = env();
    env.exec("assert(CloseInbox == nil)").unwrap();
    event_log::install(&env);
    env.exec("CloseMail()").unwrap();
    env.process_timers().unwrap();
    assert!(event_log::take(&env).is_empty());
}

#[test]
fn close_mail_ends_an_open_mailbox_once_and_keeps_the_inbox() {
    let env = env();
    env.exec(&format!(
        r#"A_Admin.ClearInbox()
           A_Admin.SetInboxCount(2)
           A_Admin.OpenMailbox()
           local frame = CreateFrame("Frame")
           frame:RegisterEvent("{}")
           frame:SetScript("OnEvent", function() CloseMail() end)"#,
        HIDE_EVENT.0
    ))
    .unwrap();
    event_log::install(&env);
    env.exec("CloseMail(); CloseMail()").unwrap();
    env.process_timers().unwrap();
    assert_eq!(event_log::take(&env), MAILBOX_EVENTS.1);
    assert_eq!(env.state().borrow().player.inbox.len(), 2);
}

/// Full bags, and a stack of two items attached from slot 1 to the letter.
/// Wrath MailFrame.lua:822 reads `name, texture, count, quality`; the other clients have the
/// item ID after the name.
const LETTER_ITEM: &str = if cfg!(feature = "client-wrath") {
    "function letterName() return (GetSendMailItem(1)) end
     function letterCount() return (select(3, GetSendMailItem(1))) end"
} else {
    "function letterName() return (GetSendMailItem(1)) end
     function letterCount() return (select(4, GetSendMailItem(1))) end"
};

const LETTER_WITH_ITEMS: &str = r#"
    A_Admin.ClearBags()
    A_Admin.ClearInbox()
    for bag = 0, 5 do
        for slot = 1, C_Container.GetContainerNumSlots(bag) do
            if bag ~= 0 or slot ~= 1 then A_Admin.AddBagItem(bag, slot, 6948, 1) end
        end
    end
    A_Admin.AddBagItem(0, 1, 117, 2)
    A_Admin.OpenMailbox()
    C_Container.PickupContainerItem(0, 1)
    ClickSendMailItemButton(1)
    A_Admin.SetMoney(80)
    SetSendMailMoney(50)

    function assertStack(slot, itemID, count, locked)
        local item = C_Container.GetContainerItemInfo(0, slot)
        assert(item and item.itemID == itemID and item.stackCount == count, 'stack in slot ' .. slot)
        assert(item.isLocked == locked, 'lock of slot ' .. slot)
    end
    assert(HasSendMailItem(1) and not GetCursorInfo())
    assertStack(1, 117, 2, true)
"#;

const CLEAR_MAIL_INTERACTION: &str = "C_PlayerInteractionManager.ClearInteraction(17)";

/// VERIFIED for Retail and Mists (R88h201, clean room 121 and 122); INFERRED for the others.
#[test]
fn each_release_of_the_letter_only_unlocks_its_items() {
    let remove = "ClickSendMailItemButton(1, true)";
    for release in [
        "ClearSendMail()",
        "CloseMail()",
        CLEAR_MAIL_INTERACTION,
        remove,
    ] {
        let env = env();
        env.exec(LETTER_WITH_ITEMS).unwrap();
        event_log::install(&env);
        env.exec(release).unwrap();
        let events = event_log::take(&env);
        let unlocks = events.iter().filter(|event| *event == "ITEM_UNLOCKED|0|1");
        assert_eq!(unlocks.count(), 1, "{release}: {events:?}");
        env.exec(
            "assertStack(1, 117, 2, false); assert(not HasSendMailItem(1) and not GetCursorInfo())",
        )
        .unwrap();
        let money = env.state().borrow().player.send_mail_money;
        assert_eq!(money, if release == remove { 50 } else { 0 }, "{release}");
        env.exec("SetSendMailMoney(0); SendMail('Jaina', 'Text only', '')")
            .unwrap();
        assert!(env.state().borrow().player.inbox[0].items.is_empty());
        env.exec("assertStack(1, 117, 2, false)").unwrap();
    }
}

/// The letter is empty when the vendor code gets the close event.
#[test]
fn the_close_event_comes_after_the_release() {
    for close in [CLEAR_MAIL_INTERACTION, "CloseMail()"] {
        let env = env();
        env.exec(LETTER_WITH_ITEMS).unwrap();
        env.exec(&format!(
            r#"closes = {{}}
               local frame = CreateFrame("Frame")
               frame:RegisterEvent("{}")
               frame:SetScript("OnEvent", function()
                   closes[#closes + 1] = HasSendMailItem(1)
                   CloseMail()
               end)"#,
            HIDE_EVENT.0
        ))
        .unwrap();
        env.exec(close).unwrap();
        let closes: i32 = env
            .eval(
                "for _, attached in ipairs(closes) do assert(attached == false) end return #closes",
            )
            .unwrap();
        assert_eq!(closes as usize, HIDE_EVENT.1, "{close}");
    }
}

/// INFERRED: the locked item cannot leave its slot by another way.
#[test]
fn an_attached_item_cannot_be_moved() {
    let env = env();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    env.exec(
        r#"
        C_Container.PickupContainerItem(0, 1)
        assert(not GetCursorInfo(), 'pickup')
        C_Container.SplitContainerItem(0, 1, 1)
        assert(not GetCursorInfo(), 'split')
        C_Container.PickupContainerItem(0, 2)
        C_Container.PickupContainerItem(0, 1)
        assert(select(2, GetCursorInfo()) == 6948, 'drop on the locked slot')
        C_Container.PickupContainerItem(0, 2)
        assertStack(1, 117, 2, true)
        assertStack(2, 6948, 1, false)
        assert(HasSendMailItem(1))
        "#,
    )
    .unwrap();
}

#[test]
fn a_replaced_attachment_goes_to_the_cursor() {
    let env = env();
    env.exec(LETTER_ITEM).unwrap();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    env.exec(
        r#"
        C_Container.PickupContainerItem(0, 2)
        ClickSendMailItemButton(1)
        assert(letterName() == 'Hearthstone', letterName())
        assert(select(2, GetCursorInfo()) == 117)
        assertStack(1, 117, 2, true)
        assertStack(2, 6948, 1, true)
        C_Container.PickupContainerItem(0, 1)
        assert(not GetCursorInfo())
        assertStack(1, 117, 2, false)
        "#,
    )
    .unwrap();
}

#[test]
fn a_refused_send_keeps_the_items_and_a_send_removes_them_once() {
    let env = env();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    env.exec(
        r#"
        A_Admin.SetMoney(79)
        SendMail('Jaina', 'Refused', '')
        assert(GetInboxNumItems() == 0 and HasSendMailItem(1))
        assertStack(1, 117, 2, true)

        A_Admin.SetMoney(80)
        SendMail('Jaina', 'Sent', '')
        assert(GetInboxNumItems() == 1 and not HasSendMailItem(1))
        assert(C_Container.GetContainerItemInfo(0, 1) == nil, 'sent items leave the bag')
        ClearSendMail()
        CloseMail()
        assert(C_Container.GetContainerItemInfo(0, 1) == nil, 'sent items do not come back')
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let sent = &state.player.inbox[0].items;
    assert_eq!(sent.len(), 1);
    assert_eq!((sent[0].item_id, sent[0].count), (117, 2));
}

/// VERIFIED for Retail and Mists (clean room 121), INFERRED for the others.
#[test]
fn clear_send_mail_reports_the_cleared_letter_also_when_it_is_empty() {
    let env = env();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    event_log::install(&env);
    let reset = [
        "SEND_MAIL_MONEY_CHANGED",
        "SEND_MAIL_COD_CHANGED",
        "MAIL_SEND_SUCCESS",
    ];
    env.exec("ClearSendMail()").unwrap();
    let unlock = ["ITEM_LOCK_CHANGED|0|1", "ITEM_UNLOCKED|0|1"];
    assert_eq!(event_log::take(&env), [&unlock[..], &reset[..]].concat());
    env.exec("ClearSendMail()").unwrap();
    assert_eq!(event_log::take(&env), reset);
}

/// VERIFIED for Retail and Mists (clean room 122), INFERRED for the others.
#[test]
fn a_right_click_clears_the_attachment_and_leaves_the_cursor_alone() {
    let env = env();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    env.exec("C_Container.PickupContainerItem(0, 2)").unwrap();
    event_log::install(&env);
    env.exec("ClickSendMailItemButton(1, true)").unwrap();
    assert_eq!(
        event_log::take(&env),
        [
            "ITEM_LOCK_CHANGED|0|1",
            "ITEM_UNLOCKED|0|1",
            "MAIL_SEND_INFO_UPDATE"
        ]
    );
    env.exec("assert(select(2, GetCursorInfo()) == 6948 and not HasSendMailItem(1))")
        .unwrap();
}

/// VERIFIED for Retail and Mists (clean room 122), INFERRED for the others.
#[test]
fn a_left_click_with_an_empty_cursor_picks_the_attachment_up() {
    for clear_item in ["", ", false"] {
        let env = env();
        env.exec(LETTER_WITH_ITEMS).unwrap();
        event_log::install(&env);
        env.exec(&format!("ClickSendMailItemButton(1{clear_item})"))
            .unwrap();
        let events = event_log::take(&env);
        let place = |name: &str| events.iter().position(|event| event.starts_with(name));
        assert!(place("ITEM_UNLOCKED").is_none(), "{events:?}");
        assert!(place("CURSOR_CHANGED").is_some(), "{events:?}");
        assert!(place("CURSOR_CHANGED") < place("MAIL_SEND_INFO_UPDATE"));
        assert_eq!(events.last().unwrap(), "MAIL_SEND_INFO_UPDATE");
        env.exec(
            "assert(select(2, GetCursorInfo()) == 117 and not HasSendMailItem(1)); \
             ClearCursor(); assertStack(1, 117, 2, false)",
        )
        .unwrap();
    }
}

/// The two updates are VERIFIED for Retail and Mists (clean room 121), INFERRED for the others.
#[test]
fn an_attach_to_an_empty_slot_updates_the_letter_around_the_cursor_clear() {
    let env = env();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    env.exec("C_Container.PickupContainerItem(0, 2)").unwrap();
    event_log::install(&env);
    env.exec("ClickSendMailItemButton(2)").unwrap();
    let events = event_log::take(&env);
    let places = |name: &str| -> Vec<usize> {
        let found = events.iter().enumerate();
        found
            .filter(|(_, event)| event.starts_with(name))
            .map(|(place, _)| place)
            .collect()
    };
    let (updates, clears) = (places("MAIL_SEND_INFO_UPDATE"), places("CURSOR_CHANGED"));
    assert_eq!((updates.len(), clears.len()), (2, 1), "{events:?}");
    assert!(
        updates[0] < clears[0] && clears[0] < updates[1],
        "{events:?}"
    );
}

/// VERIFIED for Retail and Mists (clean room 260), INFERRED for the others.
#[test]
fn a_replacement_clears_the_cursor_before_it_takes_the_old_attachment() {
    let env = env();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    env.exec("C_Container.PickupContainerItem(0, 2)").unwrap();
    event_log::install(&env);
    env.exec("ClickSendMailItemButton(1)").unwrap();
    let mut events = event_log::take(&env);
    events.retain(|event| !event.starts_with("ACTIONBAR_"));
    let names: Vec<_> = events
        .iter()
        .map(|event| event.split('|').next().unwrap())
        .collect();
    let expected = [
        "MAIL_SEND_INFO_UPDATE",
        "CURSOR_CHANGED",
        "CURSOR_CHANGED",
        "MAIL_SEND_INFO_UPDATE",
    ];
    assert_eq!(names, expected, "{events:?}");
    env.exec("ClearCursor()").unwrap();
    let mut events = event_log::take(&env);
    events.retain(|event| event.starts_with("ITEM_"));
    assert_eq!(events, ["ITEM_LOCK_CHANGED|0|1", "ITEM_UNLOCKED|0|1"]);
}

/// INFERRED: the cursor cannot keep the new attachment when the old one is gone.
#[test]
fn a_replacement_of_a_lost_attachment_clears_the_cursor() {
    let env = env();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    env.exec(
        r#"
        C_Container.PickupContainerItem(0, 2)
        A_Admin.RemoveBagItem(0, 1)
        ClickSendMailItemButton(1)
        assert(not GetCursorInfo())
        assertStack(2, 6948, 1, true)
        "#,
    )
    .unwrap();
}

/// INFERRED: code that runs in the first update cannot take the item twice.
#[test]
fn a_cursor_change_during_the_attach_does_not_double_the_item() {
    for change in ["ClearCursor()", "C_Container.PickupContainerItem(0, 3)"] {
        let env = env();
        env.exec(LETTER_WITH_ITEMS).unwrap();
        env.exec("C_Container.PickupContainerItem(0, 2)").unwrap();
        env.exec(&format!(
            r#"local frame = CreateFrame('Frame')
               frame:RegisterEvent('MAIL_SEND_INFO_UPDATE')
               frame:SetScript('OnEvent', function(self) self:UnregisterAllEvents(); {change} end)"#
        ))
        .unwrap();
        let count = |env: &WowLuaEnv| {
            let sim = env.state().borrow();
            sim.bag_items
                .values()
                .filter(|item| item.item_id == 6948)
                .count()
        };
        let in_bags = count(&env);
        env.exec("ClickSendMailItemButton(2); assert(not GetCursorInfo())")
            .unwrap();
        assert_eq!(count(&env), in_bags, "{change}");
        env.exec("assertStack(2, 6948, 1, true); assertStack(3, 6948, 1, false)")
            .unwrap();
    }
}

/// `GetSendMailItem` reads the source stack (VERIFIED for Retail and Mists, clean room 122). The
/// whole attached stack is INFERRED.
#[test]
fn a_split_part_attaches_the_whole_source_stack() {
    let env = env();
    env.exec(LETTER_ITEM).unwrap();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    env.exec(
        r#"
        ClickSendMailItemButton(1, true)
        C_Container.SplitContainerItem(0, 1, 1)
        assert(select(2, GetCursorInfo()) == 117)
        ClickSendMailItemButton(1)
        assert(not GetCursorInfo())
        assert(letterCount() == 2, 'count of the letter')
        assertStack(1, 117, 2, true)
        "#,
    )
    .unwrap();
}

/// VERIFIED for Retail and Mists (clean room 122): a refused item stays on the cursor.
#[test]
fn a_worn_item_is_not_attached_and_stays_on_the_cursor() {
    let env = env();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    env.exec(
        r#"
        A_Admin.EquipItem(16, 25)
        PickupInventoryItem(16)
        ClickSendMailItemButton(2)
        assert(select(2, GetCursorInfo()) == 25 and not HasSendMailItem(2))
        "#,
    )
    .unwrap();
}

// ── RespondMailLockSendItem ───────────────────────────────────────────────────
//
// Clean room 281: VERIFIED for Retail and Mists, mostly also for Forever and PTR; INFERRED for the
// other clients. Most of these tests supply the refund record.

/// Gives the item in the backpack slot a refund record of the full two hours.
fn supply_refund_record(env: &WowLuaEnv, slot: i32) {
    supply_purchase(env, slot, PurchaseRecord::default());
}

fn supply_purchase(env: &WowLuaEnv, slot: i32, record: PurchaseRecord) {
    let mut guard = env.state().borrow_mut();
    let sim = &mut *guard;
    let item = sim.bag_items.get_mut(&(0, slot)).expect("bag item");
    let identity = *item.owned_identity.get_or_insert(9_000_000 + slot as u64);
    sim.purchase_inputs.records.insert(identity, record);
}

/// The letter of `LETTER_WITH_ITEMS`, and a refundable item of backpack slot 2 in letter slot 2.
fn env_with_open_request() -> WowLuaEnv {
    let env = env();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    supply_refund_record(&env, 2);
    env.exec("C_Container.PickupContainerItem(0, 2)").unwrap();
    event_log::install(&env);
    env.exec("ClickSendMailItemButton(2)").unwrap();
    env
}

fn has_request_event(events: &[String]) -> bool {
    events
        .iter()
        .any(|event| event.starts_with("MAIL_LOCK_SEND_ITEMS"))
}

/// Puts the item of backpack slot 3 on the cursor and clicks the letter slot.
fn attach_third_item(env: &WowLuaEnv, letter_slot: i32) -> Vec<String> {
    env.exec("if not GetCursorInfo() then C_Container.PickupContainerItem(0, 3) end")
        .unwrap();
    event_log::take(env);
    env.exec(&format!("ClickSendMailItemButton({letter_slot})"))
        .unwrap();
    event_log::take(env)
}

fn assert_locked_out(events: &[String]) {
    assert_eq!(events.len(), 1, "{events:?}");
    assert!(events[0].starts_with("UI_ERROR_MESSAGE|"), "{events:?}");
    assert!(
        events[0].ends_with("|You can't do that right now."),
        "{events:?}"
    );
}

const CANCEL_EVENTS: [&str; 4] = [
    "ITEM_LOCK_CHANGED|0|2",
    "ITEM_UNLOCKED|0|2",
    "MAIL_SEND_INFO_UPDATE",
    "MAIL_UNLOCK_SEND_ITEMS",
];

#[test]
fn an_attach_of_a_refundable_item_asks_before_the_first_update() {
    let env = env();
    env.exec(LETTER_WITH_ITEMS).unwrap();
    supply_refund_record(&env, 2);
    env.exec(
        r#"
        C_Container.PickupContainerItem(0, 2)
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("MAIL_LOCK_SEND_ITEMS")
        frame:SetScript("OnEvent", function(_, _, slot, link)
            asked = slot == 2 and link == GetSendMailItemLink(2) and link:find("item:6948") ~= nil
            assertStack(2, 6948, 1, true)
            held = select(2, GetCursorInfo()) == 6948
        end)
        "#,
    )
    .unwrap();
    event_log::install(&env);
    env.exec("ClickSendMailItemButton(2); assert(asked and held and not GetCursorInfo())")
        .unwrap();
    let names: Vec<String> = event_log::take(&env)
        .iter()
        .filter_map(|event| event.split('|').next().map(str::to_owned))
        .filter(|name| name.starts_with("MAIL_") || name == "CURSOR_CHANGED")
        .collect();
    assert_eq!(
        names,
        [
            "MAIL_LOCK_SEND_ITEMS",
            "MAIL_SEND_INFO_UPDATE",
            "CURSOR_CHANGED",
            "MAIL_SEND_INFO_UPDATE"
        ]
    );
}

#[test]
fn an_attach_without_refund_time_does_not_ask() {
    for seconds_ago in [None, Some(7199), Some(7200)] {
        let env = env();
        env.exec("A_Admin.SetManualClock(0)").unwrap();
        env.exec(LETTER_WITH_ITEMS).unwrap();
        if let Some(seconds) = seconds_ago {
            let record = PurchaseRecord {
                purchased_at: -seconds,
                ..Default::default()
            };
            supply_purchase(&env, 3, record);
        }
        event_log::install(&env);
        let events = attach_third_item(&env, 2);
        assert_eq!(
            has_request_event(&events),
            seconds_ago == Some(7199),
            "{seconds_ago:?}: {events:?}"
        );
        env.exec("assert(HasSendMailItem(2))").unwrap();
    }
}

/// Buys the item for the cost and puts it into an empty letter. The client asks for a refundable
/// item. The host of the modern clients supplies that fact for the offer.
fn assert_bought_item_asks(item_id: u32, cost: &str, refundable: bool) {
    let env = env();
    #[cfg(modern_retail_api)]
    env.state()
        .borrow_mut()
        .merchant_item_refundable
        .insert(0, refundable);
    env.exec(&format!(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 2840, 5)
        A_Admin.SetMoney(1000)
        A_Admin.SetMerchantItems({{ {item_id} }})
        A_Admin.SetMerchantOfferCost(1, 10, {cost})
        A_Admin.OpenMerchant()
        BuyMerchantItem(1)
        local item = C_Container.GetContainerItemInfo(0, 2)
        assert(GetMoney() == 990 and item and item.itemID == {item_id}, "purchase")
        CloseMerchant()
        A_Admin.OpenMailbox()
        C_Container.PickupContainerItem(0, 2)
        "#
    ))
    .unwrap();
    event_log::install(&env);
    env.exec("ClickSendMailItemButton(1); assert(HasSendMailItem(1))")
        .unwrap();
    let events = event_log::take(&env);
    assert_eq!(
        has_request_event(&events),
        refundable,
        "{item_id} {cost}: {events:?}"
    );
}

#[test]
fn a_bought_item_with_an_extended_cost_asks_before_it_goes_into_a_letter() {
    assert_bought_item_asks(6948, "{ { 2840, 2 } }", true);
    assert_bought_item_asks(6948, "{}", false);
    assert_bought_item_asks(117, "{ { 2840, 2 } }", false);
}

#[test]
fn an_open_request_refuses_each_new_attachment() {
    let env = env_with_open_request();
    for letter_slot in [3, 1] {
        assert_locked_out(&attach_third_item(&env, letter_slot));
        env.exec(
            r#"
            assert(select(2, GetCursorInfo()) == 6948)
            assert(HasSendMailItem(1) and HasSendMailItem(2) and not HasSendMailItem(3))
            assertStack(1, 117, 2, true)
            "#,
        )
        .unwrap();
    }
    env.exec("RespondMailLockSendItem(2, true)").unwrap();
    attach_third_item(&env, 3);
    env.exec("assert(HasSendMailItem(3) and not GetCursorInfo())")
        .unwrap();
}

#[test]
fn a_kept_item_stays_in_the_letter() {
    for keep in ["true", "0", "''"] {
        let env = env_with_open_request();
        event_log::take(&env);
        env.exec(&format!("RespondMailLockSendItem(2, {keep})"))
            .unwrap();
        assert_eq!(event_log::take(&env), ["MAIL_UNLOCK_SEND_ITEMS"], "{keep}");
        env.exec("assert(HasSendMailItem(2)); assertStack(2, 6948, 1, true)")
            .unwrap();
    }
}

#[test]
fn a_refused_item_goes_back_to_its_bag_slot() {
    for arguments in ["2, false", "2, nil", "2", "'2', false", "2.9, false"] {
        let env = env_with_open_request();
        event_log::take(&env);
        env.exec(&format!("RespondMailLockSendItem({arguments})"))
            .unwrap();
        assert_eq!(event_log::take(&env), CANCEL_EVENTS, "{arguments}");
        env.exec(
            "assert(HasSendMailItem(1) and not HasSendMailItem(2) and not GetCursorInfo()); \
             assertStack(2, 6948, 1, false)",
        )
        .unwrap();
        // The request is closed, so a second answer changes nothing.
        env.exec("RespondMailLockSendItem(1, false)").unwrap();
        assert!(event_log::take(&env).is_empty(), "{arguments}");
        env.exec("assert(HasSendMailItem(1))").unwrap();
    }
}

#[test]
fn the_answer_uses_the_slot_of_the_caller() {
    let env = env_with_open_request();
    env.exec("RespondMailLockSendItem(1, false)").unwrap();
    env.exec("assert(not HasSendMailItem(1) and HasSendMailItem(2))")
        .unwrap();

    for slot in ["0", "3", "13", "99"] {
        let env = env_with_open_request();
        event_log::take(&env);
        env.exec(&format!("RespondMailLockSendItem({slot}, false)"))
            .unwrap();
        assert_eq!(
            event_log::take(&env),
            ["MAIL_SEND_INFO_UPDATE", "MAIL_UNLOCK_SEND_ITEMS"],
            "{slot}"
        );
        env.exec("assert(HasSendMailItem(1) and HasSendMailItem(2))")
            .unwrap();
    }
}

#[test]
fn a_slot_that_is_not_a_number_is_an_error_and_keeps_the_request() {
    let env = env_with_open_request();
    event_log::take(&env);
    env.exec(
        r#"
        for _, slot in ipairs({ "two", {}, true }) do
            local ok, message = pcall(RespondMailLockSendItem, slot, true)
            assert(not ok and message:find("Usage: RespondMailLockSendItem(slot, keepItem)", 1, true))
        end
        assert(not pcall(RespondMailLockSendItem))
        "#,
    )
    .unwrap();
    assert!(event_log::take(&env).is_empty());
    env.exec("RespondMailLockSendItem(2, true)").unwrap();
    assert_eq!(event_log::take(&env), ["MAIL_UNLOCK_SEND_ITEMS"]);
}

#[test]
fn taking_the_item_out_keeps_the_request_open() {
    for removal in [
        "ClickSendMailItemButton(2, true)",
        "ClickSendMailItemButton(2); ClearCursor()",
    ] {
        let env = env_with_open_request();
        event_log::take(&env);
        env.exec(removal).unwrap();
        let events = event_log::take(&env);
        assert!(
            !events.contains(&"MAIL_UNLOCK_SEND_ITEMS".to_owned()),
            "{removal}: {events:?}"
        );
        env.exec("assert(not HasSendMailItem(2))").unwrap();
        assert_locked_out(&attach_third_item(&env, 2));
    }
}

#[test]
fn a_reset_letter_closes_the_request_without_an_unlock_event() {
    for reset in [
        "ClearSendMail()",
        "CloseMail()",
        "SendMail('Jaina', 'Sent while the request is open', '')",
    ] {
        let env = env_with_open_request();
        env.exec("A_Admin.SetMoney(1000)").unwrap();
        event_log::take(&env);
        env.exec(reset).unwrap();
        let events = event_log::take(&env);
        assert!(
            !events.contains(&"MAIL_UNLOCK_SEND_ITEMS".to_owned()),
            "{reset}: {events:?}"
        );
        env.exec("assert(not HasSendMailItem(1) and not HasSendMailItem(2))")
            .unwrap();
        attach_third_item(&env, 1);
        env.exec("assert(HasSendMailItem(1) and not GetCursorInfo())")
            .unwrap();
    }
}

#[test]
fn a_reload_closes_the_request() {
    let mut env = env_with_open_request();
    env.exec("ReloadUI()").unwrap();
    assert!(env.service_reload(&mut None).unwrap());
    event_log::install(&env);
    env.exec("RespondMailLockSendItem(2, true)").unwrap();
    assert!(!event_log::take(&env).contains(&"MAIL_UNLOCK_SEND_ITEMS".to_owned()));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn each_mailbox_close_cancels_open_all_once() {
    for close in [CLEAR_MAIL_INTERACTION, "CloseMail()"] {
        let env = env();
        env.exec("A_Admin.OpenMailbox() C_Mail.SetOpeningAll(true)")
            .unwrap();
        event_log::install(&env);
        env.exec(close).unwrap();
        env.exec("CloseMail()").unwrap();
        assert_eq!(
            event_log::take(&env),
            [
                "SECURE_TRANSFER_CANCEL",
                "MAIL_OPEN_ALL_CANCELED",
                "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|17",
                "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|0",
            ]
        );
        assert!(!env.state().borrow().player.opening_all_mail);
    }
}

#[test]
fn only_the_letter_of_a_player_can_be_reported() {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(
        r#"
        local GM_STATIONERY = 61
        local function shows(stationery)
            A_Admin.ClearInbox()
            A_Admin.AddMail("Thrall", "Orders", "Report.", 0, {}, 30, true, stationery)
            InboxFrame.openMailID = 1
            if OpenMail_Update then OpenMail_Update() else OpenMailFrame:Update() end
            return OpenMailReportSpamButton:IsShown()
        end
        A_Admin.OpenMailbox()
        assert(shows(nil), "a player")
        assert(not shows(GM_STATIONERY), "a game master")
        assert(not CanComplainInboxItem(2), "no letter")
        "#,
    )
    .unwrap();
}
