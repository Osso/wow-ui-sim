//! A real start registers the settings that follow `ActionButtonUseKeyHeldSpell`
//! (Combat.lua:177) and, on Mists, `IsTransmogEnabled` (InterfaceOverrides.lua:4).
//! An error at one of these lines ends the vendor function, and every later row of
//! the Combat and Interface pages is lost.

#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;
#[path = "common/lua_error_output.rs"]
mod lua_error_output;
#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

/// Rows without a vendor condition, in the order of the vendor files.
const EVERY_CLIENT: &str = "PROXY_ACTION_TARGETING floatingCombatTextCombatDamage_v2 \
    floatingCombatTextCombatLogPeriodicSpells_v2 floatingCombatTextPetMeleeDamage_v2 \
    floatingCombatTextCombatHealing_v2 instantQuestText autoQuestWatch displayFreeBagSlots \
    consolidateBuffs showMinimapClock showNewbieTips showLoadingScreenTips showTargetCastbar \
    showDynamicBuffSize unitFramesDisplayIncomingHeals raidFramesDisplayPowerBars \
    raidFramesDisplayOnlyHealerPowerBars raidFramesDisplayClassColor raidOptionDisplayPets \
    raidOptionDisplayMainTankAndAssist raidFramesDisplayDebuffs \
    raidFramesDisplayOnlyDispellableDebuffs raidFramesHealthText";

/// Mists rows behind an expansion or CVar condition (InterfaceOverrides.lua:111-204).
const MISTS: &str = "threatWarning threatShowNumeric previewTalentsOption \
    raidFramesDisplayIncomingHeals raidFramesDisplayAggroHighlight";

/// Vendor code adds the helm and cloak rows on Era and Anniversary. On Mists it adds
/// them only while transmog is not available.
const HELM_AND_CLOAK: &str = "PROXY_SHOW_HELM PROXY_SHOW_CLOAK";

#[test]
fn settings_after_the_start_queries_are_registered() {
    let (present, absent) = if cfg!(feature = "client-mists") {
        (format!("{EVERY_CLIENT} {MISTS}"), HELM_AND_CLOAK)
    } else {
        (format!("{EVERY_CLIENT} {HELM_AND_CLOAK}"), "")
    };
    let probe = format!(
        r#"
        local wrong = {{}}
        local function check(names, registered)
            for name in names:gmatch("%S+") do
                if (Settings.GetSetting(name) ~= nil) ~= registered then
                    wrong[#wrong + 1] = name
                end
            end
        end
        check("{present}", true)
        check("{absent}", false)
        assert(#wrong == 0, "wrong registration: " .. table.concat(wrong, " "))
        "#
    );
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            &probe,
            "lua-errors",
        ]),
    )
    .expect("failed to run wow-sim");

    lua_error_output::assert_no_lua_errors("classic settings registration", &output);
}
