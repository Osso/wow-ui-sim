local id, accept, classification = ...
A_Admin.SetPartySize(1)
A_Admin.SetLfgPartySlot(id, LE_LFG_CATEGORY_LFD)
A_Admin.SetGlobalObservations('{"partyLfgBackfillAllowed":true}')
local cover = LFDQueueFrame.PartyBackfill
local name = assert(GetLFGDungeonInfo(id))
if accept then
    StaticPopupDialogs.LFG_OFFER_CONTINUE.OnAccept()
else
    LFGBackfillCover_Update(cover, true)
    assert(cover.Description:GetText() == LFG_OFFER_CONTINUE:format(HIGHLIGHT_FONT_COLOR_CODE .. name .. '|r'))
    local values = {GetPartyLFGBackfillInfo()}
    assert(#values == 4 and values[1] == name and values[2] == id and values[3] == 1 and values[4] == classification)
end
