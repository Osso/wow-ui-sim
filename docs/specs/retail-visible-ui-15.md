# Retail visible UI audit 15

INFERRED: local client state must accept the original Retail panel actions below. Native service effects are out of scope.

## What it must do

- [ ] INFERRED: save opaque cooldown layout strings in the simulator session, and return the last saved string; original New Layout closes and selects the new layout. VERIFIED declaration: `CooldownViewerDocumentation.lua:52,86` (Retail and Forever).
- [ ] INFERRED: commit staged sockets in the selected editable soulbind and publish installed/uninstalled notifications with the old/new conduit ID and rank. VERIFIED Retail declaration: `SoulbindsDocumentation.lua:75,576,587`.
- [ ] INFERRED: original Toy Box drag puts a collected toy ID on the action cursor. VERIFIED Retail consumer: `Blizzard_Collections/Mainline/Blizzard_ToyBox.lua:297-299`.
- [ ] INFERRED: achievement context menu opens the appropriate achievement view; guild membership classification uses supplied records and the pinned Retail DB2 Guild category descendants (Achievement and Achievement_Category, 12.1.5.70688). VERIFIED declaration: `AchievementInfoDocumentation.lua:50`.
- [ ] INFERRED: output volume is 0–100 on the settings proxy, with normalized backing volume. VERIFIED Retail declaration: `VoiceChatDocumentation.lua:761`.
- [ ] INFERRED: microphone test starts/stops capture and allows original channel restoration. VERIFIED Retail declarations: `VoiceChatDocumentation.lua:11,31,94`. No physical audio is claimed.
- [ ] INFERRED: guild news filters start enabled and independently retain changes for the session. VERIFIED original Retail consumer: `GuildNews.lua:296-333` and `GuildNews.xml:385-440`; encounter capability declaration `GuildInfoDocumentation.lua:165`.

## Implementation inventory

- `src/c_api/{c_cooldown_viewer,c_soulbind_tree,c_toy_box_filters,c_achievement_info_relations,c_voice_chat_settings,c_guild_info}.rs`: model and API contracts.
- `tests/visible_ui_defects.rs`, `tests/voice_audio_devices.rs`, `tests/fixtures/ui32_*.lua`: original UI selectors.

## Known gaps

UNKNOWN: native service acknowledgement and persistence scope, validation, physical microphone and sound output, and exact native cursor representation.
