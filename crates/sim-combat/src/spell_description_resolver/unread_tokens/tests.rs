use super::*;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state::SimState;
/// The texts of the client that have a value in the client and none here, for the default player. A smaller number
/// is progress: write it here. A larger one is a new gap.
const GAPS: usize = match ACTIVE {
    ClientProfile::Retail | ClientProfile::Ptr => 74,
    // `$mcrit` in Death Mark 1316709 is not read.
    ClientProfile::WowForever => 3,
    ClientProfile::Mists
    | ClientProfile::Wrath
    | ClientProfile::Era
    | ClientProfile::Anniversary => 0,
};

#[test]
fn the_number_of_the_gaps_does_not_grow() {
    let sim = SimState::default();
    let (mut texts, mut failed, mut gaps) = (0, Vec::new(), Vec::new());
    for id in (1..2_000_000).filter(|id| crate::spell_lookup::spell_exists(*id)) {
        let failures = Failures::default();
        let reader = Reader {
            failures: Some(&failures),
            ..Reader::new(&sim)
        };
        if super::super::spell_description(&reader, id).is_none() {
            continue;
        }
        texts += 1;
        if failures.client.get() {
            failed.push(id);
        }
        if failures.simulator.get() {
            gaps.push(id);
        }
    }
    assert!(texts > 1000, "{texts}");
    assert_eq!(
        gaps.len(),
        GAPS,
        "{texts} texts, {} failed: {failed:?}, gaps: {gaps:?}",
        failed.len()
    );
}
