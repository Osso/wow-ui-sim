# Spell item condition match

VERIFIED: Retail `ItemDocumentation.lua:154–166` and PTR `ItemDocumentation.lua:176` declare an ItemLocation to Boolean query. Retail `Blizzard_FrameXMLUtil.toc` selects `ItemUtil.lua` for Game, and `ItemUtil.lua:129–130` uses the result to accept or reject bag item targets.

INFERRED: `A_Admin.SetSpellItemConditionMatch(spellID, itemLocation, matches)` sets or clears a match for an owned item identity and a spell. The query reports that observation only while the supplied pending spell requests an item condition. Unsupplied or missing items do not match. Equal item template IDs do not share the decision.

UNKNOWN: Native condition database and validation behavior for malformed locations.
