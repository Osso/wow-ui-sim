//! `GameTooltip:GetItem` on Mists, Era, Anniversary and Wrath: the name and the link of the
//! item that the tooltip shows. See `docs/specs/classic-item-tooltips.md`.
#![cfg(any(classic_client_api, feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const ENCHANTED_HEARTHSTONE: &str = "|cffffffff|Hitem:6948:2504::::::|h[Hearthstone]|h|r";

const FIXTURE: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 6948, 1)
    A_Admin.EquipItem(1, 12640)
    Tip = GameTooltip
    function AssertItem(id, what)
        local name, link = Tip:GetItem()
        assert(name and name == GetItemInfo(id), what .. ": " .. tostring(name))
        assert(link:find("|Hitem:" .. id .. ":", 1, true), what .. ": " .. tostring(link))
        assert(link:find("[" .. name .. "]", 1, true), what .. ": " .. link)
    end
    function AssertNoItem(what)
        local name, link = Tip:GetItem()
        assert(name == nil and link == nil, what .. ": " .. tostring(link))
    end
    Tip:SetOwner(UIParent, "ANCHOR_NONE")
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(FIXTURE).expect("fixture");
    env
}

#[test]
fn each_item_setter_gives_the_name_and_the_link() {
    env()
        .exec(
            r#"
            AssertNoItem("empty")
            Tip:SetBagItem(0, 1)
            AssertItem(6948, "bag")
            Tip:SetInventoryItem("player", 1)
            AssertItem(12640, "worn")
            assert(select(2, Tip:GetItem()) == GetInventoryItemLink("player", 1))
            Tip:SetHyperlink("item:6948:0:0:0")
            AssertItem(6948, "bare link")
            local link = select(2, GetItemInfo(12640))
            Tip:SetHyperlink(link)
            assert(select(2, Tip:GetItem()) == link)
            "#,
        )
        .unwrap();
}

#[test]
fn a_carried_item_keeps_its_own_link() {
    let env = env();
    env.state()
        .borrow_mut()
        .bag_items
        .get_mut(&(0, 1))
        .expect("bag item")
        .hyperlink = Some(ENCHANTED_HEARTHSTONE.into());
    let link: String = env
        .eval("local tip = Tip; tip:SetBagItem(0, 1); return (select(2, tip:GetItem()))")
        .unwrap();
    assert_eq!(link, ENCHANTED_HEARTHSTONE);
}

#[test]
fn other_content_and_hide_leave_no_item() {
    env()
        .exec(
            r#"
            local function after(what, change)
                Tip:SetOwner(UIParent, "ANCHOR_NONE")
                Tip:SetBagItem(0, 1)
                AssertItem(6948, what)
                change()
                AssertNoItem(what)
            end
            after("spell", function() Tip:SetHyperlink("spell:8690") end)
            after("unit", function() Tip:SetUnit("player") end)
            after("text", function() Tip:SetText("Text") end)
            after("clear", function() Tip:ClearLines() end)
            after("owner", function() Tip:SetOwner(UIParent, "ANCHOR_NONE") end)
            after("hide", function() Tip:Hide() end)
            "#,
        )
        .unwrap();
}

#[test]
fn the_item_script_already_sees_the_new_item() {
    env()
        .exec(
            r#"
            local seen = {}
            Tip:SetScript("OnTooltipSetItem", function(self)
                seen[#seen + 1] = (self:GetItem())
            end)
            Tip:SetBagItem(0, 1)
            Tip:SetHyperlink("item:12640")
            assert(#seen == 2, #seen)
            assert(seen[1] == GetItemInfo(6948) and seen[2] == GetItemInfo(12640), seen[2])
            "#,
        )
        .unwrap();
}

#[cfg(classic_client_api)]
#[test]
fn only_the_worn_item_that_the_setter_named_is_equipped() {
    env()
        .exec(
            r#"
            assert(not Tip:IsEquippedItem())
            Tip:SetInventoryItem("player", 1)
            assert(Tip:IsEquippedItem() == true)
            A_Admin.UnequipItem(1)
            assert(Tip:IsEquippedItem() == false, "the item is not worn now")
            A_Admin.EquipItem(1, 12640)
            Tip:SetOwner(UIParent, "ANCHOR_NONE") -- the link of the shown item hides the tooltip
            Tip:SetHyperlink(GetInventoryItemLink("player", 1))
            assert(select(2, Tip:GetItem()) == GetInventoryItemLink("player", 1))
            assert(Tip:IsEquippedItem() == false, "a link names no worn item")
            Tip:SetBagItem(0, 1)
            assert(Tip:IsEquippedItem() == false, "bag")
            "#,
        )
        .unwrap();
}

#[cfg(feature = "client-wrath")]
#[test]
fn the_compare_method_is_on_tooltips_only_and_takes_two_indexes() {
    env()
        .exec(
            r#"
            Tip:SetInventoryItem("player", 1)
            local _, link = Tip:GetItem()
            local other = CreateFrame("GameTooltip", "CompareTip", UIParent)
            other:SetOwner(UIParent, "ANCHOR_NONE")
            assert(other:SetHyperlinkCompareItem(link, 1, 1, Tip) == true)
            assert(other:GetItem() == GetItemInfo(12640))
            assert(other:SetHyperlinkCompareItem(link, 2, 1, Tip) == false)
            assert(other:SetHyperlinkCompareItem(link, 3, 1, Tip) == false)
            assert(other:GetItem() == GetItemInfo(12640), "false keeps the content")
            AssertItem(12640, "after the compare call")
            assert(CreateFrame("Frame").SetHyperlinkCompareItem == nil)
            "#,
        )
        .expect("compare method");
}
