# Supplied Glue availability

- INFERRED: On Retail, `A_Admin.SetTrialBoostEnabled(enabled)` supplies the independent class-trial availability returned by `C_CharacterServices.IsTrialBoostEnabled()`. False is the empty offline scenario. The other creation restrictions remain independent; PTR and Forever retain their existing producers.
- VERIFIED (source): Retail `Blizzard_GlueXML_Mainline.toc:6–7,50` selects `Mainline/CharacterServices.lua:246–252`, which combines the availability and restrictions.
- INFERRED: On Forever, `A_Admin.SetRealmsCheatButtonVisible(visible)` supplies the boolean returned by `C_RealmList.ShouldShowRealmsAsCheatButton()`. False is the empty offline scenario. This does not change realm discovery or grant a connection.
- VERIFIED (source): Forever `Blizzard_CharacterSelectNavBar.toc:4–9` selects `CharacterSelectNavBar.lua:282–290` and the Camelot templates. With ordinary realm-button availability false, the original method adds the control only if the supplied flag is true.
- UNKNOWN: Native service entitlement, realm policy, publication lifetime and events. No matching generated API declarations were found for these selected queries.
