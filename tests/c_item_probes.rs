//! Tests for `C_Item` probe methods backed by the static `ITEM_DB`
//! (seeded item-db table in `crates/sim-data/data/blizzard/items.rs`):
//!
//! - `C_Item.GetItemIconByID(itemID)` — returns the icon fileDataID
//!   or the generic-placeholder `134400` when unknown.
//! - `C_Item.GetItemNameByID(itemID)` — returns the item name or
//!   `"Unknown"` when unknown.
//! - `C_Item.GetItemQualityByID(itemID)` — returns the quality index
//!   (0–7) or `0` (Poor) when unknown.
//!
//! All three were listed in `NAMESPACE_NIL_STUBS` even though the real
//! implementations already ran (the stub registrar skips non-nil
//! namespace methods). Drop the dead entries.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

/// Copper Bar, which has a row on every client.
const KNOWN_ITEM_ID: u32 = 2840;

#[test]
fn get_item_name_by_id_returns_db_name_for_known_item() {
    let env = env();
    let name: String = env
        .eval(&format!("return C_Item.GetItemNameByID({KNOWN_ITEM_ID})"))
        .unwrap();
    assert_eq!(name, "Copper Bar");
}

#[test]
fn get_item_name_by_id_falls_back_to_unknown_for_missing_item() {
    let env = env();
    let name: String = env
        .eval("return C_Item.GetItemNameByID(999999999)")
        .unwrap();
    assert_eq!(name, "Unknown");
}

#[test]
fn item_existence_by_id_matches_seeded_item_database() {
    let env = env();
    let exists: bool = env
        .eval(&format!("return C_Item.DoesItemExistByID({KNOWN_ITEM_ID})"))
        .unwrap();
    let positive_id_may_exist: bool = env
        .eval("return C_Item.DoesItemExistByID(999999999)")
        .unwrap();
    assert!(exists);
    assert!(positive_id_may_exist);
}

#[test]
fn item_data_cached_by_id_matches_seeded_item_database() {
    let env = env();
    let cached: bool = env
        .eval(&format!(
            "return C_Item.IsItemDataCachedByID({KNOWN_ITEM_ID})"
        ))
        .unwrap();
    let missing_cached: bool = env
        .eval("return C_Item.IsItemDataCachedByID(999999999)")
        .unwrap();
    assert!(cached);
    assert!(!missing_cached);
}

/// Clean room answer 113, item 14: the request has its own event, also for a missing item.
/// `tests/item_data_request.rs` covers the original `Item:ContinueOnItemLoad` consumer.
#[test]
fn an_item_data_request_sends_only_its_load_result() {
    let env = env();
    env.exec(&format!(
        r#"
        results = {{}}
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("ITEM_DATA_LOAD_RESULT")
        watcher:RegisterEvent("GET_ITEM_INFO_RECEIVED")
        watcher:SetScript("OnEvent", function(_, event, item, success)
            results[#results + 1] = event .. ":" .. item .. ":" .. tostring(success)
        end)
        C_Item.RequestLoadItemDataByID({KNOWN_ITEM_ID})
        C_Item.RequestLoadItemDataByID(999999999)
        "#
    ))
    .unwrap();
    env.process_timers().unwrap();
    let results: String = env.eval("return table.concat(results, ',')").unwrap();
    assert_eq!(
        results,
        format!("ITEM_DATA_LOAD_RESULT:{KNOWN_ITEM_ID}:true,ITEM_DATA_LOAD_RESULT:999999999:false")
    );
}

#[test]
fn get_item_quality_by_id_returns_db_quality() {
    let env = env();
    let quality: i32 = env
        .eval(&format!(
            "return C_Item.GetItemQualityByID({KNOWN_ITEM_ID})"
        ))
        .unwrap();
    assert_eq!(quality, 1, "Copper Bar is Common");
}

#[test]
fn get_item_quality_by_id_returns_zero_for_missing_item() {
    let env = env();
    let quality: i32 = env
        .eval("return C_Item.GetItemQualityByID(999999999)")
        .unwrap();
    assert_eq!(quality, 0, "unknown items default to Poor (0)");
}

#[test]
fn get_item_icon_by_id_returns_seeded_icon() {
    let env = env();
    let icon: i32 = env
        .eval(&format!("return C_Item.GetItemIconByID({KNOWN_ITEM_ID})"))
        .unwrap();
    assert_eq!(icon, 133216);
}

#[test]
fn get_item_icon_by_id_returns_placeholder_for_missing_item() {
    let env = env();
    let icon: i32 = env
        .eval("return C_Item.GetItemIconByID(999999999)")
        .unwrap();
    assert_eq!(icon, 134400);
}

#[test]
fn c_item_probes_accept_item_hyperlinks() {
    let env = env();
    let (name, quality): (String, i32) = env
        .eval(&format!(
            r#"
            local link = "|cffffffff|Hitem:{KNOWN_ITEM_ID}::::::::80:::::|h[Copper Bar]|h|r"
            return C_Item.GetItemNameByID(link), C_Item.GetItemQualityByID(link)
            "#
        ))
        .unwrap();
    assert_eq!(name, "Copper Bar");
    assert_eq!(quality, 1);
}

/// Supplies sockets for an item that every client has. Era, Anniversary and Forever have no item
/// with a socket of its own.
#[cfg(not(feature = "client-wrath"))]
fn supply_sockets(env: &WowLuaEnv, item_id: u32, socket_types: [u8; 3]) {
    let row = wow_ui_sim::items::get_item(item_id).expect("every client has the item");
    let item = wow_ui_sim::items::ItemInfo {
        socket_types,
        ..row.clone()
    };
    env.state()
        .borrow_mut()
        .item_overrides
        .insert(item_id, item);
}

/// Strom'kar and Ashbringer declare two relic sockets each.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn get_item_num_sockets_counts_the_relic_sockets() {
    let counts: (i32, i32) = env()
        .eval("return C_Item.GetItemNumSockets(128910), C_Item.GetItemNumSockets(120978)")
        .unwrap();
    assert_eq!(counts, (2, 2));
}

