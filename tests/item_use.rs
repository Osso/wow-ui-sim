//! The use of an item casts its use spell, starts its cooldown and takes it from its stack.
//! See `docs/specs/item-use.md`.

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::cast_completion::tick_casting;

/// The items of the tests: drink, potion, Spider Belt and Ornate Mithril Boots. The last two have
/// the same use spell, 9774.
const PROBE: &str = r#"
    WATER, POTION, BELT, BOOTS = 159, 118, 4328, 7936
    A_Admin.SetManualClock(1000)
    A_Admin.SetPlayerLevel(60)
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, WATER, 5)
    A_Admin.AddBagItem(0, 2, POTION, 5)
    A_Admin.EquipItem(6, BELT)
    A_Admin.EquipItem(8, BOOTS)

    function stack(slot)
        local info = C_Container.GetContainerItemInfo(0, slot)
        return info and info.stackCount
    end
    function cooldown(item)
        local _, duration = C_Container.GetItemCooldown(item)
        return duration
    end
    function check(actual, expected)
        assert(actual == expected, tostring(actual) .. " is not " .. tostring(expected))
    end
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    run(&env, PROBE);
    event_log::install(&env);
    env
}

#[track_caller]
fn run(env: &WowLuaEnv, script: &str) {
    if let Err(error) = env.exec(script) {
        panic!("{script}: {error}");
    }
}

/// The names of the events of `script` that are errors, cast events, or changes of the bags.
fn events(env: &WowLuaEnv, script: &str) -> Vec<String> {
    event_log::take(env);
    run(env, script);
    event_log::take(env)
        .iter()
        .map(|event| event.split('|').next().unwrap_or_default().to_string())
        .filter(|name| {
            name == "UI_ERROR_MESSAGE"
                || name == "BAG_UPDATE"
                || name == "BAG_UPDATE_COOLDOWN"
                || name.starts_with("UNIT_SPELLCAST_")
        })
        .collect()
}

/// The text of the only error of `script`.
fn error_text(env: &WowLuaEnv, script: &str) -> String {
    event_log::take(env);
    run(env, script);
    let events = event_log::take(env);
    let mut errors = events
        .iter()
        .filter(|event| event.starts_with("UI_ERROR_MESSAGE|"));
    let error = errors.next().expect("an error");
    assert_eq!(errors.next(), None, "one error only");
    error.rsplit('|').next().unwrap_or_default().to_string()
}

fn global_text(env: &WowLuaEnv, name: &str) -> String {
    env.eval(&format!("return {name}")).expect("a global text")
}

#[test]
fn a_drink_is_cast_and_leaves_its_stack_before_the_cooldown_event() {
    let env = env();
    assert_eq!(
        events(&env, "UseContainerItem(0, 1)"),
        [
            "UNIT_SPELLCAST_SENT",
            "UNIT_SPELLCAST_SUCCEEDED",
            "BAG_UPDATE",
            "BAG_UPDATE_COOLDOWN"
        ]
    );
    run(&env, "check(stack(1), 4) check(stack(2), 5)");
}

/// Old callers give the `onSelf` flag in the place of the unit.
#[test]
fn a_flag_in_the_place_of_the_unit_is_ignored() {
    let env = env();
    run(&env, "UseContainerItem(0, 1, true) check(stack(1), 4)");
    run(
        &env,
        "A_Admin.AdvanceTime(2) UseContainerItem(0, 1, {}) check(stack(1), 3)",
    );
}

#[test]
fn an_item_without_a_use_spell_does_nothing() {
    let env = env();
    run(&env, "A_Admin.AddBagItem(0, 3, 2589, 7)");
    let events = events(&env, "UseContainerItem(0, 3)");
    assert_eq!(events, Vec::<String>::new());
    run(&env, "check(stack(3), 7) check(cooldown(2589), 0)");
}

