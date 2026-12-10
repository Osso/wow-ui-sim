A_Admin.SetManualClock(100)
        local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
        if popup then popup:GetButton2():Click() end
        local q, f = QueueStatusButton, QueueStatusFrame
        assert(debug.getinfo(q.OnEnter, 'S').source:find('Mainline/QueueStatusFrame.lua', 1, true))
        assert(debug.getinfo(f.OnEvent, 'S').source:find('Mainline/QueueStatusFrame.lua', 1, true))
        assert(f:IsEventRegistered('UPDATE_BATTLEFIELD_STATUS'))
        A_Admin.SetMaxBattlefieldID(3)
        assert(not q:IsVisible())
        A_Admin.SetBattlefieldQueue(index, true)
        A_Admin.AdvanceTime(0.6)
        assert(GetBattlefieldStatus(index) == 'queued')
        assert(q:IsVisible(), 'supplied queue must expose the original indicator')
        A_Admin.SetMouseOverFrame(q)
        q:GetScript('OnEnter')(q)
        A_Admin.AdvanceTime(0.6)
        assert(f:IsVisible())
        local texts = {}
        for _, child in ipairs({f:GetChildren()}) do
            if child:IsVisible() then
                for _, region in ipairs({child:GetRegions()}) do
                    if region:GetObjectType() == 'FontString' and region:IsVisible() then
                        texts[region:GetText()] = true
                    end
                end
            end
        end
        assert(texts['Battleground '..index] and texts['Time In Queue: < 1 minute'])
        A_Admin.SetBattlefieldQueue(index, false)
        A_Admin.AdvanceTime(0.6)
        assert(not q:IsVisible())
