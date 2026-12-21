# Housing placed-decor list actions

## Scope

Retail 12.1.5: the expert editor's placed-decor list displays actual placed records and responds to selection, hover, and removal. Forever uses the same [model for list, selection, instance, and hover queries](housing-hover-queries.md), but does not load the stock expert editor or model removal. Other profiles retain their prior behavior. This does not model placement, positioning, preview decor, room customization, or asynchronous house-chest service responses.

## Evidence and requirements

- VERIFIED: `Blizzard_HouseEditor/Blizzard_HouseEditor.toc:3–5,43–44` selects the original placed-decor list. `Blizzard_HouseEditorPlacedDecorList.lua:46–68,107–148,180–189,236–298` registers change/removal events, projects selected and hovered GUIDs into rows, and invokes the three actions from row input and the removal menu.
- VERIFIED: `Blizzard_APIDocumentationGenerated/HousingDecorUIDocumentation.lua:56–65,141–155,173–181,203–230,262–271,301–310,335–345,362–386,461–469,515–523` declares the queries, actions, synchronous removal event, and slim row record. `HousingDecorSharedDocumentation.lua:36–54` defines instance fields. `HousingExpertModeUIDocumentation.lua:209–239,246–257` declares the synchronous target events and target types.
- INFERRED: selecting or hovering a known placed GUID updates the corresponding target. Clearing a target only clears the matching GUID. Unknown GUIDs do not create a target. Expert-mode transitions publish the documented event with the new target state.
- INFERRED: removing an existing removable, unlocked record removes it from the placed list and lookup, clears matching targets, and signals `HOUSING_DECOR_REMOVED` with the removed GUID. The simulator keeps its existing two-record starting scenario; those records are not native defaults.
- UNKNOWN: server acceptance and timing, exact locked/invalid selection policy, non-expert-mode notifications, and house-chest storage reconciliation. The list model does not claim to implement those contracts.

## Acceptance

Each original list action must update both distinct starting rows through its actual input handler: click to select/deselect; enter/leave to change visible hover highlight; right-click and select the original removal menu item to remove rows one by one. Tests must fail on the original Lua producer and pass on the Rust producer.
