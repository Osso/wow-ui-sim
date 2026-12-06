# Forever title icon queries

- VERIFIED: Forever `TextureUtilsDocumentation.lua:106–130,177–186,224–232` declares the readiness query, callback, three versions and file ID result. `Blizzard_FriendsFrame/Camelot/FriendsFrame.lua:2057–2063` consumes the ready small icon in the secondary account tooltip.
- INFERRED: A small title icon is ready when the simulator has its standalone product texture in the manifest. The getter synchronously calls the supplied callback with success and that file ID. Unknown or unavailable versions report not ready and call back with false and a zero file ID. The existing atlas-based setter is unchanged.
- UNKNOWN: Native download/cache timing, unavailable-result ID, and size-specific asset mappings.
