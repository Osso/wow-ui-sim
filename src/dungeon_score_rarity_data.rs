use sim_quests::dungeon_score_rarity_data::Cache;
use std::ops::Range;

pub fn generate(
    profile: &str,
    build: &str,
    bytes: &[u8],
    zero: Vec<Range<usize>>,
) -> Result<Vec<u8>, String> {
    let table = sim_system::dungeon_score_db2::decode(bytes, &zero)?;
    if table.unreadable_records != 0 || table.rows.is_empty() {
        return Err("UIDungeonScoreRarity has no complete readable tier data".into());
    }
    let cache = Cache {
        schema: 1,
        profile: profile.to_owned(),
        build: build.to_owned(),
        layout_hash: format!("{:08X}", table.layout_hash),
        rows: table.rows,
    };
    serde_json::to_vec(&cache)
        .map_err(|error| format!("encode UIDungeonScoreRarity cache: {error}"))
}
