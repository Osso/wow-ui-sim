//! The `npc` and `questnpc` units (docs/specs/interaction-npc.md).
use wow_ui_sim::lua_api::WowLuaEnv;

const HELPERS: &str = r#"
Kind = Enum.PlayerInteractionType
function CheckUnit(unit, name)
    assert(UnitName(unit) == name, unit .. " is " .. tostring(UnitName(unit)))
    assert((UnitExists(unit) and true or false) == (name ~= nil))
end
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HELPERS).unwrap();
    env
}

#[test]
fn each_interaction_has_its_npc_and_the_name_of_the_host_wins() {
    env()
        .exec(
            r#"
            CheckUnit("npc", nil)
            A_Admin.OpenMerchant()
            CheckUnit("npc", "Merchant")
            CheckUnit("questnpc", nil)
            A_Admin.OpenMerchant(false, "Innkeeper Farley", 295)
            CheckUnit("npc", "Innkeeper Farley")
            assert(UnitGUID("npc"):find("-295-", 1, true))
            CloseMerchant()
            CheckUnit("npc", nil)
            A_Admin.SetInteractionNPC(Kind.QuestGiver, "Marshal Dughan", 240)
            A_Admin.OpenQuestNpc()
            CheckUnit("npc", "Marshal Dughan")
            assert(UnitGUID("npc"):find("-240-", 1, true))
            "#,
        )
        .unwrap();
}

#[test]
fn a_mailbox_is_no_npc_and_replaces_the_last_one() {
    env()
        .exec("A_Admin.OpenMerchant() A_Admin.OpenMailbox() CheckUnit('npc', nil)")
        .unwrap();
}

#[test]
fn the_last_opened_interaction_is_the_npc_until_it_closes() {
    env()
        .exec(
            r#"
            A_Admin.SetInteractionNPC(Kind.GuildBanker, "Vault Keeper", 7)
            A_Admin.OpenMerchant()
            A_Admin.OpenGuildBank()
            CheckUnit("npc", "Vault Keeper")
            CloseMerchant()
            CheckUnit("npc", "Vault Keeper")
            CloseGuildBankFrame()
            CheckUnit("npc", nil)
            "#,
        )
        .unwrap();
}

#[test]
fn a_trade_partner_is_the_npc_until_the_trade_closes() {
    env()
        .exec(
            r#"
            A_Admin.OpenMerchant()
            InitiateTrade("Jaina")
            CheckUnit("npc", "Jaina")
            CancelTrade()
            CheckUnit("npc", nil)
            "#,
        )
        .unwrap();
}

/// The stock gossip window calls `CloseGossip` when the quest panel takes its place.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_offer_keeps_both_units_when_the_gossip_window_closes() {
    env()
        .exec(
            r#"
            A_Admin.SetInteractionNPC(Kind.QuestGiver, "Marshal Dughan", 240)
            A_Admin.OpenQuestNpc(80003, "An offer")
            C_GossipInfo.SelectAvailableQuest(80003)
            C_GossipInfo.CloseGossip()
            CheckUnit("npc", "Marshal Dughan")
            CheckUnit("questnpc", "Marshal Dughan")
            CloseQuest()
            CheckUnit("npc", nil)
            CheckUnit("questnpc", nil)
            "#,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn only_the_quest_window_has_a_quest_npc_and_both_are_gone_at_its_close_event() {
    env()
        .exec(
            r#"
            A_Admin.OpenQuestNpc()
            CheckUnit("npc", "Quest Giver")
            CheckUnit("questnpc", nil)
            A_Admin.OpenMultiQuestNpc()
            CheckUnit("npc", "Quest Giver")
            CheckUnit("questnpc", "Quest Giver")
            assert(UnitGUID("npc") == UnitGUID("questnpc"))
            local closed = false
            local listener = CreateFrame("Frame")
            listener:RegisterEvent("QUEST_FINISHED")
            listener:SetScript("OnEvent", function()
                CheckUnit("npc", nil)
                CheckUnit("questnpc", nil)
                closed = true
            end)
            CloseQuest()
            assert(closed)
            "#,
        )
        .unwrap();
}
