# Challenge mode leaver warning deadline

VERIFIED: Retail and Forever `ChallengeModeInfoDocumentation.lua:134–141` declares the number of seconds remaining before automatic leaver flagging and removal, default zero. Retail `Blizzard_FrameXML.toc:72–73` selects the mainline `InstanceAbandon` Lua/XML. `InstanceAbandon.lua:110–118,225–231` shows the popup with the returned seconds and hides it on the documented end event.

INFERRED: `A_Admin.SetLeaverWarningTimeLeft(seconds)` supplies a nonnegative remaining duration relative to the simulation clock. Positive values replace the deadline and dispatch the start event; zero clears it and dispatches the end event. The query clamps expired deadlines to zero. Native clock origin, rounding and exact event timing are UNKNOWN. Expiry does not simulate server group removal or assign leaver status.
