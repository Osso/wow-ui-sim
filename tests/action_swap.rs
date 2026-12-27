//! A held action that goes into an action slot, and the action that it replaces (clean room 353).
//!
//! Stock callers of `C_ActionBar.PutActionInSlot(slotID)`, each with one slot and no use of a result:
//! `Blizzard_ActionBar/Shared/ActionButton.lua` (`ActionBarActionButtonMixin:OnClick` in the quick
//! keybind mode) and `Blizzard_ActionBar/WoWLabs/ActionButtonOverrides.lua`.
//! `PlaceAction(self.action)` is the drop of the same `ActionButton.lua`.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{CollectionAction, CursorInfo};

const SLOT: u32 = 171;
const SOURCE: u32 = 172;
const HAMMER: u32 = 853;
const SHIELD: u32 = 642;
const HEARTHSTONE: u32 = 6948;
const HEALTHSTONE: u32 = 5512;

/// Only Retail and PTR have the native cursor events; see the gaps in `docs/specs/cursor-model.md`.
const NATIVE_CURSOR_EVENTS: bool = cfg!(feature = "retail-12-1-5");

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("env");
    env.exec(
        r##"
        LOG = {}
        local function held(slot)
            local kind, id = GetActionInfo(slot)
            if kind == "spell" or kind == "item" then return kind .. ":" .. id end
            return tostring(kind)
        end
        local listener = CreateFrame("Frame")
        for _, event in ipairs({ "ACTIONBAR_HIDEGRID", "ACTIONBAR_SHOWGRID", "ACTIONBAR_SLOT_CHANGED",
            "CURSOR_CHANGED" }) do
            listener:RegisterEvent(event)
        end
        listener:SetScript("OnEvent", function(_, event, ...)
            local line = event
            for index = 1, math.min(3, select("#", ...)) do
                line = line .. "," .. tostring((select(index, ...)))
            end
            LOG[#LOG + 1] = line .. " " .. held(171)
        end)
        "##,
    )
    .unwrap();
    env
}

fn with_spell(spell_id: u32) -> WowLuaEnv {
    let env = env();
    env.state().borrow_mut().action_bars.insert(SLOT, spell_id);
    env
}

/// Runs `pickup`, then `place`, and returns the events of `place` with the content of the slot.
fn events_of(env: &WowLuaEnv, pickup: &str, place: &str) -> Vec<String> {
    let log: String = env
        .eval(&format!(
            "{pickup}; LOG = {{}}; {place}; return table.concat(LOG, ';')"
        ))
        .unwrap();
    log.split(';')
        .filter(|line| !line.is_empty() && is_compared(line))
        .map(str::to_owned)
        .collect()
}

fn is_compared(line: &str) -> bool {
    NATIVE_CURSOR_EVENTS || line.starts_with("ACTIONBAR_SLOT_CHANGED")
}

#[track_caller]
fn assert_events(events: &[String], native: &[&str]) {
    let expected: Vec<_> = native.iter().filter(|line| is_compared(line)).collect();
    assert_eq!(events.iter().collect::<Vec<_>>(), expected);
}

fn cursor(env: &WowLuaEnv) -> String {
    match &env.state().borrow().cursor_item {
        None => "empty".into(),
        Some(CursorInfo::Action { spell_id, .. } | CursorInfo::Spell { spell_id }) => {
            format!("spell:{spell_id}")
        }
        Some(CursorInfo::ActionBar { item_id }) => format!("item:{item_id}"),
        Some(CursorInfo::Macro { .. }) => "macro".into(),
        Some(CursorInfo::Money { copper }) => format!("money:{copper}"),
        Some(other) => format!("{other:?}"),
    }
}

fn slot(env: &WowLuaEnv, slot: u32) -> String {
    env.eval(&format!(
        "local kind, id = GetActionInfo({slot}); return tostring(kind) .. ':' .. tostring(id)"
    ))
    .unwrap()
}

#[test]
fn a_spell_replaces_a_spell() {
    let env = with_spell(SHIELD);
    let events = events_of(&env, "C_Spell.PickupSpell(853)", "PlaceAction(171)");
    assert_events(
        &events,
        &[
            "ACTIONBAR_HIDEGRID spell:642",
            "CURSOR_CHANGED,true,0,3 spell:642",
            "ACTIONBAR_SHOWGRID spell:642",
            "ACTIONBAR_SLOT_CHANGED,171 spell:853",
        ],
    );
    assert_eq!(slot(&env, SLOT), format!("spell:{HAMMER}"));
    assert_eq!(cursor(&env), format!("spell:{SHIELD}"));
}

#[test]
fn a_spell_replaces_a_macro() {
    let env = env();
    let events = events_of(
        &env,
        "A_Admin.SetMacroActionSlot(171, CreateMacro('Swap', 'icon', '/say hello')); C_Spell.PickupSpell(853)",
        "PlaceAction(171)",
    );
    assert_events(
        &events,
        &[
            "ACTIONBAR_HIDEGRID macro",
            "CURSOR_CHANGED,true,0,3 macro",
            "ACTIONBAR_SHOWGRID macro",
            "CURSOR_CHANGED,false,7,3 macro",
            "ACTIONBAR_SLOT_CHANGED,171 spell:853",
        ],
    );
    assert_eq!(cursor(&env), "macro");
}

