pub use sim_base::lua_api::game_data::AuraIcon;
pub use sim_base::lua_api::game_data::AuraInfo;
pub use sim_base::lua_api::game_data::CastingState;
pub use sim_base::lua_api::game_data::PartyMember;
pub use sim_base::lua_api::game_data::RACE_DATA;
pub use sim_base::lua_api::game_data::SpellCooldownState;
pub use sim_base::lua_api::game_data::class_info_by_index;
pub use sim_base::lua_api::game_data::race_id;
/// Rot damage intensity levels: (label, percentage of max HP per tick).
pub const ROT_DAMAGE_LEVELS: &[(&'static str, f64)] = &[
    ("Off", 0.0),
    ("Light (1%)", 0.01),
    ("Medium (3%)", 0.03),
    ("Heavy (5%)", 0.05),
    ("Brutal (10%)", 0.10),
];

/// XP bar levels: (label, fraction of XP bar filled). "Max Level" hides the bar entirely.
pub const XP_LEVELS: &[(&'static str, f64)] = &[
    ("Max Level", 0.0),
    ("33%", 0.33),
    ("66%", 0.66),
    ("100%", 1.0),
];

/// Randomly damage party members, auto-resurrect after 30s dead.
///
/// `damage_pct` controls the intensity (fraction of max HP per tick).
/// Returns the 1-based indices of members whose health changed (for firing UNIT_HEALTH).
pub fn tick_party_health(
    members: &mut [PartyMember],
    damage_pct: f64,
    now: std::time::Instant,
) -> Vec<usize> {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();

    let mut changed = Vec::new();
    for (i, m) in members.iter_mut().enumerate() {
        // Auto-rez after 30s dead.
        if let Some(died_at) = m.dead_since {
            if now.duration_since(died_at).as_secs() >= 30 {
                m.health = m.health_max;
                m.dead_since = None;
                changed.push(i + 1);
            }
            continue;
        }

        let mut hasher = DefaultHasher::new();
        (nanos, i).hash(&mut hasher);
        let hash = hasher.finish();
        let max_delta = (m.health_max as f64 * damage_pct) as i64;
        if max_delta == 0 {
            continue;
        }
        let delta = -((hash % (max_delta as u64 + 1)) as i64);
        let new_hp = (m.health as i64 + delta).clamp(0, m.health_max as i64) as i32;
        if new_hp != m.health {
            m.health = new_hp;
            if new_hp == 0 {
                m.dead_since = Some(now);
            }
            changed.push(i + 1);
        }
    }
    changed
}
