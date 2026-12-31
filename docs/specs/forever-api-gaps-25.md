# Forever game API gaps 25

Scope: pinned Forever 1.60.1.70707 Game UI. Retail and other profiles keep their existing publication and behavior. `mainline` and `camelot` entries are eligible in the Forever TOC selector. The tests exercise unchanged Blizzard consumers and use simulator-supplied inputs.

| API | VERIFIED selected consumer and declaration | Behavior |
|---|---|---|
| `SitStandOrDescendStart` | The `Blizzard_FrameXML` TOC post-load route reads `Bindings_Camelot.xml:60–65`; `PlayerScriptDocumentation.lua:1803`. | INFERRED for Forever: key-down requests descent and toggles stance unless flying. Key-up clears descent without toggling stance. The Retail press/release inputs are VERIFIED in R88h228. |
| `C_FriendList.IsIgnoredByGuid` | `Blizzard_Professions.toc:4–5,18` → `Blizzard_ProfessionsCrafterOrderView.xml:3` → `Blizzard_ProfessionsCrafterOrderView.lua:465–468`; `FriendListDocumentation.lua:261`. | INFERRED for Forever: compare the full GUID with the supplied ignore set, independently of display names. |
| `C_PetInfo.PetRename` | `Blizzard_StaticPopup_Game.toc:3,6` → `Mainline/GameDialogDefs.lua:167–172`; `PetInfoDocumentation.lua:154`. | INFERRED: change the matching pet-number record; a supplied pet number is not a slot. An omitted number refers to the summoned pet. |
| `C_PetInfo.PetAbandon` | `Blizzard_StaticPopup_Game.toc:3,6` → `Mainline/GameDialogDefs.lua:806–820`; `PetInfoDocumentation.lua:140`. | INFERRED: remove the matching pet-number record; when releasing the summoned pet, clear its combat-pet state if allowed. Accepted changes refresh the stable. |
| `C_SpecializationInfo.SetPetSpecialization` | `Blizzard_StableUI.lua:1250`. | INFERRED: the pet with the number gets the supplied specialization with that index (`A_Admin.SetAvailablePetSpecInfos`). Forever has no catalog, so an unknown index changes nothing. |
| `UIReload` | `Blizzard_Settings_Shared.toc:7,24` → `Blizzard_SettingsPanel.lua:397–412`; `ClientDocumentation.lua:99`. | INFERRED: request the same deferred UI rebuild as `ReloadUI`. The Settings commit flags determine whether the caller requests a reload. |
| `C_PetJournal.GetNonBattlePetLinkByIndex` | `Blizzard_Collections.toc:13,28–29` → `Classic/Blizzard_PetCollection.lua:391–401`; `PetJournalInfoDocumentation.lua:61`. | VERIFIED wire shape (R88h239): `nonbattlepet:<speciesID>`, normal-font color, and species caption, not pet nickname. The simulator uses the displayed pet catalog and named-color rows. The exact-build `CompanionSpeciesNames.tsv` supplies the two verified English captions. |
| `C_Container.ShowContainerSellCursor` | `Blizzard_UIPanels_Game.toc:118–119,124` → `Mainline/ContainerFrame.lua:1735–1765`; `ContainerDocumentation.lua:523`. | VERIFIED presentation rule (R88h239): eligible hover sets selector 3; missing or blocked rows retain the old display. INFERRED simulator eligibility uses the supplied bag contents and the item's vendor price. No transfer or sale occurs. |
| `C_QuestOffer.GetQuestRewardCurrencyInfo` | `Blizzard_UIPanels_Game.toc:100,103` → `Mainline/QuestInfo.lua:595–604,781–804`; `QuestOfferDocumentation.lua:45`. | INFERRED for Forever: current dialog, `reward` or `choice`, one-based ordinal. A currency choice uses its original overall ordinal, not a separate currency index. |
| `C_LoreText.RequestLoreTextForCampaignID` | `Blizzard_UIPanels_Game.toc:163–166,175–176` → `Mainline/CampaignOverview.lua:34–55`; `LoreTextDocumentation.lua:11,27`. | INFERRED: deliver supplied lore rows for the selected campaign through the documented event. Native request timing is UNKNOWN. |
| `C_Mail.GetCraftingOrderMailInfo` | `Blizzard_MailFrame.toc:5–7` → `MailFrame.lua:781,873–894`; `MailInfoDocumentation.lua:21` and `CraftingOrderUISharedDocumentation.lua:144`. | INFERRED: open the supplied record by inbox ordinal and publish its close reason, recipe and optional fields. Mail without such a record is not a consortium notification. |

## Proof

`tests/forever_api_gaps_25.rs` checks movement state, crafting order view transitions, stable mutations, settings reload requests, chat links, cursor presentation without sale, and distinct quest, lore and mailbox rows.
