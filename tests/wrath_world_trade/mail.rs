use super::{bag_count, open_env, run};

#[test]
fn inbox_mail_opens_and_gives_money_and_items() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.ClearBags()
        A_Admin.ClearInbox()
        A_Admin.SetMoney(0)
        A_Admin.AddMail("Thrall", "Orders", "Report to Orgrimmar.", 5000, { { item_id = 159, count = 5 } })
        A_Admin.OpenMailbox()
        assert(MailFrame:IsVisible(), "mail window")
        assert(MailItem1Sender:GetText() == "Thrall", MailItem1Sender:GetText())
        assert(MailItem1Subject:GetText() == "Orders", MailItem1Subject:GetText())
        MailItem1Button:Click()
        assert(OpenMailFrame:IsVisible(), "open mail window")
        assert(OpenMailSubject:GetText() == "Orders", OpenMailSubject:GetText())
        "#,
    );
    run(
        &env,
        r#"
        OpenMailMoneyButton:Click()
        assert(GetMoney() == 5000, GetMoney())
        OpenMailAttachmentButton1:Click()
        "#,
    );
    assert_eq!(bag_count(&env, 159), 5, "attachment");
}

#[test]
fn sent_mail_takes_postage_and_clears_the_form() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.ClearInbox()
        A_Admin.SetMoney(10000)
        A_Admin.OpenMailbox()
        MailFrameTab2:Click()
        SendMailNameEditBox:SetText("Jaina")
        SendMailSubjectEditBox:SetText("Supplies")
        "#,
    );
    // `OnTextChanged` enables the button on the next frame.
    env.fire_on_update(0.05).expect("next frame");
    run(
        &env,
        r#"
        assert(SendMailMailButton:IsEnabled() == 1, "send button disabled")
        SendMailMailButton:Click()
        assert(GetMoney() == 10000 - 30, GetMoney())
        assert(SendMailSubjectEditBox:GetText() == "", "MAIL_SEND_SUCCESS did not reset the form")
        "#,
    );
}

// Replaces the Wrath runs of the three `tests/test_mail.rs` cases.
#[test]
fn inbox_globals_use_the_wrath_return_order() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.ClearInbox()
        A_Admin.AddMail("Thrall", "Orders", "Report.", 0, { { item_id = 159, count = 5 } })
        local _, _, sender, subject, money, cod, _, items, read = GetInboxHeaderInfo(1)
        assert(sender == "Thrall" and subject == "Orders" and money == 0 and cod == 0)
        assert(items == 1 and read == nil)
        local name, _, count = GetInboxItem(1, 1)
        assert(name == "Refreshing Spring Water" and count == 5)
        local body, _, takeable = GetInboxText(1)
        assert(body == "Report." and takeable == 1)
        assert(select(9, GetInboxHeaderInfo(1)) == 1, "read mail")
        "#,
    );
}
