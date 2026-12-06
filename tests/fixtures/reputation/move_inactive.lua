local moved = choice == 72 and 'Stormwind' or 'Ironforge'
local retained = choice == 72 and 'Ironforge' or 'Stormwind'
-- Report controls: the pre-supplied inactive faction and active faction differ.
visible('Darnassus'):Click()
local checkbox = panel.ReputationDetailFrame.MakeInactiveCheckbox
assert(checkbox:IsVisible() and checkbox:IsEnabled() and checkbox:GetChecked())
assert(not C_Reputation.IsFactionActive(index('Darnassus')))
visible(moved):Click()
assert(checkbox:IsVisible() and checkbox:IsEnabled() and not checkbox:GetChecked())
checkbox:Click()
tick()
assert(checkbox:GetChecked() and not C_Reputation.IsFactionActive(index(moved)))
assert(C_Reputation.IsFactionActive(index(retained)))
assert(not C_Reputation.IsFactionActive(index('Darnassus')))
assert(C_Reputation.GetFactionDataByIndex(C_Reputation.GetSelectedFaction()).factionID == choice)
assert(index(retained) < index('Inactive') and index(moved) > index('Inactive'), 'inactive faction not regrouped')
assert(select(2, visible(moved):GetRect()) < select(2, visible('Inactive'):GetRect()), 'inactive faction remains above header')
assert(select(2, visible(retained):GetRect()) > select(2, visible('Inactive'):GetRect()), 'unselected faction moved')
assert(select(2, visible('Darnassus'):GetRect()) < select(2, visible('Inactive'):GetRect()), 'initial inactive faction moved')
assert(panel.ScrollBox:GetDataProvider():GetSize() == 5)
-- Moving back restores the original active group, without inventing a server row.
checkbox:Click()
tick()
assert(not checkbox:GetChecked() and C_Reputation.IsFactionActive(index(moved)))
check_order(initial)
