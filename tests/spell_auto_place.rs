//! A newly learned spell goes to the action bars. See `docs/specs/spell-auto-place.md`.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// The mage spells 133, 116 and 122 are unknown to the default paladin.
const HELPERS: &str = r#"
    function spellAt(slot) return (select(2, GetActionInfo(slot))) end
    function clearPageOne()
        for slot = 1, 12 do
            PickupAction(slot)
            ClearCursor()
        end
    end
    function fillPageOne()
        for slot = 1, 12 do A_Admin.SetActionSlot(slot, 853) end
    end
    function record()
        pushed, changed = {}, {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("SPELL_PUSHED_TO_ACTIONBAR")
        frame:RegisterEvent("ACTIONBAR_SLOT_CHANGED")
        frame:SetScript("OnEvent", function(_, event, ...)
            if event == "SPELL_PUSHED_TO_ACTIONBAR" then
                table.insert(pushed, table.concat({...}, ","))
            else
                table.insert(changed, (...))
            end
        end)
    end
    function finishIntro(spell, slot)
        if C_SpellBook and C_SpellBook.SetBarSlotFromIntro then
            C_SpellBook.SetBarSlotFromIntro(spell, slot)
        else
            SetBarSlotFromIntro(slot)
        end
    end
    function expect(list, text)
        local found = table.concat(list, " ")
        assert(found == text, "expected '" .. text .. "', got '" .. found .. "'")
    end
"#;

fn run(code: &str) {
    let env = WowLuaEnv::new().expect("environment");
    // The default is `0` on Era and Anniversary.
    env.set_native_cvar("AutoPushSpellToActionBar", "1")
        .expect("spell placement is on");
    env.exec(HELPERS).expect("helpers");
    env.exec(code).expect("auto-place assertions");
}

#[test]
fn a_spell_waits_for_the_intro_in_the_first_empty_slot() {
    run(r#"
        clearPageOne()
        A_Admin.SetActionSlot(1, 853)
        record()
        A_Admin.LearnSpell(133)
        A_Admin.LearnSpell(116)
        expect(pushed, "133,2,2 116,3,3")
        expect(changed, "")
        assert(spellAt(2) == nil and spellAt(3) == nil)

        finishIntro(116, 3)
        expect(changed, "3")
        assert(spellAt(2) == nil and spellAt(3) == 116)
        finishIntro(133, 2)
        expect(changed, "3 2")
        assert(spellAt(2) == 133)
    "#);
}

#[test]
fn a_slot_is_written_from_the_queue_only_once() {
    run(r#"
        clearPageOne()
        A_Admin.LearnSpell(133)
        finishIntro(133, 1)
        PickupAction(1)
        ClearCursor()
        record()
        finishIntro(133, 1)
        finishIntro(133, 5)
        expect(changed, "")
        assert(spellAt(1) == nil and spellAt(5) == nil)
    "#);
}

#[test]
fn a_full_first_page_sends_the_spell_to_the_bottom_left_bar() {
    run(r#"
        fillPageOne()
        record()
        A_Admin.LearnSpell(133)
        expect(pushed, "133,61,1")
        assert(spellAt(61) == nil)
        finishIntro(133, 61)
        assert(spellAt(61) == 133)
    "#);
}

/// The queue belongs to the shown page.
#[test]
fn a_page_that_is_not_shown_gets_the_spell_at_once() {
    run(r#"
        clearPageOne()
        local turnTo = C_ActionBar.SetActionBarPage or ChangeActionBarPage
        turnTo(2)
        record()
        A_Admin.LearnSpell(133)
        expect(pushed, "133,1,1")
        expect(changed, "1")
        assert(spellAt(1) == 133)
    "#);
}

/// Rising Sun Kick has the three stance pages of the monk in its mask.
#[cfg(feature = "client-mists")]
#[test]
fn a_page_mask_places_the_spell_on_each_of_its_pages() {
    run(r#"
        clearPageOne()
        record()
        A_Admin.LearnSpell(107428)
        expect(pushed, "107428,73,1 107428,85,1 107428,97,1")
        table.sort(changed)
        expect(changed, "73 85 97")
        assert(spellAt(1) == nil)
        for _, slot in ipairs({ 73, 85, 97 }) do assert(spellAt(slot) == 107428) end
    "#);
}

/// Blacksmithing, Defensive Stance, a second rank and the mount Brown Horse are not placeable.
/// On Era the mount is an item.
#[test]
fn some_spells_stay_off_the_bars() {
    let mount = if cfg!(vanilla_client_api) {
        "nil"
    } else {
        "458"
    };
    run(&r#"
        clearPageOne()
        A_Admin.SetActionSlot(40, 116)
        record()
        for _, spell in ipairs({ 2018, 71, 143 }) do A_Admin.LearnSpell(spell) end
        if MOUNT then A_Admin.LearnSpell(MOUNT) end
        A_Admin.LearnSpell(116) -- already on a bar
        expect(pushed, "")

        C_CVar.SetCVar("AutoPushSpellToActionBar", "0")
        A_Admin.LearnSpell(133)
        expect(pushed, "")
        C_CVar.SetCVar("AutoPushSpellToActionBar", "1")
        A_Admin.LearnSpell(133) -- known
        expect(pushed, "")
        A_Admin.LearnSpell(122)
        expect(pushed, "122,1,1")
    "#
    .replace("MOUNT", mount));
}

/// Warband Map to Everywhere All At Once (431280) and Warband Bank Distance Inhibitor (460905)
/// belong to the flyout 235.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_warband_spell_is_placed_as_its_flyout_only_once() {
    run(r#"
        A_Admin.SetSpellFlyouts({ {
            flyoutID = 235, name = "Warbands", description = "", isKnown = true,
            slots = {
                { spellID = 460905, overrideSpellID = 460905, isKnown = true },
                { spellID = 431280, overrideSpellID = 431280, isKnown = true },
            },
        } })
        clearPageOne()
        A_Admin.SetActionSlot(1, 853)
        record()
        local onFlyout = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("SPELL_PUSHED_TO_FLYOUT_ON_ACTIONBAR")
        frame:SetScript("OnEvent", function(_, _, ...)
            table.insert(onFlyout, table.concat({...}, ","))
        end)

        A_Admin.LearnSpell(431280)
        expect(pushed, "431280,2,2")
        finishIntro(431280, 2)
        expect(changed, "2")
        local kind, id = GetActionInfo(2)
        assert(kind == "flyout" and id == 235, tostring(kind) .. " " .. tostring(id))
        expect(onFlyout, "")

        C_CVar.SetCVar("AutoPushSpellToActionBar", "0") -- does not stop the event of a flyout
        A_Admin.LearnSpell(460905)
        expect(pushed, "431280,2,2")
        expect(onFlyout, "460905,2,2")
    "#);
}

/// Delver's Dirigible (mount 2144, spell 446052) asks for a slot, also with the setting off.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_new_mount_with_the_push_flag_is_placed() {
    let env = WowLuaEnv::new().expect("environment");
    {
        let mut sim = env.state().borrow_mut();
        let mut dirigible = sim.world.mounts[0].clone();
        (dirigible.mount_id, dirigible.spell_id) = (2144, 446052);
        dirigible.is_collected = false;
        sim.world.mounts.push(dirigible);
    }
    env.exec(HELPERS).expect("helpers");
    env.exec(
        r#"
        C_CVar.SetCVar("AutoPushSpellToActionBar", "0")
        clearPageOne()
        A_Admin.SetMountCollected(6, false)
        record()
        A_Admin.SetMountCollected(6, true)
        expect(pushed, "")
        A_Admin.SetMountCollected(2144, true)
        expect(pushed, "446052,1,1")
        finishIntro(446052, 1)
        expect(changed, "1")
        A_Admin.SetMountCollected(2144, true) -- not new
        A_Admin.SetMountCollected(2144, false)
        A_Admin.SetMountCollected(2144, true) -- on a bar
        expect(pushed, "446052,1,1")
        "#,
    )
    .expect("mount placement");
}

/// The talent Frostfire Bolt (431044) replaces Frostbolt (116).
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_talent_spell_is_not_placed_beside_the_spell_that_it_replaces() {
    run(r#"
        clearPageOne()
        A_Admin.SetActionSlot(40, 116)
        record()
        A_Admin.LearnSpell(431044)
        expect(pushed, "")
    "#);
    run(r#"
        clearPageOne()
        record()
        A_Admin.LearnSpell(431044)
        expect(pushed, "431044,1,1")
    "#);
}

/// The Retail paladin knows Hammer of Justice from the class catalogue.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_catalogue_spell_is_not_new() {
    run(r#"
        clearPageOne()
        assert(C_SpellBook.IsSpellKnown(853))
        record()
        A_Admin.LearnSpell(853)
        expect(pushed, "")
    "#);
}

#[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
#[test]
fn set_bar_slot_from_intro_needs_a_number() {
    run(r#"
        for _, argument in ipairs({ "none", true, {} }) do
            local ok, message = pcall(SetBarSlotFromIntro, argument)
            assert(not ok and message:find("Usage: SetBarSlotFromIntro(slot)", 1, true), message)
        end
        assert(not pcall(SetBarSlotFromIntro))
        SetBarSlotFromIntro("2")
    "#);
}

/// The stock UI names the spell and the slot; the slot can differ from the queued one.
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
#[test]
fn the_intro_writes_the_spell_to_the_given_slot() {
    run(r#"
        clearPageOne()
        A_Admin.LearnSpell(133)
        A_Admin.LearnSpell(116)
        C_SpellBook.AbortSpellIntro(116)
        record()
        finishIntro(116, 4)
        finishIntro(133, 7)
        finishIntro(133, 8)
        expect(changed, "7")
        assert(spellAt(7) == 133 and not (spellAt(1) or spellAt(4) or spellAt(8)))
    "#);
}

/// Heroic Strike belongs to the pages of the three stances, Overpower to Battle Stance.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_forever_spell_goes_to_the_pages_of_its_stances() {
    run(r#"
        record()
        A_Admin.LearnSpell(78)
        A_Admin.LearnSpell(7384)
        expect(pushed, "78,73,1 78,85,1 78,97,1 7384,74,2")
        table.sort(changed)
        expect(changed, "73 74 85 97")
    "#);
}

prefork_full_ui_case! {
fn the_stock_intro_animation_fills_the_slot(env: &WowLuaEnv) {
    env.exec(HELPERS).expect("helpers");
    env.exec("clearPageOne() A_Admin.LearnSpell(133) assert(spellAt(1) == nil)")
        .expect("queue the spell");
    for _ in 0..40 {
        env.fire_on_update(0.1).expect("animate the icon");
    }
    env.exec("assert(spellAt(1) == 133, tostring(spellAt(1)))")
        .expect("the animation writes the slot");
}
}
