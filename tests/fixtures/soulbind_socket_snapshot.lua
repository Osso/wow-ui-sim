function SupplySocketSnapshot(cursor, unselected, fields, secondSpellID)
    local suffix = cursor and (',"cursorConduitId":' .. cursor .. '}') or '}'
    local snapshot = [[{"activeId":1,"canModify":true,"trees":{"1":{"editable":true,"nodes":[
        {"ID":501,"row":0,"column":0,"spellID":133,"icon":135812,"state":3,"conduitID":61,"conduitRank":1,"conduitType":1,"parentNodeIDs":[]},
        {"ID":502,"row":0,"column":2,"spellID":20271,"icon":135959,"state":3,"conduitID":62,"conduitRank":2,"conduitType":1,"parentNodeIDs":[]}
    ]}},"conduits":{
        "61":{"rank":1,"qualityByRank":{"1":2},"spellIds":{"1":133},"hyperlinks":{"1":"|Hspell:133|h[Fireball]|h"},"itemLevel":145,"conduitType":1,"itemId":184587,"specSetId":1,"specIds":[70]},
        "62":{"rank":2,"qualityByRank":{"2":3},"spellIds":{"2":20271},"hyperlinks":{"2":"|Hspell:20271|h[Judgment]|h"},"itemLevel":158,"conduitType":1,"itemId":184588,"specSetId":1,"specIds":[70]}
    }]] .. suffix
    if unselected then
        snapshot = snapshot:gsub('"state":3,"conduitID":62', '"state":1,"conduitID":62')
    end
    if fields then snapshot = snapshot:gsub('"canModify":true', fields) end
    if secondSpellID then
        snapshot = snapshot:gsub("20271", tostring(secondSpellID)):gsub("Judgment", C_Spell.GetSpellName(secondSpellID))
    end
    A_Admin.SetSoulbindView(snapshot)
end
SupplySocketSnapshot(nil)
