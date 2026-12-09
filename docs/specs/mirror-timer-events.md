# Forever supplied mirror timers

Forever's supplied Breath and Exhaustion events drive the original Mirror Timer bars. This contract is for the simulator event input, not swimming or fatigue terrain.

## What it must do

- [x] A supplied `MIRROR_TIMER_START` notifies listeners before creating or replacing the named record. The original bar uses the supplied current value, maximum and caption immediately.
- [x] Report `start + (nowMs - stampMs) * scale` with signed, wrapping 32-bit arithmetic. A timer can pass zero without being removed. Progress does not depend on frame update frequency.
- [x] A supplied `MIRROR_TIMER_PAUSE` forwards its numeric argument unchanged and does not write the clock or progress record. The stock container can continue polling progress.
- [x] A supplied `MIRROR_TIMER_STOP` notifies listeners before clearing the named record. **INFERRED (R88h246):** After the clear, the Lua getter reports numeric zero for these two names. The native producer's staging of present zero is **VERIFIED**, but its final public wrapper is **UNKNOWN**.

## How it works

- [Original consumer and evidence limits](../wiki/investigations/forever-visible-ui-audit49.md#mirror-timers)

## Tests asserting this spec

- [`instance_info.rs`](../../tests/instance_info.rs) loads the selected `Blizzard_MirrorTimer` and runs the Breath 30/60-second and Exhaustion 9/12-second cases, including a restart and explicit stop.

## Out of scope

Native world entry or terrain transitions, live pause argument type beyond the documented numeric input, and spell-based caption selection. This route uses the caption already supplied on the event.
