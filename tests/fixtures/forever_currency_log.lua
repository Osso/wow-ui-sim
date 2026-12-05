A_Admin.SetManualClock(100)
local function tick() A_Admin.AdvanceTime(0.1); A_Admin.AdvanceTime(0.1) end
A_Admin.SetAccountCurrencyTransferEnabled(false)
ToggleCharacter('TokenFrame'); tick()
A_Admin.SetCurrencyTransferHistory(false,'[]')
CurrencyTransferLog:Show(); tick()
assert(CurrencyTransferLog:IsVisible() and CurrencyTransferLog.LoadingSpinner:IsVisible())
assert(C_CurrencyInfo.IsCurrencyTransferTransactionDataReady()==false)
A_Admin.SetCurrencyTransferHistory(true,'[]')
tick()
assert(not CurrencyTransferLog.LoadingSpinner:IsVisible() and CurrencyTransferLog.EmptyLogMessage:IsVisible())
A_Admin.SetCurrencyTransferHistory(true,[=[
 [{"sourceCharacterGUID":"Player-0-00000031","sourceCharacterName":"Audit Source","fullSourceCharacterName":"Audit Source-Realm","destinationCharacterGUID":"Player-0-00000032","destinationCharacterName":"Audit Destination","fullDestinationCharacterName":"Audit Destination-Realm","currencyType":1792,"quantityTransferred":17,"totalQuantityConsumed":20,"timestamp":100},
 {"sourceCharacterGUID":"Player-0-00000033","sourceCharacterName":"Other Source","fullSourceCharacterName":"Other Source-Realm","destinationCharacterGUID":"Player-0-00000034","destinationCharacterName":"Other Destination","fullDestinationCharacterName":"Other Destination-Realm","currencyType":1792,"quantityTransferred":31,"totalQuantityConsumed":35,"timestamp":101}]
]=]); tick()
assert(not CurrencyTransferLog.EmptyLogMessage:IsVisible())
assert(C_CurrencyInfo.IsCurrencyTransferTransactionDataReady() == true)
local rows = C_CurrencyInfo.FetchCurrencyTransferTransactions()
assert(#rows == 2)
for index, quantity in ipairs({17,31}) do
    local row = rows[index]
    assert(row.quantityTransferred == quantity)
    for _, key in ipairs({'sourceCharacterGUID','sourceCharacterName','fullSourceCharacterName','destinationCharacterGUID','destinationCharacterName','fullDestinationCharacterName'}) do
        assert(type(row[key]) == 'string')
    end
    for _, key in ipairs({'currencyType','quantityTransferred','totalQuantityConsumed','timestamp'}) do
        assert(type(row[key]) == 'number')
    end
end
local view=CurrencyTransferLog.ScrollBox
local first=assert(view:FindFrameByPredicate(function(_,data) return data.quantityTransferred==17 end))
local second=assert(view:FindFrameByPredicate(function(_,data) return data.quantityTransferred==31 end))
assert(first.SourceName:GetText()=='Audit Source' and first.DestinationName:GetText()=='Audit Destination')
assert(second.SourceName:GetText()=='Other Source' and second.DestinationName:GetText()=='Other Destination')
assert(first.CurrencyQuantity:GetText()=='17' and second.CurrencyQuantity:GetText()=='31')
