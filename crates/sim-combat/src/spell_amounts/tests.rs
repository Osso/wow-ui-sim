#[cfg(feature = "client-mists")]
use crate::lua_api::state::SimState;
#[cfg(feature = "client-mists")]
use crate::spell_description_resolver::{resolve_spell_description, resolve_tooltip_description};

#[cfg(feature = "client-mists")]
mod mists {
    use super::*;

    /// Clean room answers 326, D and 366, e: the sign is not in the text and the fraction is cut.
    #[test]
    fn a_mastery_spell_shows_the_mastery_of_the_player() {
        let mut sim = SimState::default();
        for (rating, percent) in [(0, "0"), (1_781, "13"), (1_300, "10")] {
            sim.player.stats.mastery_rating = rating;
            let text = resolve_spell_description(&sim, 76671);
            assert_eq!(text.matches(&format!(" {percent}%")).count(), 3, "{text}");
        }
        let link = resolve_tooltip_description(&sim, 76671, true);
        assert!(!link.text.contains("10%"));
    }

    /// The mastery of a warlock, 77220, has the coefficient 3. 10 percent give the factor 1.3.
    #[test]
    fn chaos_bolt_grows_with_the_mastery_from_level_80() {
        let first_number = |level, rating| {
            let mut sim = SimState::default();
            sim.player.level = level;
            sim.player.stats.mastery_rating = rating;
            let text = resolve_spell_description(&sim, 116858);
            let (_, numbers) = text.split_once("causing ").expect("a number");
            let number = numbers
                .split(' ')
                .next()
                .expect("a number")
                .replace(',', "");
            number.parse::<f64>().expect("a number")
        };
        assert_eq!(first_number(79, 0), first_number(79, 1_300));
        let factor = first_number(90, 1_300) / first_number(90, 0);
        assert!((factor - 1.3).abs() < 0.001, "{factor}");
    }
}
