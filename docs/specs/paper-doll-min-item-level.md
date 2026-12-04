# Paper doll minimum item level

VERIFIED (R88h164): `C_PaperDollInfo.GetMinItemLevel()` returns one nil when no player or no nonzero floor is present. See [scaling floor](paper-doll-scaling-floor.md). It is available on Retail, PTR, Forever, Mists, Era, and Anniversary.

## Best-guess basis — native UNKNOWN

The pinned Retail `Blizzard_APIDocumentationGenerated/PaperDollInfoDocumentation.lua:192-198` declares a nullable number; PTR and Forever declare the same at lines 201–207, and Mists, Era and Anniversary at lines 75–81. [Warcraft Wiki](https://warcraft.wiki.gg/wiki/API_C_PaperDollInfo.GetMinItemLevel) also lists a nullable number. Retail `Blizzard_UIPanels_Game/Mainline/PaperDollFrame.lua:1299-1302` applies `max(minItemLevel or 0, avgItemLevelEquipped)`. VERIFIED (R88h164): zero and missing player publish one nil.

## Known gaps

Timewalking and other level-scaling display floors are not modeled. Native behavior and the circumstances that set a floor are unknown.
