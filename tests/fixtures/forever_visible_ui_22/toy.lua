ToggleCollectionsJournal(3); tick()
assert(ToyBox:IsVisible())
function AuditUseToy(id)
    local name=select(2,C_ToyBox.GetToyInfo(id))
    assert(name and PlayerHasToy(id) and C_ToyBox.IsToyUsable(id))
    send('/usetoy '..name)
end
