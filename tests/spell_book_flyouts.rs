//! Flyouts in the spell book. See `docs/specs/spell-book-flyouts.md`.
#![cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Retail hides the item of a member (clean room answer 712).
const HIDES_MEMBERS: bool = cfg!(feature = "client-retail");

fn run(class: u32, body: &str) {
    let env = WowLuaEnv::new().unwrap();
    let helpers = r#"
        function items(kind)
            local found = {}
            for line = 1, C_SpellBook.GetNumSpellBookSkillLines() do
                local info = C_SpellBook.GetSpellBookSkillLineInfo(line)
                for slot = info.itemIndexOffset + 1, info.itemIndexOffset + info.numSpellBookItems do
                    local item = C_SpellBook.GetSpellBookItemInfo(slot, 0)
                    if item.itemType == kind and not item.isOffSpec then
                        found[#found + 1] = { slot = slot, item = item }
                    end
                end
            end
            return found
        end
        function flyout(id)
            for _, found in ipairs(items(Enum.SpellBookItemType.Flyout)) do
                if found.item.actionID == id then return found.slot, found.item end
            end
        end
        function single(spell)
            for _, found in ipairs(items(Enum.SpellBookItemType.Spell)) do
                if found.item.actionID == spell then return found.slot end
            end
        end
    "#;
    let hides = format!("HIDES_MEMBERS = {HIDES_MEMBERS}");
    env.exec(&format!(
        "{hides} A_Admin.SetPlayerClass({class}) {helpers} {body}"
    ))
    .unwrap();
}

/// The stock book shows one Call Pet button, and its popup the five calls.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn the_calls_of_a_hunter_are_one_item() {
    run(
        3,
        r#"
        local slot, item = flyout(9)
        assert(slot, "no Call Pet")
        assert(item.name == "Call Pet" and item.subName == "" and item.iconID == 132161)
        assert(item.spellID == nil and item.isPassive == false)
        local name, _, count, known = GetFlyoutInfo(9)
        assert(name == "Call Pet" and count == 5 and known == true)
        for index, spell in ipairs({ 883, 83242, 83243, 83244, 83245 }) do
            local id, override, isKnown, text = GetFlyoutSlotInfo(9, index)
            assert(id == spell and override == spell and isKnown == true, spell)
            assert(text == C_Spell.GetSpellName(spell))
            assert((single(spell) == nil) == HIDES_MEMBERS, "single item " .. spell)
            assert(C_SpellBook.IsSpellKnown(spell, 0))
        end
        "#,
    );
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_flyout_item_is_no_spell() {
    run(
        3,
        r#"
        local slot = flyout(9)
        local kind, action, spell = C_SpellBook.GetSpellBookItemType(slot, 0)
        assert(kind == Enum.SpellBookItemType.Flyout and action == 9 and spell == nil)
        assert(C_SpellBook.GetSpellBookItemName(slot, 0) == "Call Pet")
        assert(C_SpellBook.GetSpellBookItemTexture(slot, 0) == 132161)
        assert(C_SpellBook.IsSpellBookItemPassive(slot, 0) == false)
        C_SpellBook.PickupSpellBookItem(slot, 0)
        local cursor, id = GetCursorInfo()
        assert(cursor == "flyout" and id == 9, tostring(cursor))
        PlaceAction(5)
        local placed, flyoutID = GetActionInfo(5)
        assert(placed == "flyout" and flyoutID == 9, tostring(placed))
        assert(GetActionTexture(5):find("Ability_Hunter_BeastCall", 1, true))
        "#,
    );
}

/// The search takes the first item in slot order: the flyout, or a visible member before it.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_member_is_found_in_its_flyout() {
    run(
        3,
        r#"
        local slot = flyout(9)
        local find = C_SpellBook.FindSpellBookSlotForSpell
        assert(find(83242) == slot and find(83242, false, true) == slot)
        assert(find(83242, false, false) == single(83242))
        assert(C_SpellBook.FindFlyoutSlotBySpellID(83242) == slot)
        assert(C_SpellBook.IsSpellInSpellBook(83242, 0) == true)
        A_Admin.SetPlayerLevel(20)
        slot = flyout(9)
        local _, _, count = GetFlyoutInfo(9)
        local spell, _, isKnown = GetFlyoutSlotInfo(9, count)
        assert(isKnown == false and find(spell) == slot, "a later member")
        assert(C_SpellBook.IsSpellInSpellBook(spell, 0) == false)
        "#,
    );
}

/// PTR and Forever show the members too; the stock book hides them by this query.
#[cfg(not(feature = "client-retail"))]
#[test]
fn a_shown_member_is_a_loose_one() {
    let (class, id, other) = if cfg!(feature = "client-ptr") {
        (3, 9, 185358)
    } else {
        (1, 269, 78)
    };
    run(
        class,
        &format!(
            r#"
            local isLoose = C_SpellBook.IsSpellBookItemLooseFlyoutMember
            local slot = flyout({id})
            assert(slot and isLoose(slot, 0) == false, "the flyout")
            local _, _, count = GetFlyoutInfo({id})
            local known = 0
            for index = 1, count do
                local spell, _, isKnown = GetFlyoutSlotInfo({id}, index)
                assert((single(spell) ~= nil) == isKnown, spell)
                if isKnown then
                    known = known + 1
                    assert(isLoose(single(spell), 0) == true, spell)
                end
            end
            assert(known > 0)
            assert(isLoose(single({other}), 0) == false)
            "#
        ),
    );
}

/// The popup casts by ID.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_member_is_cast_by_id_and_by_name() {
    run(
        8,
        r#"
        local sent = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UNIT_SPELLCAST_SENT")
        frame:SetScript("OnEvent", function(_, _, _, _, _, spell) sent[#sent + 1] = spell end)
        CastSpellByID(3561)
        SpellStopCasting()
        CastSpellByName(C_Spell.GetSpellName(3561))
        assert(#sent == 2 and sent[1] == 3561 and sent[2] == 3561, table.concat(sent, ","))
        "#,
    );
}

/// Teleport and Portal exist for both sides; the book has those of the player's side.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_mage_has_the_flyouts_of_his_side() {
    run(
        8,
        r#"
        assert(UnitFactionGroup("player") == "Alliance")
        assert(flyout(8) and flyout(12), "Alliance")
        assert(not flyout(1) and not flyout(11), "Horde")
        assert(select(4, GetFlyoutInfo(8)) == true and select(4, GetFlyoutInfo(1)) == false)
        assert((single(3561) == nil) == HIDES_MEMBERS, "Stormwind")
        "#,
    );
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_member_of_a_higher_level_keeps_its_future_item() {
    run(
        3,
        r#"
        A_Admin.SetPlayerLevel(20)
        local future = {}
        for _, found in ipairs(items(Enum.SpellBookItemType.FutureSpell)) do
            future[found.item.actionID] = true
        end
        local _, _, count = GetFlyoutInfo(9)
        local known = 0
        for index = 1, count do
            local spell, _, isKnown = GetFlyoutSlotInfo(9, index)
            assert(isKnown ~= (future[spell] or false), spell)
            known = known + (isKnown and 1 or 0)
        end
        assert(known > 0 and known < count, known)
        assert(flyout(9))
        "#,
    );
}
