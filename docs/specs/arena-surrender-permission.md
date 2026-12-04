# Arena surrender permission

VERIFIED: Retail and Forever `PvpInfoDocumentation.lua:67–73` declares one nonnullable Boolean. Retail `Blizzard_QueueStatusFrame_Mainline.toc:5–8` selects the original menu; `Mainline/QueueStatusFrame.lua:1384–1409` adds a surrender button for active non-brawl arenas and disables it when surrender is unavailable or the match is Solo Shuffle.

INFERRED: `A_Admin.SetArenaSurrenderAllowed(boolean)` supplies current arena eligibility. `C_PvP.CanSurrenderArena()` returns true only when an arena is active and the supplied eligibility is true. Initially false; no match surrender is executed. Native authority and phase derivation and the relationship to Solo Shuffle are UNKNOWN.
