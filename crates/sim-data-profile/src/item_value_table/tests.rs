use super::*;

const TABLE_CLIENT: bool = !cfg!(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
));

#[test]
fn the_sections_fill_the_file() {
    let table = client_table();
    let last = table.level_section(LevelTable::ProfessionBudget);
    assert_eq!(last.end(), table.bytes.len());
}

#[test]
fn an_unknown_item_has_no_values() {
    let table = client_table();
    for id in [0, u32::MAX] {
        assert_eq!(table.weapon(id), None);
        assert_eq!(table.modifier(id), 0.0);
        assert_eq!(table.row_damages(id).count(), 0);
        assert_eq!(table.row_armor(id), None);
        assert_eq!(table.row_resistances(id), None);
        assert_eq!(table.stats(id).count(), 0);
    }
}

#[test]
fn a_level_outside_of_the_table_has_no_value() {
    let table = client_table();
    let last = table.last_level(LevelTable::DamageOneHand);
    assert_eq!(last > 0, TABLE_CLIENT);
    let value = |level, column| table.level_value(LevelTable::DamageOneHand, level, column);
    assert_eq!(value(last, 6).is_some(), TABLE_CLIENT);
    assert_eq!(value(0, 0), None);
    assert_eq!(value(last + 1, 0), None);
    assert_eq!(value(1, 7), None);
}

/// 647 is Destiny, and 19019 is Thunderfury, Blessed Blade of the Windseeker.
#[cfg(feature = "client-mists")]
#[test]
fn mists_has_tables_and_the_resistances_of_the_row() {
    let table = client_table();
    let destiny = WeaponRow {
        delay_ms: 2600,
        variance: 0.4,
        school: 0,
        is_caster: false,
        is_reduced: false,
    };
    assert_eq!(table.weapon(647), Some(destiny));
    assert_eq!(table.modifier(19019), -20.0);
    let damage = table.level_value(LevelTable::DamageTwoHand, 57, 4);
    assert_eq!(damage, Some(53.945));
    let armor = table.level_value(LevelTable::ArmorTotal, 57, 3);
    assert_eq!(armor, Some(3353.3601));
    assert_eq!(table.last_level(LevelTable::DamageRanged), 0);
    assert_eq!(table.row_resistances(10555), Some([0, -50, -50, -50, -50]));
}

#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
))]
#[test]
fn a_row_client_has_each_damage_with_its_school() {
    let table = client_table();
    let schools = |id| {
        let damages = table.row_damages(id);
        damages
            .map(|damage| (damage.place, damage.school))
            .collect::<Vec<_>>()
    };
    assert_eq!(schools(7682), [(0, 0), (1, 2)]);
    assert_eq!(schools(19019), [(0, 0), (1, 3)]);
    assert_eq!(table.modifier(19019), -20.0);
    assert_eq!(table.row_armor(9434), Some(59));
    assert_eq!(table.row_resistances(9434), Some([5; 5]));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_has_the_tables_of_ranged_weapons_and_of_blocks() {
    let table = client_table();
    assert_eq!(table.last_level(LevelTable::DamageRanged), 100);
    assert_eq!(table.last_level(LevelTable::DamageAmmo), 1000);
    assert_eq!(
        table.level_value(LevelTable::ShieldBlock, 100, 4),
        Some(76.0)
    );
    assert_eq!(table.modifier(19019), -20.0);
}

#[cfg(feature = "profile-retail")]
#[test]
fn retail_has_tables_up_to_level_1300() {
    let table = client_table();
    assert_eq!(table.last_level(LevelTable::DamageTwoHand), 1300);
    assert_eq!(table.last_level(LevelTable::ShieldBlock), 0);
    let damage = table.level_value(LevelTable::DamageTwoHand, 57, 4);
    assert_eq!(damage, Some(8.85006));
    let thunderfury = table.weapon(19019).expect("a weapon");
    assert_eq!((thunderfury.delay_ms, thunderfury.variance), (2600, 0.5));
}
