# Cooldown show, hide and expiry

Contract for the Cooldown widget and its original consumers.

## What it must do

Rows marked VERIFIED hold for Mists and Retail (clean-room read 202) and are INFERRED for PTR, Forever, Era and Anniversary.

- [ ] VERIFIED: a set with a start and a duration shows the widget in the call, also when the time is already over. A start of 0 with a duration does nothing; the start is first cut to whole milliseconds, so `SetCooldown(0.0005, 5)` does nothing too. `SetCooldownDuration(0)` does nothing. A secret input of these two still marks the timing secret (native UNKNOWN; as before 202). A nil duration object, or a zero one with `clearIfZero`, acts as `Clear`.
- [ ] VERIFIED: Retail keeps the start of a cooldown given by its expiration time at 0.001 or more and keeps the end. INFERRED for PTR and Forever.
- [ ] VERIFIED: a duration of 0 or less on an active cooldown zeroes the values; the next update hides the widget. `Clear` hides in the call and gives no `OnCooldownDone`.
- [ ] VERIFIED: when the time ends, `OnCooldownDone` comes first, then the hide. A handler that sets a running cooldown keeps the widget shown; one that sets a cooldown that is already over clears it. A handler that restarts another cooldown due in the same update keeps the new one. Only visible widgets expire.
- [ ] VERIFIED for Mists, Retail, PTR and Forever, INFERRED for Era, Anniversary and Wrath (clean-room read 221): `modRate` does not move the end, which is `start + duration`. The widget stores `round(trunc(duration × 1000) / modRate)` ms; elapsed is divided by the rate too. Swipe and reversed swipe show elapsed / duration. The countdown number and a countdown formatter get `(end - now) / modRate`. Text shows only if the stored duration is longer than the minimum countdown duration, by default 2000 ms (default VERIFIED for Retail, PTR, Forever and Mists, INFERRED for the others).
- [ ] Same labels (221): a rate that is nil, 0, negative or below 2^-22 counts as 1, without an error. `GetCooldownTimes` and `GetCooldownDuration` give `round(stored × modRate)` ms: 10 s at rate 3 gives 9999.
- [ ] Same labels except Wrath, which has no expiry (221, corrects 202): the widget stays shown for the bling, 1000 × `modRate` ms, only if it has a bling texture and `drawBling` is true. During it the getters give the finish time and 1000 × `modRate`.
- [ ] A Cooldown takes XML `drawBling`, `drawSwipe`, `drawEdge`, `reverse`, `hideCountdownNumbers`, `minimumCountdownDuration` and `rotation` (degrees) from its own element, else from the nearest template.
- [ ] The swipe, the edge and the bling draw only when they have a source: a file or a plain color (VERIFIED, answer 519). `drawSwipe`, `drawEdge` and `drawBling` are on for a new Cooldown. A new layer has no source; its color is opaque white on Retail, transparent black on Mists. PTR and Forever as Retail, Era and Anniversary as Mists (INFERRED).
- [ ] XML `<SwipeTexture>`, `<EdgeTexture>` and `<BlingTexture>` apply one after the other, from the outermost template to the element itself (answer 519). A `<Color>` without a file replaces the file by a plain color. A file without `<Color>` keeps the color on Retail and resets it to white on Mists. An element with neither changes nothing on Retail and is plain green on Mists. `atlas` and `<TexCoords>` have no effect.
- [ ] The bling adds its color to the picture below; swipe and edge blend by alpha. XML `alphaMode` of these elements has no effect (answer 521). During the 1000 × `modRate` ms of the run the bling changes its alpha, texture crop and angle in six linear steps; it is transparent at both ends and brightest at a third. Retail turns the quad, so its corners can leave the frame; Mists turns the texture in a fixed quad. PTR and Forever as Retail, Era and Anniversary as Mists (INFERRED). It turns clockwise on both (INFERRED from the native equations, answer 522).
- [ ] `SetSwipeTexture`, `SetEdgeTexture` and `SetBlingTexture` keep the color unless the call gives one.
- [ ] INFERRED: Wrath draws a black swipe with alpha 0.62 without a source, and no edge unless `drawEdge` asks for it. No stock file of that client has a `<SwipeTexture>`.
- [ ] The swipe draws its texture. The open part starts at 12 o'clock and grows clockwise. `reverse` covers the elapsed part instead, also clockwise (stock consumer `Blizzard_UIWidgetTemplateBase.lua`, `SingleFillClockwise`). XML `rotation` and `SetRotation` move the start: 180 degrees starts at the bottom, as the profession perks stand (`ProfessionsSpecPerkMixin:SetPerk`). INFERRED (clean-room answer 517): a positive rotation moves the start clockwise. The swipe texture is fixed on the frame rectangle and only cut (VERIFIED for Retail).
- [ ] `drawEdge` draws the edge texture at the moving side of the swipe while the cooldown runs. It turns about its center with the progress and the rotation, the same with and without `reverse` (517, VERIFIED for Retail and Forever). The frame shows the middle part `1 / GetEdgeScale()` of the texture, so a larger scale shows a larger pattern in the same place. One value is stored: `SetUseCircularEdge(true)` sets the scale 1, `false` the square root of 2, which is the default (650, VERIFIED for Retail, PTR, Forever and Mists; INFERRED for Era). The scale stays between 0.001 and 1000. UNKNOWN: the picture for a scale below 1.
- [ ] VERIFIED (clean-room read 207, Mists and Retail): `SetCooldownUNIX` truncates start and duration to whole seconds and rejects a value outside 0 to 4294967295. It stores the duration as `round(duration / modRate)`. Elapsed is `round((GetServerTime() - start) / modRate)`, 0 for a future start; the cooldown is over when elapsed reaches the duration. A truncated start of 0 does nothing; a stored duration of 0 finishes an active cooldown. `GetCooldownTimes` gives the Unix start and `round(stored × modRate)`, `GetCooldownDuration` the latter, in seconds. Every other setter and `Clear` leave this mode. INFERRED for PTR, Forever, Era and Anniversary.
- [ ] A Unix cooldown draws by the same elapsed rule and redraws only when elapsed changes.
- [ ] Wrath keeps the widget's visibility unchanged: `FrameXML/Cooldown.lua:2-9` calls `Show` and `Hide` itself. It has no expiry and no `OnCooldownDone`.
- [x] INFERRED (R88h237): a Retail `A_Admin.SetItemCooldown` start or clear for a catalog toy emits `SPELL_UPDATE_COOLDOWN` for the original Toy Box and retains `BAG_UPDATE_COOLDOWN`. The native event set and order are UNKNOWN.

