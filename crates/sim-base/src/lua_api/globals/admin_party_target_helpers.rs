//! Private helpers shared between party/target admin setters in
//! `admin.rs`. Split out of `admin.rs` to keep that file under the
//! 750-line cap without disturbing the public `A_Admin.*` surface.

use crate::class_power::class_pool;
use sim_input::TargetInfo;

/// Build a `TargetInfo` with default stats from admin-supplied unit
/// parameters. GUID is stamped with the subsecond clock so repeated
/// admin calls produce distinguishable GUIDs without requiring the
/// caller to supply one.
pub fn make_target_info(
    unit_id: &str,
    name: &str,
    level: i32,
    class_index: i32,
    is_enemy: bool,
) -> TargetInfo {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let guid = if is_enemy {
        format!("Creature-0-0-0-0-0-{}", nanos % 1_000_000)
    } else {
        format!("Player-0000-{:08}", nanos % 100_000_000)
    };
    let pool = class_pool(class_index, (50_000, 100_000));
    TargetInfo {
        unit_id: unit_id.to_string(),
        name: name.to_string(),
        class_index,
        level,
        health: 100_000,
        health_max: 100_000,
        power: pool.current,
        power_max: pool.max,
        power_type: pool.power_type,
        power_type_name: pool.token.to_string(),
        is_player: !is_enemy,
        is_enemy,
        guid,
        classification: "normal".to_string(),
        creature_type: "Humanoid".to_string(),
        reaction: if is_enemy { 2 } else { 5 },
        has_vehicle_ui: false,
        interaction: Default::default(),
    }
}
