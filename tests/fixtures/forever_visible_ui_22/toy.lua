ToggleCollectionsJournal(3); tick()
assert(ToyBox:IsVisible())
function AuditTryToy(name) send('/usetoy '..name) end
function AuditUseToy(id)
    local name=select(2,C_ToyBox.GetToyInfo(id))
    assert(name and PlayerHasToy(id) and C_ToyBox.IsToyUsable(id))
    AuditTryToy(name)
end