## Implementation inventory

- `src/lua_api/frame/methods/widgets/cooldown.rs`, `cooldown/timing.rs`.
- `src/loader/xml_frame_extras.rs`: XML `<SwipeTexture>`, `<EdgeTexture>`, `<BlingTexture>` and the Cooldown attributes.

## Tests asserting this spec

- `tests/cooldown_native.rs`: show, hide, expiry, handler restart, hidden parent, `CooldownFrameTemplate` and the XML attributes.
- `crates/sim-gui/src/render/headless_atlas_edge_tests.rs`: `a_textured_swipe_covers_the_part_after_its_sweep`, the drawn quarters.
- `crates/sim-gui/src/iced_app/quad_builders_cooldown.rs`: sweep of plain, reversed and rotated swipes.
- `tests/cooldown_widget.rs`: stored timing and duration objects.
- `crates/sim-gui/src/iced_app/app_tests.rs`: `unix_cooldown_redraws_only_when_its_second_changes`.
- `tests/retail_visible_ui_12.rs`.
- `tests/spell_casting.rs`: `original_action_button_shows_charges_only_for_a_charge_spell`, all clients except Wrath.
- `tests/ui_fix_67.rs`: two visible toy buttons must refresh without a hover or manually injected event, then agree with the original tooltip.

## Known gaps (current cycle)

- `Pause` and `Resume` do not shift the start time.
- Unix mode, not copied from native: the bling lasts `modRate` seconds (native 1000 × `modRate` seconds) and the getters give milliseconds of the UI clock during it; countdown text shows the remaining seconds (native wrong, INFERRED).
- Garrison talent data counts `timeRemaining` from the supplied `observedAt`, not from `GetServerTime()` (`src/c_api/c_garrison_talents/model.rs`). Supply real Unix times.
- A shown widget that never got a cooldown stays shown.
- The GUI idle window can delay a pending hide by up to one second.
