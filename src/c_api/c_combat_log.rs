//! Combat-log filter records and profile publication boundaries.
//!
//! Current-event data belongs to Internal/Secure, not public C_CombatLog. Mark
//! the public member absent before generic namespace lookup can synthesize it.

pub(crate) mod filter_records;

#[cfg(feature = "rest-policy-flags")]
pub(crate) fn register_restriction(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_CombatLog")?;
    crate::lua_bridge::table_set_rust_fn_static(state, ns, "IsCombatLogRestricted", |s| {
        let restricted = crate::lua_api::methods::borrow_state(s)?.combat_log_restricted;
        s.push(rilua::Val::Bool(restricted));
        Ok(1)
    })
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_publication(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    let public = super::ensure_namespace(state, "C_CombatLog")?;
    super::mark_namespace_keys_removed(state, public, &["GetCurrentEventInfo"]);
    Ok(())
}

// R88h138: VERIFIED 70688 arithmetic, INFERRED for 70783. The masks
// match Retail CombatLogConstantsDocumentation.lua:68–72.
const OBJECT_GROUPS: [u32; 4] = [0x000f, 0x00f0, 0x0300, 0xfc00];
const SPECIAL_OBJECT_GROUP: u32 = 0xffff_0000;

pub(super) fn object_matches_filter(mask: u32, flags: u32) -> bool {
    let shared = mask & flags;
    shared & SPECIAL_OBJECT_GROUP != 0 || OBJECT_GROUPS.iter().all(|group| shared & group != 0)
}

pub(super) fn flag_word(word: i64) -> Option<u32> {
    u32::try_from(word)
        .or_else(|_| i32::try_from(word).map(|signed| signed as u32))
        .ok()
}
