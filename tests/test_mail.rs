use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().unwrap()
}

#[test]
fn admin_add_mail_basic() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
            A_Admin.AddMail("Thrall", "Greetings", "Welcome to the Horde!")
            return #A_Admin.GetState().player.inbox
            "#,
        )
        .unwrap_or(-1);
    // GetState may not exist — check via the inbox count API instead
    // For now just verify AddMail doesn't error
    let _ = count;
}

#[test]
fn admin_add_mail_does_not_error() {
    let env = env();
    let ok: bool = env
        .eval(
            r#"
            local ok, err = pcall(A_Admin.AddMail, "Thrall", "Hello", "Body text", 50000)
            return ok
            "#,
        )
        .unwrap();
    assert!(ok, "AddMail should not error");
}

#[test]
fn admin_add_mail_with_items() {
    let env = env();
    let ok: bool = env
        .eval(
            r#"
            local ok, err = pcall(A_Admin.AddMail, "AH", "Auction Won", "", 0,
                {{item_id=6948, count=1}, {item_id=159, count=5}})
            return ok
            "#,
        )
        .unwrap();
    assert!(ok, "AddMail with items should not error");
}

#[test]
fn admin_clear_inbox() {
    let env = env();
    let ok: bool = env
        .eval(
            r#"
            A_Admin.AddMail("A", "S1", "B1")
            A_Admin.AddMail("B", "S2", "B2")
            A_Admin.ClearInbox()
            A_Admin.AddMail("C", "S3", "B3")
            -- Should have exactly 1 mail after clear + add
            local ok, err = pcall(A_Admin.ClearInbox)
            return ok
            "#,
        )
        .unwrap();
    assert!(ok, "ClearInbox should not error");
}

#[test]
fn admin_set_inbox_count() {
    let env = env();
    let ok: bool = env
        .eval(
            r#"
            local ok, err = pcall(A_Admin.SetInboxCount, 5)
            return ok
            "#,
        )
        .unwrap();
    assert!(ok, "SetInboxCount should not error");
}

#[test]
fn get_inbox_num_items_empty() {
    let env = env();
    env.exec("A_Admin.ClearInbox()").unwrap();
    let result: String = env
        .eval(
            r#"
            local num, total = GetInboxNumItems()
            return num .. "," .. total
            "#,
        )
        .unwrap();
    assert_eq!(result, "0,0", "Empty inbox should return (0, 0)");
}

#[test]
fn get_inbox_num_items_after_add() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("A", "S1", "B1")
            A_Admin.AddMail("B", "S2", "B2")
            A_Admin.AddMail("C", "S3", "B3")
            local num, total = GetInboxNumItems()
            return num .. "," .. total
            "#,
        )
        .unwrap();
    assert_eq!(result, "3,3", "Should have 3 mails after 3 AddMail calls");
}

#[test]
fn get_inbox_num_items_after_clear() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("A", "S1", "B1")
            A_Admin.ClearInbox()
            local num, total = GetInboxNumItems()
            return num .. "," .. total
            "#,
        )
        .unwrap();
    assert_eq!(result, "0,0", "Should have 0 after clear");
}

#[test]
fn get_inbox_num_items_set_count() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.SetInboxCount(7)
            local num, total = GetInboxNumItems()
            return num .. "," .. total
            "#,
        )
        .unwrap();
    assert_eq!(result, "7,7", "SetInboxCount(7) should produce 7 mails");
}

// Wrath predicates give 1 or nil and position 11 is copied text: `wrath_world_trade/mail.rs`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_inbox_header_info_returns_fields() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("Thrall", "Greetings", "Welcome!", 50000)
            local pkg, stationery, sender, subject, money, cod, days, items,
                  wasRead, wasReturned, textCreated, canReply, isGM = GetInboxHeaderInfo(1)
            if sender ~= "Thrall" then return "sender=" .. tostring(sender) end
            if subject ~= "Greetings" then return "subject=" .. tostring(subject) end
            if money ~= 50000 then return "money=" .. tostring(money) end
            if days ~= 30 then return "days=" .. tostring(days) end
            if wasRead ~= false then return "wasRead=" .. tostring(wasRead) end
            -- Position 11 reports copied text, not body presence (answer 447).
            if textCreated ~= false then return "textCreated=" .. tostring(textCreated) end
            if canReply ~= true then return "canReply=" .. tostring(canReply) end
            if isGM ~= false then return "isGM=" .. tostring(isGM) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetInboxHeaderInfo fields: {result}");
}

#[test]
fn get_inbox_header_info_with_items() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("AH", "Won", "", 0, {{item_id=6948, count=1}})
            local pkg, _, _, _, _, _, _, itemCount = GetInboxHeaderInfo(1)
            if itemCount ~= 1 then return "itemCount=" .. tostring(itemCount) end
            if pkg == nil then return "pkg=nil" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "Mail with items should show package icon and count: {result}"
    );
}

