//! The combat rating for one percent. See `docs/specs/combat-rating-indices.md`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state_types::{CharacterStats, PlayerState};
use std::sync::LazyLock;

static ROWS: &str = include_str!("../../../data/blizzard/combat_ratings.tsv");

/// The simulator has one crit and one haste rating for melee, ranged and spells. The order is the one of the
/// columns of `data/blizzard/combat_ratings.tsv`.
#[derive(Clone, Copy)]
pub enum Rating {
    Crit,
    Haste,
    Mastery,
    Versatility,
    VersatilityReduction,
    Speed,
    Lifesteal,
    Avoidance,
}

const RATING_COUNT: usize = Rating::Avoidance as usize + 1;
type PerPercent = [f64; RATING_COUNT];

/// GUESS: the clients without a row in the file.
const CLASSIC_PER_PERCENT: PerPercent = [180.0, 170.0, 130.0, 205.0, 410.0, 180.0, 180.0, 180.0];

/// The first level of each row of the active client and its values. A row is valid up to the next one.
static LEVELS: LazyLock<Vec<(i32, PerPercent)>> = LazyLock::new(|| {
    let client = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => "retail",
        ClientProfile::WowForever => "wowforever",
        _ => return vec![(1, CLASSIC_PER_PERCENT)],
    };
    ROWS.lines()
        .filter_map(|line| line.strip_prefix(client)?.strip_prefix('\t'))
        .map(level_row)
        .collect()
});

fn level_row(row: &str) -> (i32, PerPercent) {
    let mut fields = row.split('\t');
    let level = fields.next().and_then(|level| level.parse().ok());
    let values = std::array::from_fn(|_| {
        let value = fields.next().and_then(|value| value.parse().ok());
        value.expect("a rating")
    });
    (level.expect("a level"), values)
}

impl Rating {
    /// The percentage of an amount of this rating for a unit of the level.
    pub fn percent(self, amount: f64, level: i32) -> f64 {
        let next = LEVELS.partition_point(|&(first, _)| first <= level);
        let (_, per_percent) = LEVELS[next.saturating_sub(1)];
        (amount / per_percent[self as usize]).max(0.0)
    }

    pub fn amount(self, stats: &CharacterStats) -> i32 {
        match self {
            Self::Crit => stats.crit_rating,
            Self::Haste => stats.haste_rating,
            Self::Mastery => stats.mastery_rating,
            Self::Versatility | Self::VersatilityReduction => stats.versatility_rating,
            Self::Speed => stats.speed_rating,
            Self::Lifesteal => stats.leech_rating,
            Self::Avoidance => stats.avoidance_rating,
        }
    }
}

/// INFERRED: every character has 5 % crit without rating and attributes.
const BASE_CRIT_PERCENT: f64 = 5.0;

/// The crit percentage of agility (melee and ranged) or intellect (spells). GUESS for Forever: 100
/// points for 1 %; its game tables have no such value. The attributes of Retail give no crit.
pub fn attribute_crit_percent(points: f64) -> f64 {
    if ACTIVE == ClientProfile::WowForever {
        points.max(0.0) / 100.0
    } else {
        0.0
    }
}

impl PlayerState {
    pub fn rating_percent(&self, rating: Rating) -> f64 {
        rating.percent(f64::from(rating.amount(&self.stats)), self.level)
    }

    /// The crit chance with the attribute that helps this kind of attack.
    pub fn crit_percent(&self, attribute: f64) -> f64 {
        BASE_CRIT_PERCENT + self.rating_percent(Rating::Crit) + attribute_crit_percent(attribute)
    }

    /// The versatility that does not come from rating. INFERRED: the share for damage taken is the
    /// same as for the rating.
    pub fn versatility_bonus(&self, rating: Rating) -> f64 {
        let done = self.stats.versatility_bonus_pct;
        match rating {
            Rating::Versatility => done,
            Rating::VersatilityReduction => {
                done * rating.percent(1.0, self.level)
                    / Rating::Versatility.percent(1.0, self.level)
            }
            _ => 0.0,
        }
    }

    /// The versatility of the character window: rating and bonus.
    pub fn versatility_percent(&self, rating: Rating) -> f64 {
        self.rating_percent(rating) + self.versatility_bonus(rating)
    }
}
