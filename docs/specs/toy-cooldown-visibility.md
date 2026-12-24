# Cooldown show, hide and expiry

Contract for the Cooldown widget and its original consumers.

## What it must do

Rows marked VERIFIED hold for Mists and Retail (clean-room read 202) and are INFERRED for PTR, Forever, Era and Anniversary.

- [ ] VERIFIED: a set with a start and a duration shows the widget in the call, also when the time is already over. A start of 0 with a duration does nothing. `SetCooldownDuration(0)` does nothing. A secret input of these two still marks the timing secret (native UNKNOWN; as before 202). A nil duration object, or a zero one with `clearIfZero`, acts as `Clear`.
- [ ] VERIFIED: Retail keeps the start of a cooldown given by its expiration time at 0.001 or more and keeps the end. INFERRED for PTR and Forever.
- [ ] VERIFIED: a duration of 0 or less on an active cooldown zeroes the values; the next update hides the widget. `Clear` hides in the call and gives no `OnCooldownDone`.
- [ ] VERIFIED: when the time ends, `OnCooldownDone` comes first, then the hide. A handler that sets a running cooldown keeps the widget shown; one that sets a cooldown that is already over clears it. A handler that restarts another cooldown due in the same update keeps the new one. Only visible widgets expire.
- [ ] VERIFIED: the widget stays shown about 1000 ms for the bling only if it has a bling texture and `drawBling` is true.
- [ ] A Cooldown takes XML `drawBling`, `drawSwipe`, `drawEdge`, `reverse`, `hideCountdownNumbers` and `<BlingTexture>` from its own element, else from the nearest template.
- [ ] Wrath keeps the widget's visibility unchanged: `FrameXML/Cooldown.lua:2-9` calls `Show` and `Hide` itself. It has no expiry and no `OnCooldownDone`.
- [x] INFERRED (R88h237): a Retail `A_Admin.SetItemCooldown` start or clear for a catalog toy emits `SPELL_UPDATE_COOLDOWN` for the original Toy Box and retains `BAG_UPDATE_COOLDOWN`. The native event set and order are UNKNOWN.

## Implementation inventory

- `src/lua_api/frame/methods/widgets/cooldown.rs`, `cooldown/timing.rs`.
- `src/loader/xml_frame_extras.rs`: XML `<BlingTexture>` and the Cooldown attributes.

## Tests asserting this spec

- `tests/cooldown_native.rs`: show, hide, expiry, handler restart, hidden parent, `CooldownFrameTemplate` and the XML attributes.
- `tests/cooldown_widget.rs`: stored timing and duration objects.
- `tests/retail_visible_ui_12.rs`.
- `tests/spell_casting.rs`: `original_action_button_shows_charges_only_for_a_charge_spell`, all clients except Wrath.
- `tests/ui_fix_67.rs`: two visible toy buttons must refresh without a hover or manually injected event, then agree with the original tooltip.

## Known gaps (current cycle)

- `Pause` and `Resume` do not shift the start time.
- `SetCooldownUNIX` stores the epoch start literally, so it never expires.
- A shown widget that never got a cooldown stays shown.
- The XML `<SwipeTexture>` and `<EdgeTexture>` of a Cooldown are not applied.
- The GUI idle window can delay a pending hide by up to one second.
