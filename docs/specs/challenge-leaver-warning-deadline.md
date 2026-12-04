# Challenge mode leaver warning deadline

VERIFIED: Retail and Forever `ChallengeModeInfoDocumentation.lua:134–141` declares seconds remaining before automatic leaver flagging and removal, default zero. Retail `Blizzard_FrameXML.toc:72–73` selects `InstanceAbandon`; its Lua at `:110–118,225–231` shows the warning on the start event and hides it on the end event.

VERIFIED (R88h164, Retail 70688 and Forever 70707): the getter returns zero for a zero deadline or nonpositive signed wrapping tick difference. Otherwise it converts the difference to f32 milliseconds, multiplies by f32 0.001, and widens the result. A duration update scales the integral seconds to milliseconds in f32 and rounds to an integer. It stores the wrapping sum (zero becomes one) before emitting exactly one event: STARTED for nonzero duration, ENDED for zero. Passive expiry returns zero without the getter emitting ENDED or clearing the deadline.

INFERRED: `A_Admin.SetLeaverWarningTimeLeft(seconds)` supplies a nonnegative integral duration whose conversion fits signed milliseconds. Use the simulation tick clock and round to nearest, ties to even. UNKNOWN: upstream duration writers, other rounding modes, and order against player removal. This model does not simulate penalty enforcement.
