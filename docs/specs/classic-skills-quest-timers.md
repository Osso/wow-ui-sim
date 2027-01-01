# Classic skill and quest-timer startup boundaries

Era/Anniversary must satisfy the unchanged cached SkillFrame and QuestTimer
consumers. Skill projection is shared with Wrath; no native-parity claim.
See [client profiles](../wiki/systems/client-profiles.md).

## What it must do

- [ ] Empty skill inputs report zero rows/no selection; the original detail
  consumer may add rank and temporary points before checking absent skill name.
- [ ] Explicit skill records and selection render rank through original
  SkillFrame.lua, preserving existing Wrath tuple/selection behavior.
- [ ] `A_Admin.SetQuestTimer(questID, seconds)` supplies a countdown on Mists, Era and
  Anniversary too. `GetQuestTimers()` gives the seconds that remain in log order and **no
  values** without a timer; `GetQuestIndexForTimer(index)` gives the log row;
  `GetQuestLogTimeLeft()` is nil without a timer of the selected quest. INFERRED: no value
  goes below zero. The timer window of Era and Anniversary and the Mists tracker show them.
- [ ] `ShiftQuestWatches(from, to)` moves one watched quest (the menu of the Mists tracker).
- [ ] Keep other profiles' API behavior unchanged.

## How it works

- [Lua API](../lua-api.md)
- [Wrath residual contract](wrath-residual-b.md)

## Implementation inventory

- `src/lua_api/globals/real/legacy_skills.rs`: shared skill type/projection.
- `crates/sim-base/src/lua_api/globals/real/wrath_legacy_state.rs`: existing explicit storage;
  other Wrath projections remain registered only in Wrath.
- `src/era/compat_bootstrap.rs`: Era/Anniversary publication.
- `crates/sim-quests/src/lua_api/globals/real/legacy_quest_log.rs`: quest timers and watch order, also of Wrath.
- `src/c_api/c_quest_log/quest_timer.rs`: the supplied countdowns.

## Tests asserting this spec

`tests/classic_quest_log_rows.rs` shows a countdown in the stock window.
`tests/classic_r10r14.rs` loads hash-pinned original consumers from each profile;
`tests/wrath_residual_b.rs` retains its existing skill-consumer fixture unchanged.

## Known gaps (current cycle)

- [ ] GREEN, touched-profile checks and seven-profile startup comparison pending.

## Out of scope

R20, R16, native invalid-index tuples,
Blizzard/vendor changes, invented skill catalog/defaults, Retail/PTR changes.