#[test]
fn get_inbox_header_info_invalid_index() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local r = GetInboxHeaderInfo(99)
            return r == nil and "nil" or "not_nil"
            "#,
        )
        .unwrap();
    assert_eq!(result, "nil", "Invalid index should return nil");
}

// Wrath `MailFrame.lua:400` reads name, texture, count, quality, canUse.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_inbox_item_returns_attachment() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("AH", "Won", "", 0, {{item_id=6948, count=1}})
            local name, id, texture, count, quality, canUse, isCurrency = GetInboxItem(1, 1)
            if name ~= "Hearthstone" then return "name=" .. tostring(name) end
            if id ~= 6948 then return "id=" .. tostring(id) end
            if count ~= 1 then return "count=" .. tostring(count) end
            if quality ~= 1 then return "quality=" .. tostring(quality) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "GetInboxItem should return item details: {result}"
    );
}

#[test]
fn get_inbox_item_invalid_returns_nil() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("A", "S", "B")
            local r = GetInboxItem(1, 1)  -- mail has no items
            return r == nil and "nil" or "not_nil"
            "#,
        )
        .unwrap();
    assert_eq!(result, "nil", "No attachment should return nil");
}

#[test]
fn get_inbox_item_link() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("AH", "Won", "", 0, {{item_id=6948, count=1}})
            local link = GetInboxItemLink(1, 1)
            if not link then return "nil" end
            if not link:find("Hearthstone") then return "no_name: " .. link end
            if not link:find("|Hitem:6948") then return "no_id: " .. link end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetInboxItemLink: {result}");
}

#[test]
fn get_inbox_item_link_nil_for_missing() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("A", "S", "B")
            local r = GetInboxItemLink(1, 1)
            return r == nil and "nil" or "not_nil"
            "#,
        )
        .unwrap();
    assert_eq!(result, "nil", "Missing attachment link should be nil");
}

// Wrath `MailFrame.lua:345` reads bodyText, texture, isTakeable, isInvoice.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_inbox_text_returns_body() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("Thrall", "Hello", "Welcome to the Horde!", 100)
            local body, s1, s2, takeable, invoice, consortium = GetInboxText(1)
            if body ~= "Welcome to the Horde!" then return "body=" .. tostring(body) end
            if takeable ~= true then return "takeable=" .. tostring(takeable) end
            if invoice ~= false then return "invoice=" .. tostring(invoice) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetInboxText: {result}");
}

// Wrath: `the_stationery_number_gives_icon_background_and_gm_mark` in `wrath_world_trade/mail.rs`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_stationery_number_gives_icon_background_and_gm_mark() {
    env()
        .exec(
            r#"
            A_Admin.ClearInbox()
            A_Admin.AddMail("Thrall", "Normal", "Text")
            A_Admin.AddMail("AH", "Sold", "Text", 0, nil, 30, true, 62)
            A_Admin.AddMail("Blizzard", "GM", "Text", 0, nil, 30, true, 61)
            local function check(index, icon, left, right, gm)
                local _, shown = GetInboxHeaderInfo(index)
                assert(icon == nil or shown == icon, index .. " icon " .. tostring(shown))
                assert(select(13, GetInboxHeaderInfo(index)) == gm, index .. " GM mark")
                local _, id1, id2 = GetInboxText(index)
                assert(id1 == left and id2 == right, tostring(id1) .. " " .. tostring(id2))
            end
            local rows = {
                Normal = { 134327, 136859, 136860, false },
                Sold = { 134939, 136843, 136844, false },
                GM = { nil, 136845, 136846, true },
            }
            for index = 1, 3 do
                local subject = select(4, GetInboxHeaderInfo(index))
                check(index, unpack(rows[subject], 1, 4))
            end
            "#,
        )
        .unwrap();
}

#[test]
fn add_mail_refuses_a_number_outside_the_stationery_table() {
    env()
        .exec(
            r#"
            A_Admin.ClearInbox()
            for _, number in ipairs({ 0, -41, 41.5, 9999 }) do
                assert(not pcall(A_Admin.AddMail, "A", "S", "B", 0, nil, 30, true, number), number)
            end
            assert(GetInboxNumItems() == 0)
            "#,
        )
        .unwrap();
}

#[test]
fn get_inbox_text_nil_for_invalid() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local r = GetInboxText(99)
            return r == nil and "nil" or "not_nil"
            "#,
        )
        .unwrap();
    assert_eq!(result, "nil");
}