/// The second `CURSOR_CHANGED` always comes for a replaced item, with the previous type 0.
#[test]
fn an_item_replaces_an_item() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        let actions = &mut sim.action_collections;
        actions.insert(SLOT, CollectionAction::Item(HEARTHSTONE));
        actions.insert(SOURCE, CollectionAction::Item(HEALTHSTONE));
    }
    let events = events_of(&env, "PickupAction(172)", "PlaceAction(171)");
    assert_events(
        &events,
        &[
            "ACTIONBAR_HIDEGRID item:6948",
            "CURSOR_CHANGED,true,0,6 item:6948",
            "ACTIONBAR_SHOWGRID item:6948",
            "CURSOR_CHANGED,false,6,0 item:6948",
            "ACTIONBAR_SLOT_CHANGED,171 item:5512",
        ],
    );
    assert_eq!(cursor(&env), format!("item:{HEARTHSTONE}"));
}

#[test]
fn the_same_action_only_clears_the_cursor() {
    let env = with_spell(HAMMER);
    let events = events_of(&env, "C_Spell.PickupSpell(853)", "PlaceAction(171)");
    assert_events(
        &events,
        &[
            "ACTIONBAR_HIDEGRID spell:853",
            "CURSOR_CHANGED,true,0,3 spell:853",
        ],
    );
    assert_eq!(slot(&env, SLOT), format!("spell:{HAMMER}"));
    assert_eq!(cursor(&env), "empty");
}

#[test]
fn an_empty_slot_leaves_an_empty_cursor() {
    let env = env();
    let events = events_of(&env, "C_Spell.PickupSpell(853)", "PlaceAction(171)");
    assert_events(
        &events,
        &[
            "ACTIONBAR_HIDEGRID nil",
            "CURSOR_CHANGED,true,0,3 nil",
            "ACTIONBAR_SLOT_CHANGED,171 spell:853",
        ],
    );
    assert_eq!(cursor(&env), "empty");
}

#[test]
fn a_deleted_macro_leaves_an_empty_cursor() {
    let env = env();
    env.state().borrow_mut().action_macros.insert(SLOT, 99);
    let events = events_of(&env, "C_Spell.PickupSpell(853)", "PlaceAction(171)");
    assert_eq!(
        events.last().map(String::as_str),
        Some("ACTIONBAR_SLOT_CHANGED,171 spell:853")
    );
    assert!(!events.iter().any(|line| line.contains("SHOWGRID")));
    assert_eq!(slot(&env, SLOT), format!("spell:{HAMMER}"));
    assert_eq!(cursor(&env), "empty");
}

#[test]
fn content_that_is_no_action_changes_nothing() {
    let env = with_spell(SHIELD);
    env.state().borrow_mut().player.money = 500;
    let events = events_of(&env, "PickupPlayerMoney(5)", "PlaceAction(171)");
    assert_events(&events, &[]);
    assert_eq!(slot(&env, SLOT), format!("spell:{SHIELD}"));
    assert_eq!(cursor(&env), "money:5");
}

/// VERIFIED for Retail, PTR, Forever and Mists, INFERRED for Era and Anniversary.
#[test]
fn a_slot_out_of_range_changes_nothing() {
    let last = if cfg!(any(feature = "client-ptr", feature = "client-wowforever")) {
        360
    } else {
        180
    };
    let env = env();
    for outside in [0, last + 1] {
        env.state().borrow_mut().action_bars.remove(&outside);
        let place = format!("PlaceAction({outside})");
        let events = events_of(&env, "C_Spell.PickupSpell(853)", &place);
        assert_events(&events, &[]);
        assert!(!env.state().borrow().action_bars.contains_key(&outside));
        assert_eq!(cursor(&env), format!("spell:{HAMMER}"));
    }
    env.exec(&format!("PlaceAction({last})")).unwrap();
    assert_eq!(slot(&env, last), format!("spell:{HAMMER}"));
}

/// VERIFIED for Retail, INFERRED for the other clients.
#[test]
fn a_pickup_with_a_held_action_swaps_too() {
    let env = with_spell(SHIELD);
    env.exec("C_Spell.PickupSpell(853); PickupAction(171)")
        .unwrap();
    assert_eq!(slot(&env, SLOT), format!("spell:{HAMMER}"));
    assert_eq!(cursor(&env), format!("spell:{SHIELD}"));
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn put_action_in_slot_swaps_as_place_action_does() {
    let env = with_spell(SHIELD);
    let results: i64 = env
        .eval("C_Spell.PickupSpell(853); return select('#', C_ActionBar.PutActionInSlot(171))")
        .unwrap();
    assert_eq!(results, 0);
    assert_eq!(slot(&env, SLOT), format!("spell:{HAMMER}"));
    assert_eq!(cursor(&env), format!("spell:{SHIELD}"));
}

/// The stock `ActionButton.lua` of these clients names it, but the clients do not have it.
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn put_action_in_slot_is_absent() {
    assert!(
        env()
            .eval::<bool>("return C_ActionBar.PutActionInSlot == nil")
            .unwrap()
    );
}
