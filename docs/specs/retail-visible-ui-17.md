# Retail visible UI audit 17

- **INFERRED:** Newly created saved combat loadouts support rename, delete and sharing updates through the original edit dialog. Renaming changes only the name; toggling sharing persists the per-loadout option. Deletion removes the working and committed config, with the base-spec fallback for a selected loadout. The original menu consumes `TRAIT_CONFIG_LIST_UPDATED` and `TRAIT_CONFIG_DELETED` (`Blizzard_ClassTalentsFrame.lua:313–317,414–421`).
- **VERIFIED declaration:** Retail `ClassTalentsDocumentation.lua:58–70,271–284,332–342` specifies boolean responses for deletion/rename and a void sharing setter.
- **UNKNOWN:** Native persistence, action-bar contents, seeded config mutation, rejection policy and event ordering.

- **INFERRED:** Learning an eligible unlocked PvP talent updates the active talent group's slot and selected-record projection, then refreshes the original PvP slot tray. Moving a selected talent clears its previous position. `PredictedSetting.lua:25–29` consumes the boolean acceptance. Native restrictions and acknowledgement remain UNKNOWN.