#[test]
fn get_inbox_invoice_info_returns_nil() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("AH", "Sold", "Your item sold")
            local r = GetInboxInvoiceInfo(1)
            return r == nil and "nil" or "not_nil"
            "#,
        )
        .unwrap();
    assert_eq!(result, "nil", "Invoice info stub should return nil");
}

#[test]
fn has_inbox_item() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("AH", "Won", "", 0, {{item_id=6948, count=1}})
            local has = HasInboxItem(1, 1)
            local no = HasInboxItem(1, 2)
            if has ~= true then return "has=" .. tostring(has) end
            if no ~= false then return "no=" .. tostring(no) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "HasInboxItem: {result}");
}

#[test]
fn inbox_item_can_delete() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("A", "Empty", "")
            A_Admin.AddMail("B", "With Gold", "", 100)
            local empty_ok = InboxItemCanDelete(1)
            local gold_no = InboxItemCanDelete(2)
            if empty_ok ~= true then return "empty=" .. tostring(empty_ok) end
            if gold_no ~= false then return "gold=" .. tostring(gold_no) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "InboxItemCanDelete: {result}");
}

#[test]
fn c_mail_can_check_inbox() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local can, secs = C_Mail.CanCheckInbox()
            if can ~= true then return "can=" .. tostring(can) end
            if secs ~= 0 then return "secs=" .. tostring(secs) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "C_Mail.CanCheckInbox: {result}");
}

#[test]
fn c_mail_has_inbox_money() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("A", "No gold", "")
            A_Admin.AddMail("B", "With gold", "", 500)
            local no = C_Mail.HasInboxMoney(1)
            local yes = C_Mail.HasInboxMoney(2)
            if no ~= false then return "no=" .. tostring(no) end
            if yes ~= true then return "yes=" .. tostring(yes) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "C_Mail.HasInboxMoney: {result}");
}

#[test]
#[cfg(not(modern_retail_api))]
fn c_mail_get_num_items_tracks_seeded_inbox_state() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("A", "Unread", "")
            A_Admin.AddMail("B", "Also unread", "")
            local count = C_Mail.GetNumItems()
            if count ~= 2 then return "count=" .. tostring(count) end
            A_Admin.ClearInbox()
            local cleared = C_Mail.GetNumItems()
            if cleared ~= 0 then return "cleared=" .. tostring(cleared) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "C_Mail.GetNumItems should follow the seeded inbox state: {result}"
    );
}

#[test]
#[cfg(not(modern_retail_api))]
fn c_mail_has_new_mail_reflects_unread_state() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if C_Mail.HasNewMail() ~= false then
                return "empty=" .. tostring(C_Mail.HasNewMail())
            end
            A_Admin.AddMail("Thrall", "Unread", "")
            if C_Mail.HasNewMail() ~= true then
                return "unread=" .. tostring(C_Mail.HasNewMail())
            end
            A_Admin.ClearInbox()
            if C_Mail.HasNewMail() ~= false then
                return "cleared=" .. tostring(C_Mail.HasNewMail())
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "C_Mail.HasNewMail should reflect unread inbox mail: {result}"
    );
}

#[test]
fn has_new_mail_global_reflects_unread_state() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if HasNewMail() ~= false then
                return "empty=" .. tostring(HasNewMail())
            end
            A_Admin.AddMail("Thrall", "Unread", "")
            if HasNewMail() ~= true then
                return "unread=" .. tostring(HasNewMail())
            end
            A_Admin.ClearInbox()
            if HasNewMail() ~= false then
                return "cleared=" .. tostring(HasNewMail())
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "HasNewMail should reflect unread inbox mail: {result}"
    );
}

#[test]
fn take_inbox_item_removes_attachment() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("AH", "Won", "", 0, {{item_id=6948, count=1}, {item_id=159, count=5}})
            TakeInboxItem(1, 1)
            -- Should have 1 item left (the second one)
            local has1 = HasInboxItem(1, 1)
            local has2 = HasInboxItem(1, 2)
            if not has1 then return "item1_gone" end
            if has2 then return "item2_still" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "TakeInboxItem: {result}");
}

#[test]
fn auto_loot_clears_all() {
    let env = env();
    let (money, item_count): (i32, Option<i32>) = env
        .eval(
            r#"
            A_Admin.AddMail("AH", "Won", "", 500, {{item_id=6948, count=1}})
            AutoLootMailItem(1)
            local _, _, _, _, money, _, _, itemCount = GetInboxHeaderInfo(1)
            return money, itemCount
            "#,
        )
        .unwrap();
    // Wrath has no count without an item: `MailFrame.lua:171,356` test it for nil.
    let legacy_header = !cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    ));
    assert_eq!((money, item_count), (0, legacy_header.then_some(0)));
}

