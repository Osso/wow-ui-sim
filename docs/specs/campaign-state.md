# Campaign metadata and state

`C_CampaignInfo` reads campaign, chapter, quest-association and progression data. The simulator currently supplies quest-to-campaign and chapter-ID associations, and accepts campaign-header metadata. It does not derive campaign condition state. See [Campaign data model](../wiki/systems/campaign-data.md) for implementation details.

## What it must do

- [x] `GetCampaignID(questID)` returns the explicitly supplied campaign association, or 0 when none exists.
- [x] `GetChapterIDs(campaignID)` returns explicitly supplied chapter IDs in stored order; an absent association returns nil. This input mapping is a simulator scenario, not proof of native row contents.
- [x] Without a Campaign metadata row, `GetCampaignInfo(campaignID)` returns nil. Quest associations alone must not create an empty metadata table.
- [x] Without Campaign rows and condition inputs, `GetState(campaignID)` returns `Enum.CampaignState.Invalid`. Quest completion alone must not imply Complete or InProgress.

- [x] Retail and Forever: `GetCampaignChapterInfo`, `GetCurrentChapterID`, and `GetFailureReason` project supplied chapter metadata, current chapter associations, and stalled-campaign reasons respectively. Unknown records return nil. INFERRED from both profiles' `WarCampaignDocumentation.lua:20,80,95` and Retail `Blizzard_ObjectAPI/Mainline/CampaignChapter.lua:3–5` and `Campaign.lua:25–48`.

- [x] **INFERRED:** `A_Admin.SetQuestCampaignHeaders(rowsJson)` stages a list of distinct positive `id` values and nonempty `name` values. `C_QuestLog.UpdateCampaignHeaders()` publishes the staged snapshot. The original quest log replaces previously visible standalone headers with those supplied by the host.
- [ ] Optional `CampaignInfo` fields default to empty strings or false. Published campaign headers lead the numbered log. The update returns no values and emits one simulator `QUEST_LOG_UPDATE` only on a change.

- [ ] **INFERRED (Retail):** `C_LoreText.RequestLoreTextForCampaignID` publishes host-supplied entries for the requested campaign in order through `LORE_TEXT_UPDATED_CAMPAIGN`. A request without supplied data produces no event. `LoreTextDocumentation.lua:11,27,40` verifies the API, event payload and entry fields. Native cache miss and delivery timing are UNKNOWN.

## How it works

- [C API boundary](../wiki/index.md)
- [Campaign data model](../wiki/systems/campaign-data.md)

## Implementation inventory

- `src/c_api/c_campaign_info.rs` — projects supplied quest/chapter associations and published campaign metadata; keeps the existing missing-row result.
- `src/c_api/c_lore_text.rs` — delivers supplied lore rows without deriving campaign progression.
- `crates/sim-base/src/lua_api/sim_substates/quest_log.rs` — stores simulator-supplied campaign associations and chapter IDs.
- `src/c_api/c_quest_log/campaign_headers.rs` — stages and publishes standalone header and metadata records.

## Tests asserting this spec

- `tests/campaign_info.rs::campaign_metadata_and_state_are_not_inferred_from_quest_progress`
- `tests/campaign_info.rs::campaign_chapters_project_supplied_ids`
- `tests/campaign_state_consumer.rs::campaign_header_does_not_infer_progress_from_quest_associations`
- `tests/retail_namespace_consumers.rs::original_quest_log_rebuilds_supplied_campaign_headers`
- `tests/api_gaps_76.rs::retail_campaign_overview_shows_requested_lore`

## Known gaps (current cycle)

- [ ] Native campaign-header selection, order, and notification timing remain unknown.
- [ ] No native current-chapter selector, completion-condition evaluator, or stalled-condition evaluator exists. State for present Campaign rows is unmodeled.
- [ ] The chapter-ID input does not encode whether its Campaign row exists separately from its chapter relation list.


## Out of scope

- Native condition writers, chapter completion rules, other campaign events, protected-return edge cases, and live-client catalog parity.
