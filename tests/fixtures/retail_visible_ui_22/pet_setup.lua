A_Admin.SetPlayerClass(3); A_Admin.SetSpec(1)
A_Admin.SetPetActionSlot(1,'Claw','Interface/Icons/Ability_Druid_Rake',16827,false,false)
A_Admin.SetPetActionSlot(2,'Bite','Interface/Icons/Ability_Racial_Cannibalize',17253,false,true)
tick()
local bar=PetActionBar; local a,b=bar.actionButtons[1],bar.actionButtons[2]
assert(bar:IsVisible() and a:IsVisible() and b:IsVisible() and a:IsEnabled() and b:IsEnabled())