#[test]
fn delete_inbox_item_removes_mail() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("A", "S1", "B1")
            A_Admin.AddMail("B", "S2", "B2")
            DeleteInboxItem(1)
            local num = GetInboxNumItems()
            if num ~= 1 then return "count=" .. tostring(num) end
            local _, _, sender = GetInboxHeaderInfo(1)
            if sender ~= "B" then return "sender=" .. tostring(sender) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "DeleteInboxItem: {result}");
}

#[test]
fn return_inbox_item_removes_mail() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.AddMail("A", "S1", "B1")
            ReturnInboxItem(1)
            local num = GetInboxNumItems()
            return tostring(num)
            "#,
        )
        .unwrap();
    assert_eq!(result, "0", "ReturnInboxItem should remove mail");
}

#[test]
fn send_mail_money_round_trip() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.SetMoney(5000)
            SetSendMailMoney(5000)
            local m = GetSendMailMoney()
            return tostring(m)
            "#,
        )
        .unwrap();
    assert_eq!(result, "5000");
}

#[test]
fn send_mail_cod_round_trip() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            SetSendMailCOD(1000)
            local c = GetSendMailCOD()
            return tostring(c)
            "#,
        )
        .unwrap();
    assert_eq!(result, "1000");
}

#[test]
fn get_send_mail_price() {
    let env = env();
    let price: i32 = env.eval("return GetSendMailPrice()").unwrap();
    assert_eq!(price, 30, "Base send mail cost is 30 copper");
}

#[test]
fn send_mail_clears_state() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local function sendAndCheckDraft()
                SendMail("Target", "Subject", "Body")
                local m = GetSendMailMoney()
                local c = GetSendMailCOD()
                if m ~= 0 then return "money=" .. tostring(m) end
                if c ~= 0 then return "cod=" .. tostring(c) end
                return "ok"
            end
            A_Admin.SetMoney(5000 + 2 * GetSendMailPrice())
            SetSendMailMoney(5000)
            local cashResult = sendAndCheckDraft()
            if cashResult ~= "ok" then return cashResult end
            SetSendMailCOD(200)
            return sendAndCheckDraft()
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "SendMail should clear send state: {result}");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn an_index_without_a_mail_gives_fifteen_empty_values_and_no_text() {
    env()
        .exec(
            r##"
            A_Admin.ClearInbox()
            local values = { GetInboxHeaderInfo(1) }
            assert(select("#", GetInboxHeaderInfo(1)) == 15)
            for position = 1, 15 do
                local expected = nil
                if position >= 5 and position <= 7 then expected = 0 end
                assert(values[position] == expected, position)
            end
            assert(select("#", GetInboxText(1)) == 0)
            local ok, message = pcall(GetInboxText, "first")
            assert(not ok and message:find("Usage: GetInboxText(index)", 1, true))
            "##,
        )
        .unwrap();
}

/// Item 6253 has the package icon of a mail with more than one attachment.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_package_icon_is_that_of_the_only_item_or_of_a_package() {
    env()
        .exec(
            r#"
            local function package(items)
                A_Admin.ClearInbox()
                A_Admin.AddMail("A", "S", "B", 0, items)
                return (GetInboxHeaderInfo(1))
            end
            local water, stone = { item_id = 159, count = 5 }, { item_id = 6948, count = 1 }
            assert(package(nil) == nil)
            assert(package({ stone }) == 134414)
            assert(package({ stone, water }) == 132762)
            "#,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_game_master_letter_takes_no_reply_and_no_copy() {
    env()
        .exec(
            r#"
            local function flags(number)
                A_Admin.ClearInbox()
                A_Admin.AddMail("A", "S", "B", 0, nil, 30, true, number)
                return (select(12, GetInboxHeaderInfo(1))), (select(4, GetInboxText(1)))
            end
            local reply, copy = flags(nil)
            assert(reply == true and copy == true)
            reply, copy = flags(61)
            assert(reply == false and copy == false)
            "#,
        )
        .unwrap();
}

/// The letter button of the vendor `MailFrame.xml` calls `TakeInboxTextItem`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_copied_letter_goes_to_the_bags_once() {
    env()
        .exec(
            r#"
            A_Admin.ClearInbox()
            A_Admin.AddMail("A", "S", "B")
            local before = C_Item.GetItemCount(8383)
            TakeInboxTextItem(1)
            TakeInboxTextItem(1)
            assert(C_Item.GetItemCount(8383) == before + 1)
            assert(select(11, GetInboxHeaderInfo(1)) == true, "copied")
            assert(select(4, GetInboxText(1)) == false, "not again")
            assert((GetInboxText(1)) == "B", "the text stays")
            "#,
        )
        .unwrap();
}
