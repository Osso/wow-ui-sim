
            for slot = 1, 19 do
                A_Admin.UnequipItem(slot)
            end
            A_Admin.EquipItem(1, 221125)
            A_Admin.EquipItem(16, 231268)
            C_EquipmentSet.CreateEquipmentSet('Raid', 'Interface\\Icons\\INV_Misc_QuestionMark')
            A_Admin.EquipItem(5, 221176)
            C_EquipmentSet.CreateEquipmentSet('Banked', 'Interface\\Icons\\INV_Misc_QuestionMark')
            if forever then
                A_Admin.ClearBags()
                PickupInventoryItem(5); PutItemInBackpack()
            else
                A_Admin.UnequipItem(5)
                A_Admin.AddBagItem(0, 3, 221176, 1)
            end
            A_Admin.EquipItem(3, 221140)
            C_EquipmentSet.CreateEquipmentSet('Mythic', 'Interface\\Icons\\INV_Misc_QuestionMark')
            C_EquipmentSet.IgnoreSlotForSave(3)
            C_EquipmentSet.SaveEquipmentSet(3)
            