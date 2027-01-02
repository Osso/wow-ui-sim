use sim_base::c_api::mists_faction_catalog::data_lines;
pub(crate) use sim_base::c_api::mists_faction_catalog::record;
/// `Flags` of every faction of the client.
const FLAGS: &str = include_str!("../../../../data/blizzard/factions/mists-flags.tsv");

/// VERIFIED (clean room answer 174): either bit makes the reputation account-wide.
const ACCOUNT_WIDE_FLAGS: u32 = 0x14;

/// VERIFIED (clean room answer 174): a missing record is not account-wide.
pub(crate) fn is_account_wide(id: i32) -> bool {
    let flags = data_lines(FLAGS)
        .map(|line| line.split_once('\t').expect("faction flags column"))
        .find(|(faction_id, _)| faction_id.parse() == Ok(id))
        .map(|(_, flags)| flags.parse::<u32>().expect("faction flags number"));
    flags.is_some_and(|flags| flags & ACCOUNT_WIDE_FLAGS != 0)
}
