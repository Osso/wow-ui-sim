#[cfg(modern_retail_api)]
pub const SPELL_REAGENT_PAIR_LIMIT: usize = 8;

#[cfg(modern_retail_api)]
pub fn has_reagent_display_mode(sim: &crate::lua_api::SimState, spell_id: u32) -> bool {
    sim.spell_reagent_pairs.get(&spell_id).is_some_and(|pairs| {
        pairs
            .iter()
            .take(SPELL_REAGENT_PAIR_LIMIT)
            .any(|(reagent_id, quantity)| *reagent_id != 0 && (*quantity as i16) > 0)
    })
}

/// The number of casts that the reagents of the spell permit; `None` for a spell without reagents.
#[cfg(modern_retail_api)]
pub fn reagent_casts(sim: &crate::lua_api::SimState, spell_id: u32) -> Option<i64> {
    has_reagent_display_mode(sim, spell_id).then(|| retail_spell_cast_count(sim, spell_id))
}

#[cfg(modern_retail_api)]
pub fn retail_spell_cast_count(sim: &crate::lua_api::SimState, spell_id: u32) -> i64 {
    if !crate::spell_lookup::spell_exists(spell_id) || super::c_spell::spell_context_is_null(sim) {
        return 0;
    }
    let Some(reagents) = sim.spell_reagent_pairs.get(&spell_id) else {
        return 0;
    };
    // VERIFIED R88p.p3: eight pairs, signed16 quantities and ordinary limits.
    // UNKNOWN: alternate-property backing and active-record limits stay absent.
    let limited_reagents = reagents.iter().take(SPELL_REAGENT_PAIR_LIMIT);
    let cast_limits =
        limited_reagents.filter_map(|(id, quantity)| reagent_cast_limit(sim, *id, *quantity));
    let minimum_count = cast_limits.min();
    minimum_count.map(|count| count.max(0)).unwrap_or(0)
}

#[cfg(modern_retail_api)]
pub fn reagent_cast_limit(
    sim: &crate::lua_api::SimState,
    reagent_id: i32,
    quantity: i32,
) -> Option<i64> {
    let quantity = quantity as i16;
    if reagent_id == 0 || reagent_id == -2 || quantity <= 0 {
        return None;
    }
    if let Some(limit) = super::spell_reagent_inventory::alternate_limit(sim, reagent_id, quantity)
    {
        return Some(limit);
    }
    Some(matching_reagent_count(sim, reagent_id) / i64::from(quantity))
}

#[cfg(modern_retail_api)]
fn matching_reagent_count(sim: &crate::lua_api::SimState, reagent_id: i32) -> i64 {
    super::spell_reagent_inventory::matching_count(sim, reagent_id)
}