/// `ItemSparse` of 21846, Spellfire Belt: a yellow and a blue socket.
#[cfg(any(feature = "client-mists", feature = "client-wrath"))]
#[test]
fn an_item_has_the_socket_types_of_its_client_row() {
    let types = |id| wow_ui_sim::items::get_item(id).unwrap().socket_types;
    assert_eq!(types(21846), [3, 4, 0]);
    assert_eq!(types(12640), [0; 3]);
}

// Wrath pins no generated documentation; the reader is unpublished there.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_item_num_sockets_counts_the_record_sockets() {
    let env = env();
    supply_sockets(&env, 19168, [8, 9, 0]);
    supply_sockets(&env, 17193, [0, 7, 0]);
    // The client searches a name in the items of the player only.
    env.exec("A_Admin.AddBagItem(0, 10, 17193, 1)").unwrap();
    let (by_id, by_link, by_name, plain, unknown): (i32, i32, i32, i32, i32) = env
        .eval(
            r#"
            local link = "|cnIQ4:|Hitem:17193::::::::60:::::::::|h[Sulfuron Hammer]|h|r"
            return C_Item.GetItemNumSockets(19168),
                   C_Item.GetItemNumSockets(link),
                   C_Item.GetItemNumSockets("Sulfuron Hammer"),
                   C_Item.GetItemNumSockets(12640),
                   C_Item.GetItemNumSockets(999999999)
            "#,
        )
        .unwrap();
    assert_eq!(by_id, 2, "two of the three slots have a socket");
    assert_eq!(by_link, 1);
    assert_eq!(by_name, 1);
    assert_eq!(plain, 0);
    assert_eq!(unknown, 0);
}

/// Round 2 of the native decomp (`pr46-49-decomp-answers.md`, Q2.e) counts the
/// non-zero entries of the record's three fixed socket slots, so a record can
/// never report more than three. The simulator stores exactly those three slots
/// (`crates/sim-data/data/blizzard/items.rs`: `pub socket_types: [u8; 3]`), which makes a
/// wider record unrepresentable rather than countable-then-clamped.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_item_num_sockets_caps_at_the_three_fixed_slots() {
    const FIXED_SLOTS: i32 = 3;
    let env = env();
    supply_sockets(&env, 19168, [8, 9, 10]);
    let (kind, count): (String, i32) = env
        .eval(
            r#"
            local count = C_Item.GetItemNumSockets(19168)
            return type(count), count
            "#,
        )
        .unwrap();
    assert_eq!(kind, "number");
    assert_eq!(count, 3, "all three slots have a socket");
    assert!(count <= FIXED_SLOTS);
}

/// Q2.d: the bonus half indexes a `SpellItemEnchantment` entry by an `itemInfo`
/// dword that nothing writes in 70688, 70668 or 70707, so it is code-live and
/// data-dead. A link that carries bonus-id fields therefore still reports only
/// the record count.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_item_num_sockets_ignores_the_unwritten_bonus_fields() {
    let env = env();
    supply_sockets(&env, 19168, [8, 9, 0]);
    let (without_bonus, with_bonus): (i32, i32) = env
        .eval(
            r#"
            local plain = "|cnIQ4:|Hitem:19168::::::::60:::::::::|h[Blackguard]|h|r"
            local bonus = "|cnIQ4:|Hitem:19168::::::::60::::::::1:1234:5678|h[Blackguard]|h|r"
            return C_Item.GetItemNumSockets(plain), C_Item.GetItemNumSockets(bonus)
            "#,
        )
        .unwrap();
    assert_eq!(without_bonus, 2);
    assert_eq!(with_bonus, 2, "the bonus addend stays zero in these builds");
}

/// Q2: an unknown or uncached item publishes the integer `0`, not nil.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_item_num_sockets_publishes_a_number_for_an_unknown_item() {
    let env = env();
    let (kind, count): (String, i32) = env
        .eval(
            r#"
            local count = C_Item.GetItemNumSockets(999999999)
            return type(count), count
            "#,
        )
        .unwrap();
    assert_eq!(kind, "number");
    assert_eq!(count, 0);
}
