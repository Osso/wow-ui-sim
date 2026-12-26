//! When an animation reads its `childKey` / `targetKey` path, and which region
//! it gets when a field of the path is nil. Verified for Mists and Retail.

#[cfg(classic_client_api)]
use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::WowLuaEnv;

fn run(env: &WowLuaEnv, code: &str) {
    env.exec(code).unwrap();
}

/// An alpha animation of the owner on `owner.Glow`, with `Glow` set to `first`.
const GLOW_GROUP: &str = r#"
    Owner = CreateFrame("Frame", nil, UIParent)
    First = Owner:CreateTexture()
    Second = Owner:CreateTexture()
    Owner.Glow = First
    Group = Owner:CreateAnimationGroup()
    Fade = Group:CreateAnimation("Alpha")
    Fade:SetChildKey("Glow")
    Fade:SetFromAlpha(0)
    Fade:SetToAlpha(1)
    Fade:SetDuration(2)
"#;

#[test]
fn play_on_a_playing_group_keeps_the_target_until_the_next_play() {
    let env = WowLuaEnv::new().expect("Lua environment");
    run(&env, GLOW_GROUP);
    run(&env, "Group:Play(); Owner.Glow = Second; Group:Play()");
    env.fire_on_update(0.5).unwrap();
    run(
        &env,
        r#"
        assert(First:GetAlpha() < 0.9, "the playback keeps its target")
        assert(Second:GetAlpha() == 1, "the new object is not animated")
        assert(Fade:GetTarget() == Second, "GetTarget reads the path")
        Group:Stop()
        Group:Play()
        "#,
    );
    env.fire_on_update(0.5).unwrap();
    run(&env, "assert(Second:GetAlpha() < 0.9, Second:GetAlpha())");
}

#[test]
fn a_new_order_reads_the_path_again() {
    let env = WowLuaEnv::new().expect("Lua environment");
    run(&env, GLOW_GROUP);
    run(
        &env,
        r#"
        local wait = Group:CreateAnimation("Animation")
        wait:SetDuration(1)
        wait:SetOrder(1)
        Fade:SetOrder(2)
        Group:Play()
        Owner.Glow = Second
        "#,
    );
    env.fire_on_update(1.25).unwrap();
    env.fire_on_update(0.25).unwrap();
    run(&env, "assert(Second:GetAlpha() < 0.9, Second:GetAlpha())");
}

#[test]
fn a_nil_field_gives_the_last_object_of_the_path() {
    let env = WowLuaEnv::new().expect("Lua environment");
    run(
        &env,
        r#"
        local owner = CreateFrame("Frame", nil, UIParent)
        local holder = CreateFrame("Frame", nil, owner)
        local glow = holder:CreateTexture()
        owner.Holder = holder
        holder.Glow = glow
        local group = owner:CreateAnimationGroup()
        local child = group:CreateAnimation("Alpha")
        child:SetChildKey("Holder.Glow")
        local target = group:CreateAnimation("Alpha")
        target:SetTargetKey("$parent.$parent.Holder")
        assert(child:GetTarget() == glow and target:GetTarget() == holder)
        holder.Glow = nil
        assert(child:GetTarget() == holder)
        owner.Holder = nil
        assert(child:GetTarget() == owner)
        assert(target:GetTarget() == owner)
        "#,
    );
}

/// Starts the roll and then gives `PromptFrame` another frame.
#[cfg(classic_client_api)]
const SWAP_BONUS_ROLL_PROMPT: &str = r#"
    BonusRollFrame:Show()
    BonusRollFrame.StartRollAnim:Play()
    OldPrompt = BonusRollFrame.PromptFrame
    BonusRollFrame.PromptFrame = CreateFrame("Frame", nil, BonusRollFrame)
"#;

/// Consumer: `Blizzard_UIPanels_Game/Classic/LootFrame.xml:160-184`.
#[cfg(classic_client_api)]
#[test]
fn bonus_roll_keeps_its_prompt_target_for_one_playback() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        run(env, SWAP_BONUS_ROLL_PROMPT);
        env.fire_on_update(0.125).unwrap();
        run(
            env,
            r#"
            local prompt = BonusRollFrame.PromptFrame
            assert(math.abs(OldPrompt:GetAlpha() - 0.5) < 0.1, OldPrompt:GetAlpha())
            assert(prompt:GetAlpha() == 1)
            BonusRollFrame.StartRollAnim:Stop()
            BonusRollFrame.StartRollAnim:Play()
            "#,
        );
        env.fire_on_update(0.125).unwrap();
        run(
            env,
            r#"
            local prompt = BonusRollFrame.PromptFrame
            assert(math.abs(prompt:GetAlpha() - 0.5) < 0.1, prompt:GetAlpha())
            BonusRollFrame.StartRollAnim:Stop()
            BonusRollFrame.PromptFrame = nil
            local first = BonusRollFrame.StartRollAnim:GetAnimations()
            assert(first:GetTarget() == BonusRollFrame)
            "#,
        );
    });
}
