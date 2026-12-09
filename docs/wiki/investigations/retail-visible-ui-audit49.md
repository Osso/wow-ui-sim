# Retail score and Wardrobe chat links

Three Audit 49 failures occur before the stock chat consumer can present the requested result. The lane changes the scenario projection, source lookup, and custom-set discriminator, not Blizzard Lua.

## Selected Retail consumers

- **VERIFIED:** `Blizzard_ChallengesUI_Mainline.toc:5` selects `Mainline/Blizzard_ChallengesUI.xml:3,918–943` and the score control's `OnClick` at `Mainline/Blizzard_ChallengesUI.lua:1102–1110`. `Blizzard_UIPanels_Game_Mainline.toc:5–6,53,55` selects `Mainline/ItemRef.lua` and `Mainline/ItemRefHandlers.lua` for Mainline Game. The score builder places the previous pair before the current map triples. A missing pair makes the table sparse and prevents `Blizzard_SharedXML/LinkUtil.lua:69–76` from formatting those rows. See [score link contract](../../specs/mythic-plus-score-links.md).
- **VERIFIED:** `Blizzard_ChatFrameBase.toc:12,31,37` selects `Mainline/ChatFrame.xml` and `Shared/ChatFrame.lua`. They dispatch through `SetItemRef`. `Mainline/ItemRefHandlers.lua:114–129` splits an appearance link and passes the ordinary string to the Wardrobe route. `Blizzard_Collections_Mainline.toc:6,10,20` selects the Wardrobe XML and `Mainline/Blizzard_Wardrobe.lua:278–291,1237–1260`. Both lookups use `GetAppearanceSourceInfo`. See [source selector contract](../../specs/patch-12-0-5-structure-inputs.md).
- **VERIFIED:** `LinkUtil.lua:52–55` and `Mainline/ItemRefHandlers.lua:131–145` distinguish `transmogset` (Wardrobe Sets) from `customset` (Dressing Room). `Blizzard_UIPanels_Game_Mainline.toc:12–13` selects the Dressing Room route at `Mainline/DressUpFrames.lua:388–405`. The simulator encoder and decoder now use the custom-set discriminator and keep their existing ordered payload. See [custom-set contracts](../../specs/transmog-custom-set-crud.md).

## Sources

- [Retail consumer regression cases](../../../tests/ui_fix_68.rs) — two inputs for each original route.
- R88h242, Retail 70688 — VERIFIED native numeric-string range and truncation, native 17-field base-86 custom-set payload, and score field order. The tuple for an account with no previous best is UNKNOWN; the simulator score placeholders do not establish it. The short-list simulator codec is not the fixed-size native codec.

## See Also

- [[consumer-selection-and-red-proof]] — runtime selection and two-input RED proof.
