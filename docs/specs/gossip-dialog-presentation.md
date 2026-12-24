# Gossip dialog presentation

Evidence: INFERRED; the pinned Retail, PTR, and Forever
`GossipInfoDocumentation.lua:15,42,51,91,100` declare the five queries.
`Blizzard_UIPanels_Game/Shared/GossipFrameShared.lua:196` (Forever:195)
uses quest counts and force-gossip to decide whether to enter a sole option
automatically. Retail and Forever
`Blizzard_TorghastLevelPicker/Blizzard_TorghastLevelPicker.lua:146,475`
use the two descriptions for the current and completed option text.

- Active and available quest counts equal the corresponding current dialog row counts.
- Force-gossip and optional custom and completed descriptions come from the
  current NPC dialog. `A_Admin.SetGossipDialogPresentation(force, custom, completed)`
  supplies them for a scenario. Starting or closing a dialog clears presentation.
- The contract applies to Retail, PTR, Forever, Mists, Era and Anniversary (`GossipInfoDocumentation.lua:15,42,51,89,98`
  on the three Classic clients). Wrath uses [its own globals](wrath-gossip-options.md).
