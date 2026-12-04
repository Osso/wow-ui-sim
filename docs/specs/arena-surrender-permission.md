# Arena surrender permission

VERIFIED (R88h164, Retail 70688 and Forever 70707): the native wrapper publishes the current surrender decision as a Boolean. Retail and Forever `PvpInfoDocumentation.lua:67–73` declares one nonnullable Boolean.

VERIFIED: Retail `Blizzard_QueueStatusFrame_Mainline.toc:5–8` selects the original menu; `Mainline/QueueStatusFrame.lua:1384–1409` adds a surrender button for active non-brawl arenas and disables it when surrender is unavailable or the match is Solo Shuffle. The latter is a separate UI condition.

INFERRED: `A_Admin.SetArenaSurrenderAllowed(boolean)` supplies the independent native decision; it initially defaults false. The query does not derive eligibility from menu visibility or any other match classification, and does not execute surrender. UNKNOWN: authority, phase and queue rules behind the native decision, and when it changes.


VERIFIED: the first Retail runtime reached two missing prerequisites. `Blizzard_GroupFinder/Mainline/PVPHelper.lua:42` converts `GetBattlefieldInstanceExpiration()` from milliseconds to seconds; `Blizzard_QueueStatusFrame/Mainline/QueueStatusFrame.lua:1387` queries `C_Commentator.GetMode()` for a no-winner arena. `CommentatorFrameDocumentation.lua:471–477` declares the numeric mode on Retail and Forever. The expiration name is present in Retail's API inventory but absent from the pinned generated documentation.

INFERRED: `A_Admin.SetBattlefieldActiveQueue(index,name,remainingMs)` supplies the active record and a remaining expiration deadline. The query uses the simulation clock, returns zero if no active deadline remains, and does not terminate a match. `A_Admin.SetCommentatorReadings` supplies the numeric mode, initially zero; mode changes are independent of spectating. The test sets no winner and exercises the original update and menu. UNKNOWN: native duration clock, mode enumeration and upstream writers.
