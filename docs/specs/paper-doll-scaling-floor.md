# Paper doll scaling floor

VERIFIED (R88h164, Retail 70688 and Forever 70707): the current player holds a signed integer field. The getter publishes one nil when the player is absent or the field is zero; otherwise it publishes the signed number. The declarations are `PaperDollInfoDocumentation.lua:192–198` (Retail) and `:201–207` (Forever).

VERIFIED: Retail `Blizzard_UIPanels_Game_Mainline.toc:5–6,20–21` selects the original paper doll; `Mainline/PaperDollFrame.lua:1293–1318` floors the greater of the minimum and equipped average.

INFERRED: `A_Admin.SetMinimumItemLevel(integerOrNil)` supplies that signed field; nil stores zero. The default is zero. UNKNOWN: the source of the field, scaling policy and native event order; do not derive it from level-scaling context.