/// The cast layer sends the error first, and then the event of the cast.
#[test]
fn an_item_on_cooldown_gives_its_error_and_a_failed_cast() {
    let env = env();
    run(
        &env,
        "UseContainerItem(0, 2) check(stack(2), 4) assert(cooldown(POTION) >= 60)",
    );
    let again = "UseContainerItem(0, 2)";
    assert_eq!(
        events(&env, again),
        ["UI_ERROR_MESSAGE", "UNIT_SPELLCAST_FAILED"]
    );
    // The potion has another category on Retail and PTR.
    let error = if cfg!(feature = "retail-12-1-5") {
        "ERR_ITEM_COOLDOWN"
    } else {
        "ERR_POTION_COOLDOWN"
    };
    assert_eq!(error_text(&env, again), global_text(&env, error));
    run(&env, "check(stack(2), 4)");
}

#[test]
fn a_drink_is_refused_in_combat() {
    let env = env();
    run(&env, "A_Admin.SetInCombat(true)");
    let drink = "UseContainerItem(0, 1)";
    assert_eq!(
        events(&env, drink),
        ["UI_ERROR_MESSAGE", "UNIT_SPELLCAST_FAILED"]
    );
    assert_eq!(
        error_text(&env, drink),
        global_text(&env, "SPELL_FAILED_AFFECTING_COMBAT")
    );
    run(&env, "check(stack(1), 5) check(cooldown(WATER), 0)");
}

/// The item layer sends the error only. Major Healing Potion needs a level.
#[test]
fn an_item_of_a_higher_level_gives_no_cast_event() {
    let env = env();
    run(
        &env,
        "A_Admin.AddBagItem(0, 3, 13446, 2) A_Admin.SetPlayerLevel(1)",
    );
    let drink = "UseContainerItem(0, 3)";
    assert_eq!(events(&env, drink), ["UI_ERROR_MESSAGE"]);
    let error = if cfg!(modern_retail_api) {
        "ERR_SCALING_STAT_ITEM_LEVEL_TOO_LOW"
    } else {
        "ERR_CANT_USE_ITEM"
    };
    assert_eq!(error_text(&env, drink), global_text(&env, error));
    run(&env, "check(stack(3), 2)");
}

/// Lesser Healing Potion has another use spell and the same category.
#[test]
fn two_potions_share_the_cooldown_of_their_category() {
    let env = env();
    run(
        &env,
        r#"
        LESSER = 858
        A_Admin.AddBagItem(0, 3, LESSER, 5)
        check(cooldown(LESSER), 0)
        UseContainerItem(0, 2)
        assert(cooldown(POTION) >= 60)
        check(cooldown(LESSER), cooldown(POTION))
        "#,
    );
    assert_eq!(
        events(&env, "UseContainerItem(0, 3)"),
        ["UI_ERROR_MESSAGE", "UNIT_SPELLCAST_FAILED"]
    );
    run(&env, "check(stack(2), 4) check(stack(3), 5)");
}

#[test]
fn two_items_with_one_use_spell_have_their_own_cooldowns() {
    let env = env();
    run(
        &env,
        r#"
        UseInventoryItem(6)
        A_Admin.AdvanceTime(2)
        check(cooldown(BELT), 1800)
        check(select(2, GetInventoryItemCooldown("player", 6)), 1800)
        check(cooldown(BOOTS), 0)
        UseInventoryItem(8)
        check(cooldown(BOOTS), 1800)
        check(GetInventoryItemID("player", 6), BELT)
        "#,
    );
}

/// The item has a time of 0, and its use spell has a time of one or two minutes.
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn a_time_of_zero_of_the_item_replaces_the_time_of_its_spell() {
    let env = env();
    let item = if cfg!(feature = "client-wrath") {
        41093
    } else {
        235517
    };
    let script = format!("A_Admin.AddBagItem(0, 3, {item}, 1) UseContainerItem(0, 3)");
    let events = events(&env, &script);
    assert!(
        events.iter().any(|name| name == "UNIT_SPELLCAST_SUCCEEDED"),
        "{events:?}"
    );
    run(
        &env,
        &format!("A_Admin.AdvanceTime(4) check(cooldown({item}), 0)"),
    );
}

