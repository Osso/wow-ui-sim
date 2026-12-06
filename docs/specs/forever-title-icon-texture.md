# Forever title icon queries

- VERIFIED: Forever `TextureUtilsDocumentation.lua:106–130,177–186,224–232` declares the readiness query, callback, three versions and file ID result. `Blizzard_FriendsFrame/Camelot/FriendsFrame.lua:2057–2063` consumes the ready small icon in the secondary account tooltip.
- INFERRED: A small title icon is ready when the simulator has its standalone product texture in the manifest. The getter synchronously calls the supplied callback with success and that file ID. Unknown or unavailable versions report not ready and call back with false and a zero file ID. The existing atlas-based setter is unchanged.
- UNKNOWN: Native download/cache timing, unavailable-result ID, and size-specific asset mappings.

## Retail consumer

- VERIFIED: Retail `TextureUtilsDocumentation.lua:106–130,180–189,227–235` declares the matching queries and small version; Mainline `Blizzard_FriendsFrame/FriendsFrame.lua:2336–2340` requests the standalone product icon for its secondary account line.
- INFERRED: Retail uses the same resident small-icon selection and immediate callback; no change to Forever selection or timing. Native sub-icon selection and exact cache timing remain UNKNOWN.
