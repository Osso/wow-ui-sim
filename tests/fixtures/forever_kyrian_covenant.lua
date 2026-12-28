-- The Covenant table of Forever has only 46 and 48, so GetCovenantData(1) is nil there. The stock
-- Shadowlands panels need a covenant; this supplies the Kyrian row of Retail 12.1.5.70783.
local clientData = C_Covenants.GetCovenantData
C_Covenants.GetCovenantData = function(covenantID)
    if covenantID ~= 1 then return clientData(covenantID) end
    return {
        ID = 1, name = 'Kyrian', textureKit = 'Kyrian', factionID = 2407, soulbindIDs = {1, 2, 3},
        celebrationSoundKit = 171880, animaChannelSelectSoundKit = 170873,
        animaChannelActiveSoundKit = 173594, animaGemsFullSoundKit = 170877,
        animaNewGemSoundKit = 172097, animaReinforceSelectSoundKit = 172111,
        upgradeTabSelectSoundKitID = 170884, reservoirFullSoundKitID = 170886,
        beginResearchSoundKitID = 175058, renownFanfareSoundKitID = 175324,
    }
end
