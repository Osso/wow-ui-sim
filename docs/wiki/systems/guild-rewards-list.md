# Guild rewards list

The host supplies an ordered list of eligible rewards. Each row links an item ID to its achievement, reputation and price requirements. The model obtains the name and icon from the item catalog when Lua reads the row.

## Original consumer

VERIFIED (Retail 70783): `Blizzard_Communities_Mainline.toc:5,26,34` selects `GuildRewards.xml` and `CommunitiesFrame.xml`; `GuildRewards.xml:3,213,246–251` loads and binds the original lifecycle. VERIFIED (Forever 70707): `Blizzard_Communities.toc:45–46,60–62` selects the corresponding Lua and XML. Both `GuildRewards.lua:72–91` paths register the two events before requesting a refresh. Lines 12–54 use the six results to render item details and lock or price presentation.

VERIFIED (R88h155, Retail 70688 and Forever 70707): the ordinal selects an eligible local reward row, and item presentation is a separate lookup. INFERRED: the simulator records `RefreshRewards` in the outgoing guild requests but does not claim that a refresh causes either list event. The host supplies the new list and notification independently. Generated `GuildInfoDocumentation.lua` declares both events (Retail `:547–558`, Forever `:610–621`); the three legacy getters/request are evidenced by the selected original UI and R88h155.

## Sources

- [Guild rewards list spec](../../specs/guild-rewards-list.md)
- [Guild host inputs](../../admin-api/guild.md)

## See Also

- [[guild-rename-requirement]] — a separate Communities observation.
