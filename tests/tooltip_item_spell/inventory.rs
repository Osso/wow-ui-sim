#[test]
fn test_set_inventory_item_shows_tooltip() {
    let env = crate::common::env_with_tooltip_data();
    let result: String = env
        .eval(
            r#"
            A_Admin.EquipItem(1, 12640)
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            local hasItem = GameTooltip:SetInventoryItem("player", 1)
            if not hasItem then return "no_item" end
            local lines = GameTooltip:NumLines()
            if lines < 2 then return "lines=" .. tostring(lines) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "SetInventoryItem should populate tooltip: {result}"
    );
}

#[test]
fn test_set_inventory_item_empty_slot() {
    let env = crate::common::env_with_tooltip_data();
    let result: bool = env
        .eval(
            r#"
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            -- Slot 19 = tabard, empty
            return GameTooltip:SetInventoryItem("player", 19)
            "#,
        )
        .unwrap();
    assert!(!result, "Empty slot should return false");
}

#[test]
fn test_set_bag_item_populates_tooltip() {
    let env = crate::common::env_with_tooltip_data();
    let result: String = env
        .eval(
            r#"
            A_Admin.ClearBags()
            A_Admin.AddBagItem(0, 1, 6948, 1)
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            BagItemResult, BagItemRepairCost = GameTooltip:SetBagItem(0, 1)
            local tooltipLine = GameTooltip:GetLeftLine(1)
            local tooltipText = tooltipLine and tooltipLine:GetText()
            if tooltipText ~= "Hearthstone" then
                return "tooltipText=" .. tostring(tooltipText)
            end
            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(
        result, "ok",
        "SetBagItem should populate bag item tooltips: {result}"
    );
    // The stock data handler reports success; the Classic method reports a cooldown.
    let expected = cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    let (first, second): (bool, Option<f64>) =
        env.eval("return BagItemResult, BagItemRepairCost").unwrap();
    assert_eq!((first, second), (expected, None));
}

#[test]
fn test_set_inventory_item_tooltip_content() {
    let env = crate::common::env_with_tooltip_data();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        A_Admin.EquipItem(1, 12640)
        GameTooltip:SetInventoryItem("player", 1)
        "#,
    )
    .unwrap();

    let tooltip_id = {
        let state = env.state().borrow();
        state
            .widgets
            .get_id_by_name("GameTooltip")
            .expect("GameTooltip not found")
    };
    let state = env.state().borrow();
    let tooltip = state.tooltips.get(&tooltip_id).expect("No tooltip data");

    assert_eq!(tooltip.lines[0].left_text, "Lionheart Helm");
    let (red, _green, _blue) = tooltip.lines[0].left_color;
    assert!(
        red > 0.5,
        "Epic quality title should have purple/red color component"
    );
    let level = wow_ui_sim::items::get_item(12640).unwrap().item_level;
    let rows: Vec<_> = tooltip.lines[1..]
        .iter()
        .map(|line| &line.left_text)
        .collect();
    let expected = crate::common::level_and_slot_rows(level, "Head");
    // The binding stands between the level and the slot.
    assert!(expected.iter().all(|row| rows.contains(&row)), "{rows:?}");
}