#[test]
fn the_cooldown_of_a_hearthstone_starts_at_the_end_of_its_cast() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.AddBagItem(0, 3, 6948, 1)
        UseContainerItem(0, 3)
        assert(cooldown(6948) < 2)
        A_Admin.AdvanceTime(5)
        check(cooldown(6948), 0)
        "#,
    );
    assert_eq!(
        events(&env, "UseContainerItem(0, 3)"),
        Vec::<String>::new(),
        "a second use during the cast ends silently"
    );
    run(&env, "A_Admin.AdvanceTime(6)");
    tick_casting(&env);
    // Era and Forever have an hour. On Retail and PTR it is the recovery of the only charge.
    let hour = cfg!(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ));
    let seconds = if hour { 3600 } else { 1800 };
    run(
        &env,
        &format!(
            r#"
            check(select(2, C_Container.GetContainerItemCooldown(0, 3)), {seconds})
            check(cooldown(6948), {seconds})
            check(stack(3), 1)
            "#
        ),
    );
}

#[test]
fn a_stopped_cast_starts_no_cooldown() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.AddBagItem(0, 3, 6948, 1)
        UseContainerItem(0, 3)
        A_Admin.AdvanceTime(5)
        assert(SpellStopCasting())
        A_Admin.AdvanceTime(10)
        "#,
    );
    tick_casting(&env);
    run(&env, "check(cooldown(6948), 0) check(stack(3), 1)");
}

/// Ultra-Flash Shadow Reflector is in no bag.
#[cfg(modern_retail_api)]
#[test]
fn a_toy_starts_the_cooldown_of_its_item() {
    use wow_ui_sim::lua_api::state::CollectionAction;
    const TOY: u32 = 18639;
    for use_toy in ["UseToy(18639)", "UseAction(1)"] {
        let env = env();
        crate::common::collection_rows::supply_toys(&env);
        run(&env, "A_Admin.ClearActionSlot(1)");
        let button = CollectionAction::Toy(TOY);
        env.state()
            .borrow_mut()
            .action_collections
            .insert(1, button);
        run(
            &env,
            &format!(
                r#"
                check(C_ActionBar.GetActionCooldown(1).duration, 0)
                {use_toy}
                check(cooldown({TOY}), 300)
                check(C_ActionBar.GetActionCooldown(1).duration, 300)
                "#
            ),
        );
    }
}

#[test]
fn an_action_button_uses_counts_and_cools_the_item_of_a_bag() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.ClearActionSlot(1)
        PickupContainerItem(0, 1)
        PlaceAction(1)
        ClearCursor()
        local kind, id = GetActionInfo(1)
        assert(kind == "item" and id == WATER, tostring(kind) .. " " .. tostring(id))
        check(stack(1), 5)
        check(C_ActionBar.GetActionCount(1), 5)
        assert(C_ActionBar.IsItemAction(1) and C_ActionBar.IsStackableAction(1))
        assert(not C_ActionBar.IsEquippedAction(1))
        UseAction(1)
        check(stack(1), 4)
        check(C_ActionBar.GetActionCount(1), 4)
        check(C_ActionBar.GetActionCooldown(1).duration, 1)
        "#,
    );
}

#[test]
fn an_action_button_uses_a_worn_item() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.ClearActionSlot(1)
        PickupInventoryItem(6)
        PlaceAction(1)
        ClearCursor()
        check(GetInventoryItemID("player", 6), BELT)
        assert(C_ActionBar.IsEquippedAction(1) and not C_ActionBar.IsStackableAction(1))
        UseAction(1)
        A_Admin.AdvanceTime(2)
        check(C_ActionBar.GetActionCooldown(1).duration, 1800)
        "#,
    );
}

/// On the other clients the use of this item teaches the mount.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn an_item_with_a_mount_spell_mounts_the_player() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.AddBagItem(0, 3, 18776, 1)
        UseContainerItem(0, 3)
        assert(not IsMounted())
        A_Admin.AdvanceTime(5)
        "#,
    );
    tick_casting(&env);
    run(&env, "assert(IsMounted()) check(stack(3), 1)");
}
