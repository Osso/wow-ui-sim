# Screenshot

`Screenshot()` saves a picture of the screen in world and Glue.

Labels are for native behaviour. VERIFIED and INFERRED come from the decompilation session (answer 168). "Our rule" has no native evidence.

## Call

- It reads no arguments and returns nothing. The events have no payload. (VERIFIED)
- The STARTED event arrives inside the call: `SCREENSHOT_STARTED` in world, `GLUE_SCREENSHOT_STARTED` on Retail Glue. Mists Glue sends none. (VERIFIED) Era and Anniversary follow Mists; PTR and Forever follow Retail. (INFERRED)
- One `SUCCEEDED` or `FAILED` event arrives after the save attempt, at a later timer pass. Glue uses the `GLUE_` name only. (VERIFIED)
- A second call replaces a call that has no picture yet: one file, of the newest call. (VERIFIED) The older call gets no result event. (INFERRED: it may lose it)
- A call after the host took the older one makes its own file. (our rule)

## File

- `<simulator data directory>/Screenshots/WoWScrnShot_MMDDYY_HHMMSS.<jpg|tga|png>`. Never the WoW install. (name VERIFIED; directory is our rule)
- The name is made at save time, from local time. (time VERIFIED; time zone UNKNOWN)
- No file is overwritten: the next file of the same second is `..._2`, then `..._3`. (our rule; native UNKNOWN)
- CVar `screenshotFormat`: `jpg`, `jpeg` (default), `tga`, `png`, any case. `screenshotQuality`: 1 to 10, default 3; JPEG quality is `floor((11q + 90) / 2)`. The call reads both. (VERIFIED)
- Another CVar value makes the call fail. (our rule; native UNKNOWN)

## Picture

- GUI: the window frame after the next timer tick.
- Every picture shows running cooldowns and fading messages at the time of the UI clock, as the window does. (our rule)
- `wow-sim screenshot` uses the real clock from the start of the program; load time and `--delay` count. So a running cooldown can differ between two runs. A script that calls `A_Admin.SetManualClock` gets the same picture time in each run. (our rule)
- `wow-sim screenshot`: the frame that the command renders, for a call from a startup script or addon.
- Without a picture source (tests, `run-tests`, `lua-errors`, `dump-tree`), the call fails at the next timer pass. (our rule)
- A renderer without a GPU reports an error; it does not stop the process. (our rule)
- `wow-sim screenshot` and the live screenshot wait until the GPU gives the picture, with no time limit: a busy computer only takes longer. (our rule)
- A GPU device failure is an error of the screenshot, not a panic or an endless wait. (our rule)

## Key

- `PRINTSCREEN` is the default key of the binding `SCREENSHOT`.
- Glue screens call `Screenshot()` from their own key handlers.

## Gaps

- CVar `screenshotSizeOverride` has no effect.
- Wrath follows the Mists rules. (INFERRED)
