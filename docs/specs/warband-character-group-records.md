# Warband character group records

- VERIFIED (consumer): Retail `Blizzard_GlueXML_Mainline.toc` selects `Mainline/CharacterSelect/CharacterSelectListUtil.lua:36–75,686–720`; the list uses group metadata and sums the supplied slot counts. Forever's `Blizzard_GlueXML.toc:56` excludes this Mainline utility on Camelot.
- INFERRED: `GetCharacterListGroupsInfo()` returns the ordered host-supplied groups as independent Lua rows containing `groupID`, `name`, `warbandSceneID`, `randomWarbandSceneID`, `numCharSlots`, `charStartIndex`, and `isCollapsed`. Empty input retains the prior empty simulator list. Other profiles retain the previous default.
- UNKNOWN: native missing/optional fields, index and ordering conventions, and update lifecycle. No pinned generated declaration for the queried name was found.
