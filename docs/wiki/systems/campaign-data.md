# Campaign data

Quest-to-campaign associations, campaign metadata and chapter metadata are separate inputs. A quest association does not create a campaign record or determine its state.

## Campaign headers

**VERIFIED (70783):** the selected Mainline quest log calls `UpdateCampaignHeaders` on its first show and takes the leading campaign block from the numbered log projection. A supplied header can be visible outside search without visible child quests; the display rule does not prove native insertion for empty campaigns.

**VERIFIED (70688, R88h144):** `UpdateCampaignHeaders` starts a refresh of the quest-log collections. Which campaigns become headers, their precise ordering, and the identity and timing of the native queued notification are **UNKNOWN**.

**INFERRED:** the host stages an ordered snapshot of standalone campaign headers and their metadata. The C API publishes the snapshot atomically as the leading log rows. The ordinary header and quests follow in existing relative order. An actual change emits one simulator `QUEST_LOG_UPDATE` to the original view. No campaign membership or completion is inferred from metadata alone.

## Sources

- [Campaign contracts](../../specs/campaign-state.md) — host metadata, header publication and covered behavior.
- `Blizzard_UIPanels_Game/Mainline/QuestMapFrame.lua:798–805,1595–1659,1873–1891,2010–2061` — first refresh, classification and original frame pools.
- `Blizzard_APIDocumentationGenerated/QuestLogDocumentation.lua:1269–1271,1510–1545` and `WarCampaignDocumentation.lua:50–62,197–209` — API declarations.

## See Also

- [[quest-session-controls]] — other original controls on the same quest log.
