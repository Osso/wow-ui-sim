use rilua::LuaResult;
use rilua::runtime_error;
pub const RUNE_COUNT: usize = 6;
const PARALLEL_RECHARGES: usize = 3;

#[derive(Clone, Copy)]
pub struct Recharge {
    pub start: f64,
    pub duration: f64,
}

impl Recharge {
    pub fn deadline(self) -> f64 {
        self.start + self.duration
    }
}

#[derive(Default)]
pub struct Runes {
    pub slots: [Option<Recharge>; RUNE_COUNT],
    lane_ends: [f64; PARALLEL_RECHARGES],
}

impl Runes {
    pub fn schedule(&mut self, index: usize, now: f64, duration: f64) -> LuaResult<()> {
        if self.slots[index].is_some() {
            return Err(runtime_error("the rune has not recharged"));
        }
        let lane_end = self.lane_end(index);
        let recharge = Recharge {
            start: now.max(*lane_end),
            duration,
        };
        *lane_end = recharge.deadline();
        self.slots[index] = Some(recharge);
        Ok(())
    }

    /// The time when a recharge of this rune can start: a rune waits for the other rune of its pair.
    #[cfg(classic_client_api)]
    fn lane_end(&mut self, index: usize) -> &mut f64 {
        &mut self.lane_ends[index / 2]
    }

    /// The time when a recharge can start: any three runes recharge at once.
    #[cfg(modern_retail_api)]
    fn lane_end(&mut self, _index: usize) -> &mut f64 {
        self.lane_ends
            .iter_mut()
            .min_by(|a, b| a.total_cmp(b))
            .unwrap()
    }

    pub fn clear_due(&mut self, now: f64) -> [bool; RUNE_COUNT] {
        std::array::from_fn(|index| {
            let slot = &mut self.slots[index];
            let due = slot.is_some_and(|recharge| recharge.deadline() <= now);
            if due {
                *slot = None;
            }
            due
        })
    }
}
