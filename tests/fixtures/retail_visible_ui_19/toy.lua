ToggleCollectionsJournal(3); tick()
function AuditUseToy(toy_id)
    local name=select(2,C_ToyBox.GetToyInfo(toy_id))
    assert(name and PlayerHasToy(toy_id) and C_ToyBox.IsToyUsable(toy_id))
    send('/usetoy '..name)
end
