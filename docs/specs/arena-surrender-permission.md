# Arena surrender permission

VERIFIED (R88h164, Retail 70688 and Forever 70707): the native wrapper publishes the current surrender decision as a Boolean. Retail and Forever `PvpInfoDocumentation.lua:67–73` declares one nonnullable Boolean.

VERIFIED: Retail `Blizzard_QueueStatusFrame_Mainline.toc:5–8` selects the original menu; `Mainline/QueueStatusFrame.lua:1384–1409` adds a surrender button for active non-brawl arenas and disables it when surrender is unavailable or the match is Solo Shuffle. The latter is a separate UI condition.

INFERRED: `A_Admin.SetArenaSurrenderAllowed(boolean)` supplies the independent native decision; it initially defaults false. The query does not derive eligibility from menu visibility or any other match classification, and does not execute surrender. UNKNOWN: authority, phase and queue rules behind the native decision, and when it changes.
