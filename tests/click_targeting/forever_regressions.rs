use super::click_targeting_full_ui::{
    drain_test_errors, env_with_full_ui, env_with_full_ui_configured, install_test_error_handler,
};
use crate::common;

// Classic-family ComboFrame.lua publishes the displayed count in
// `COMBO_FRAME_LAST_NUM_POINTS`.
#[cfg(not(feature = "client-wowforever"))]
const DISPLAYED_COMBO_POINTS_LUA: &str =
    "function DisplayedComboPoints() return COMBO_FRAME_LAST_NUM_POINTS end";

// Forever loads `[Game]\ComboFrame.lua [AllowLoadGameType camelot]`
// (Blizzard_UnitFrame TOC:67). Camelot/ComboFrame.lua:98-118 has no count global;
// it marks the last `comboPoints` RogueComboPointTemplate children active, and
// RogueComboPoint.lua:43-49 stores that state in `isFull`.
#[cfg(feature = "client-wowforever")]
const DISPLAYED_COMBO_POINTS_LUA: &str = r#"
function DisplayedComboPoints()
    local count = 0
    for _, point in ipairs(ComboFrame.ComboPoints) do
        if point:IsShown() and point.isFull then count = count + 1 end
    end
    return count
end
"#;

// PTR's selected UnitFrame TOC does not load ComboFrame.lua; Retail and classic profiles do.
#[cfg(not(feature = "client-ptr"))]
#[test]
fn blizzard_player_world_entry_updates_combo_frame_from_target_power() {
    common::with_perf_lock(|| {
        test_timeout! {
            let env = env_with_full_ui_configured(|env| {
                env.exec("SetCVar('comboPointLocation', '1')").expect("enable player-frame combo points");
            });
            install_test_error_handler(&env);
            env.exec(DISPLAYED_COMBO_POINTS_LUA).expect("define combo display reader");
            env.exec(r#"
                TargetUnit('enemy1')
                A_Admin.SetPlayerPower(3, 5, Enum.PowerType.ComboPoints)
            "#).expect("configure target combo points");
            env.fire_event("PLAYER_ENTERING_WORLD").expect("update PlayerFrame through event");
            env.exec(r#"
                assert(ComboFrame:IsShown(), 'combo frame hidden after world-entry event')
                assert(DisplayedComboPoints() == 3, 'combo count not updated by world-entry event')
                A_Admin.SetPlayerPower(0, 5, Enum.PowerType.ComboPoints)
            "#).expect("read and clear combo power");
            env.fire_event("PLAYER_ENTERING_WORLD").expect("update zero combo through event");
            env.exec(r#"
                assert(not ComboFrame:IsShown(), 'combo frame shown with zero points')
                assert(DisplayedComboPoints() == 0, 'zero combo count not updated by event')
            "#).expect("read zero combo state");
            let errors = drain_test_errors(&env);
            assert!(errors.is_empty(), "player world-entry event errors: {errors:?}");
        }
    });
}

/// The events that the vendor UI of the client listens to, for the inputs 3, 5, 5, 0.
/// The equal count sends no event on Mists (clean-room VERIFIED).
#[cfg(classic_client_api)]
const COMBO_POINT_EVENTS: &str = "UNIT_MAXPOWER|player|COMBO_POINTS;\
    UNIT_POWER_UPDATE|player|COMBO_POINTS;UNIT_POWER_FREQUENT|player|COMBO_POINTS;\
    UNIT_POWER_UPDATE|player|COMBO_POINTS;UNIT_POWER_FREQUENT|player|COMBO_POINTS;\
    UNIT_POWER_UPDATE|player|COMBO_POINTS;UNIT_POWER_FREQUENT|player|COMBO_POINTS";
#[cfg(feature = "client-wrath")]
const COMBO_POINT_EVENTS: &str = "UNIT_COMBO_POINTS|player|nil;UNIT_COMBO_POINTS|player|nil;\
    UNIT_COMBO_POINTS|player|nil;UNIT_COMBO_POINTS|player|nil";

#[cfg(any(classic_client_api, feature = "client-wrath"))]
#[test]
fn combo_frame_follows_the_points_without_a_new_target() {
    common::with_perf_lock(|| {
        test_timeout! {
            let env = env_with_full_ui();
            install_test_error_handler(&env);
            env.exec("TargetUnit('enemy1')").expect("select a target");
            let events: String = env.eval(r#"
                assert(not ComboFrame:IsShown(), 'no points yet')
                local events = {}
                local listener = CreateFrame('Frame')
                for _, name in ipairs({
                    'UNIT_MAXPOWER', 'UNIT_POWER_FREQUENT', 'UNIT_POWER_UPDATE', 'UNIT_COMBO_POINTS',
                }) do
                    if C_EventUtils.IsEventValid(name) then listener:RegisterEvent(name) end
                end
                listener:SetScript('OnEvent', function(_, event, unit, power)
                    table.insert(events, event .. '|' .. unit .. '|' .. tostring(power))
                end)
                for _, count in ipairs({3, 5, 5, 0}) do
                    A_Admin.SetPlayerPower(count, 5, 4)
                    assert(COMBO_FRAME_LAST_NUM_POINTS == count, 'points on the frame: ' .. count)
                    assert(not ComboFrame:IsShown() == (count == 0), 'frame shown: ' .. count)
                end
                return table.concat(events, ';')
            "#).expect("ComboFrame follows each input");
            assert_eq!(events, COMBO_POINT_EVENTS);
            let errors = drain_test_errors(&env);
            assert!(errors.is_empty(), "combo point event errors: {errors:?}");
        }
    });
}

#[cfg(classic_client_api)]
#[test]
fn combat_text_shows_the_combo_points() {
    common::with_perf_lock(|| {
        test_timeout! {
            let env = env_with_full_ui();
            install_test_error_handler(&env);
            env.exec(r#"
                -- The second CVar loads the addon, which reads the message CVars once.
                C_CVar.SetCVar('floatingCombatTextComboPoints_v2', '1')
                C_CVar.SetCVar('enableFloatingCombatText', '1')
                assert(C_AddOns.LoadAddOn('Blizzard_CombatText'))
                assert(CombatText:IsVisible() and CombatText:IsEventRegistered('UNIT_POWER_UPDATE'))
                TargetUnit('enemy1')
                local function shown()
                    local texts = {}
                    for _, line in CombatText:EnumerateActiveFontStrings() do
                        texts[#texts + 1] = line:GetText()
                    end
                    return texts
                end
                local before = #shown()
                A_Admin.SetPlayerPower(3, 5, 4)
                assert(#shown() == before + 1, 'three points show one line')
                assert(table.concat(shown(), ';'):find('<3 Combo', 1, true), 'three points')
                A_Admin.SetPlayerPower(5, 5, 4)
                assert(#shown() == before + 2, 'five points show one more line')
                assert(table.concat(shown(), ';'):find('<5 Combo', 1, true), 'five points')
                A_Admin.SetPlayerPower(0, 5, 4)
                assert(#shown() == before + 2, 'zero points show no line')
            "#).expect("the vendor combat text shows the points");
            let errors = drain_test_errors(&env);
            assert!(errors.is_empty(), "combat text errors: {errors:?}");
        }
    });
}

// The private-partition `AuraButton.Count` case needs the mainline
// `TargetFrame.Auras` container: `Blizzard_UnitFrame/Blizzard_UnitFrame_Mainline.toc:27-28`
// lists `Shared/TargetFrameAuraContainer.lua|.xml`, and the classic UnitFrame TOC
// (`mists/AddOns/Blizzard_UnitFrame/Blizzard_UnitFrame_Classic.toc:24-27`) lists
// neither file while `Classic/TargetFrame.lua:451-500` creates `TargetFrameBuff<N>`
// buttons instead. See `classic_target_frame_fixture!` for the classic consumer path.
target_frame_aura_container_fixture! {
#[test]
fn blizzard_target_player_aura_updates_keep_count_region() {
    common::with_perf_lock(|| {
        test_timeout! {
            let env = env_with_full_ui();
            install_test_error_handler(&env);
            env.exec("TargetUnit('player')").expect("target player");
            env.fire_on_update(0.016).expect("tick target auras");
            let errors = drain_test_errors(&env);
            assert!(errors.is_empty(), "target aura update errors: {errors:?}");
            let (has_count, public_field_stays_public): (bool, bool) = env.eval(r#"
                local function find_auras(frame, depth)
                    if depth > 15 then return nil end
                    if frame.Auras then return frame.Auras end
                    for i = 1, frame:GetNumChildren() do
                        local child = select(i, frame:GetChildren())
                        local found = child and find_auras(child, depth + 1)
                        if found then return found end
                    end
                end
                local container = assert(find_auras(TargetFrame, 0))
                local button
                for i = 1, container:GetNumChildren() do
                    local child = select(i, container:GetChildren())
                    -- AuraButton is an XML intrinsic, so its object type is Button.
                    if child and child:GetObjectType() == 'Button' then
                        button = child
                        break
                    end
                end
                assert(button, 'target aura button missing')
                local count = button.Count
                button.AddonField = 'public-only'
                return count ~= nil and (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(button).Count == count,
                    (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(button).AddonField == nil
            "#).expect("inspect target aura partitions");
            assert!(has_count, "target aura private mixin cannot access Count");
            assert!(public_field_stays_public, "ordinary Lua fields leaked into private partition");
        }
    });
}
}

// Classic `TargetFrameMixin:OnEvent` reads
// `C_PlayerInteractionManager.IsReplacingUnit()` on every PLAYER_TARGET_CHANGED
// (`mists|era|anniversary/AddOns/Blizzard_UnitFrame/Classic/TargetFrame.lua:168`)
// and `UpdateAuras` (:451-500) then builds `TargetFrameBuff<N>` buttons from the
// `TargetBuffFrameTemplate` and sizes each one through ShouldAuraBeLarge(caster)
// (:502), where `caster` is the seventh `AuraUtil.ForEachAura` value (:461).
classic_target_frame_fixture! {
#[test]
fn blizzard_classic_target_player_aura_update_runs_without_errors() {
    common::with_perf_lock(|| {
        test_timeout! {
            let env = env_with_full_ui();
            install_test_error_handler(&env);
            // Supplied unit state, not a target-only fixture: two helpful player
            // auras with distinct icons. `UnitAura('target', ...)` must project the
            // state of the unit that is actually targeted.
            env.exec(r#"
                A_Admin.ClearBuffs()
                A_Admin.AddBuff(19740, 'Blessing of Might', 135906, 300, 1)
                A_Admin.AddBuff(20217, 'Blessing of Kings', 135995, 300, 1)
                TargetUnit('player')
            "#)
            .expect("seed player auras and target the player");
            env.fire_on_update(0.016).expect("tick target auras");
            let errors = drain_test_errors(&env);
            assert!(errors.is_empty(), "classic target aura update errors: {errors:?}");
            // `TargetFrameMixin:Update` (Classic/TargetFrame.lua:146) reaches
            // `UpdateAuras` (:451) after the IsReplacingUnit read, so the
            // player-targeted frame must build one `TargetFrameBuff<N>` per
            // projected helpful aura:
            //   frameName = selfName.."Buff"..buffIndex  (:463)
            //   frameIcon = _G[frameName.."Icon"]        (:476)
            //   frameIcon:SetTexture(icon)               (:477)
            let mismatch: String = env
                .eval(
                    r#"
                    if TargetFrame.unit ~= 'target' or not UnitExists('target') then
                        return 'TargetFrame lost the target unit'
                    end
                    if TargetFrame.buffs == nil then
                        return 'classic TargetFrame.xml:339 `$parentBuffs` container missing'
                    end
                    local expected = {}
                    for index = 1, 4 do
                        local name, icon = UnitAura('player', index, 'HELPFUL')
                        if not name then break end
                        expected[#expected + 1] = { name = name, icon = icon }
                    end
                    if #expected ~= 2 then
                        return 'seeded player aura count ' .. #expected
                    end
                    for index, aura in ipairs(expected) do
                        local name, icon = UnitAura('target', index, 'HELPFUL')
                        if name ~= aura.name or icon ~= aura.icon then
                            return string.format('target aura %d is %s/%s, expected %s/%s',
                                index, tostring(name), tostring(icon), aura.name, tostring(aura.icon))
                        end
                        if UnitBuff('target', index) ~= aura.name then
                            return 'UnitBuff target mismatch at ' .. index
                        end
                        local data = C_UnitAuras.GetAuraDataByIndex('target', index, 'HELPFUL')
                        if not data or data.name ~= aura.name or data.icon ~= aura.icon then
                            return 'C_UnitAuras target mismatch at ' .. index
                        end
                        local buttonName = 'TargetFrameBuff' .. index
                        local button = _G[buttonName]
                        if not button then return 'missing ' .. buttonName end
                        if button:GetObjectType() ~= 'Button' then
                            return buttonName .. ' is not a Button'
                        end
                        if not button:IsShown() then return buttonName .. ' is hidden' end
                        if button:GetID() ~= index then
                            return buttonName .. ' id ' .. tostring(button:GetID())
                        end
                        local texture = _G[buttonName .. 'Icon']:GetTexture()
                        if texture ~= aura.icon then
                            return buttonName .. ' icon ' .. tostring(texture)
                        end
                    end
                    if _G['TargetFrameBuff' .. (#expected + 1)] then
                        return 'unexpected extra target buff button'
                    end
                    return ''
                "#,
                )
                .expect("classic target frame aura probe");
            assert_eq!(mismatch, "", "classic target frame buff projection");
            // A grouped member with stored auras is the second form of "unit with
            // seeded auras": targeting `party1` must project its own buff list
            // (`default_party_auras`, party slot 0).
            let party_buff = if cfg!(feature = "client-mists") {
                "PARTY_BUFF, PARTY_ICON = 'Power Word: Fortitude', 135987"
            } else {
                "PARTY_BUFF, PARTY_ICON = 'Prayer of Fortitude', 135941"
            };
            env.exec(party_buff).expect("name the party buff");
            env.state().borrow_mut().party_group_active = true;
            env.exec("TargetUnit('party1')").expect("target party1");
            env.fire_on_update(0.016).expect("tick party target auras");
            let party_mismatch: String = env
                .eval(
                    r#"
                    local name, icon = UnitAura('target', 1, 'HELPFUL')
                    if name ~= PARTY_BUFF or icon ~= PARTY_ICON then
                        return 'party1 target aura ' .. tostring(name) .. '/' .. tostring(icon)
                    end
                    if UnitAura('target', 2, 'HELPFUL') ~= nil then
                        return 'party1 target aura count above 1'
                    end
                    local button = _G['TargetFrameBuff1']
                    if not button or not button:IsShown() then
                        return 'TargetFrameBuff1 missing for party1'
                    end
                    if _G['TargetFrameBuff1Icon']:GetTexture() ~= PARTY_ICON then
                        return 'TargetFrameBuff1 icon not updated for party1'
                    end
                    if _G['TargetFrameBuff2'] and _G['TargetFrameBuff2']:IsShown() then
                        return 'TargetFrameBuff2 shown for a single party1 aura'
                    end
                    return ''
                "#,
                )
                .expect("classic party target aura probe");
            assert_eq!(
                party_mismatch, "",
                "classic target frame party aura projection"
            );
            let errors = drain_test_errors(&env);
            assert!(
                errors.is_empty(),
                "classic party target aura update errors: {errors:?}"
            );
        }
    });
}
}
