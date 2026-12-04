A_Admin.SetAccountCurrencyTransferEnabled(true)
ToggleCharacter('TokenFrame'); tick()
local button=TokenFrame.CurrencyTransferLogToggleButton
assert(button:IsVisible() and button:IsEnabled())
A_Admin.SetCurrencyTransferHistory(false,'[]')
button:Click(); tick()
assert(CurrencyTransferLog:IsVisible() and CurrencyTransferLog.LoadingSpinner:IsVisible())
A_Admin.SetCurrencyTransferHistory(true,'[]')
tick()
assert(not CurrencyTransferLog.LoadingSpinner:IsVisible() and CurrencyTransferLog.EmptyLogMessage:IsVisible())
A_Admin.SetCurrencyTransferHistory(true,[=[
 [{"sourceCharacterGUID":"Player-0-00000031","sourceCharacterName":"Audit Source","fullSourceCharacterName":"Audit Source-Realm","destinationCharacterGUID":"Player-0-00000032","destinationCharacterName":"Audit Destination","fullDestinationCharacterName":"Audit Destination-Realm","currencyType":1792,"quantityTransferred":17,"totalQuantityConsumed":20,"timestamp":100},
 {"sourceCharacterGUID":"Player-0-00000033","sourceCharacterName":"Other Source","fullSourceCharacterName":"Other Source-Realm","destinationCharacterGUID":"Player-0-00000034","destinationCharacterName":"Other Destination","fullDestinationCharacterName":"Other Destination-Realm","currencyType":1792,"quantityTransferred":31,"totalQuantityConsumed":35,"timestamp":101}]
]=]); tick()
assert(not CurrencyTransferLog.EmptyLogMessage:IsVisible())
local view=CurrencyTransferLog.ScrollBox
local first=assert(view:FindFrameByPredicate(function(_,data) return data.quantityTransferred==17 end))
local second=assert(view:FindFrameByPredicate(function(_,data) return data.quantityTransferred==31 end))
assert(first.SourceName:GetText()=='Audit Source' and first.DestinationName:GetText()=='Audit Destination')
assert(second.SourceName:GetText()=='Other Source' and second.DestinationName:GetText()=='Other Destination')
assert(first.CurrencyQuantity:GetText()=='17' and second.CurrencyQuantity:GetText()=='31')
