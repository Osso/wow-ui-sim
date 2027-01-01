//! The craft functions of `C_LegendaryCrafting` over supplied runeforge observations.

#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn a_supplied_base_item_can_be_previewed_and_crafted() {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec(include_str!("fixtures/runeforge_crafting.lua"))
        .expect("runeforge crafting");
}

/// The stock page of the journal lists the powers of the frost mage: 22 rows of the client data, those of its own
/// specialization first and the ones of a covenant last.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn the_journal_lists_the_powers_of_a_specialization() {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(
        r#"
        C_AddOns.LoadAddOn('Blizzard_EncounterJournal')
        local journal = EncounterJournal.LootJournal
        journal:SetClassAndSpecFilters(8, 64)
        assert(#journal.powers == 22, #journal.powers)
        assert(journal.powers[1] == 2, journal.powers[1])
        local info = C_LegendaryCrafting.GetRuneforgePowerInfo(2)
        assert(info.name == 'Slick Ice' and info.descriptionSpellID == 327508)
        assert(info.specName == 'Frost' and info.covenantID == nil and info.matchesCovenant)
        assert(info.source:find('Torghast', 1, true) and info.state == Enum.RuneforgePowerState.Unavailable)
        local slots = C_LegendaryCrafting.GetRuneforgePowerSlots(2)
        assert(table.concat(slots, ',') == INVTYPE_WAIST .. ',' .. INVTYPE_LEGS, table.concat(slots, ','))
        local query = C_LegendaryCrafting.GetRuneforgePowersByClassSpecAndCovenant
        assert(#query(8) == 29 and #query() == 261)
        assert(#query(8, 64, 3) == 19)

        A_Admin.SetRuneforgeAvailability('{"ownedPowers":[2]}')
        journal:SetRuneforgePowerFilter(Enum.RuneforgePowerFilter.Available)
        assert(#journal.powers == 1 and journal.powers[1] == 2)
        journal:SetRuneforgePowerFilter(Enum.RuneforgePowerFilter.All)
        assert(journal.powers[1] == 2, 'an owned power is first')
        "#,
    )
    .unwrap();
}
