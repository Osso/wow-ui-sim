# Housing settings requests

Evidence: clean-room 2026-12-20 item 16, Retail 70688 and Forever 70707. Both profiles declare the APIs in `HousingUIDocumentation.lua:150,460`. The selected `Blizzard_HousingHouseSettings.lua:65–69,195–200` reads the mask and sends the selected cosmetic owner and combined access flags when the player clicks Save.

## What it must do

- [ ] `C_Housing.GetHousingAccessFlags()` returns the cached access mask. Its cold value is zero.
- [ ] `C_Housing.SaveHouseSettings(playerGUID, accessFlags)` records an outbound request with the supplied cosmetic owner and mask. It does not replace the cached mask or commit an owner change.
- The first populated server mask and the inbound commit are **UNKNOWN**. Do not fabricate a reply, event, or ownership change from the request.

## Test

`tests/housing_settings_requests.rs::house_settings_save_requests_keep_the_cold_access_mask` checks the outbound request and the unchanged getter on both profiles.
