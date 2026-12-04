# Paper doll scaling floor

VERIFIED: Retail `PaperDollInfoDocumentation.lua:192–198` and Forever `:201–207` declare a nullable number. Retail `Blizzard_UIPanels_Game_Mainline.toc:5–6,20–21` selects the original paper doll, whose `Mainline/PaperDollFrame.lua:1293–1318` floors the greater of the minimum and equipped average.

INFERRED: `A_Admin.SetMinimumItemLevel(numberOrNil)` supplies the observed floor; nil clears it. The floor is independent of actual equipped item level and defaults to nil. Finite nonnegative values are accepted. Native source of the floor and refresh events are UNKNOWN.

VERIFIED (source): the original UI updates from both inputs; the test drives `PaperDollFrame_UpdateStats` on the original character panel.
