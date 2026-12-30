use crate::iced_app::issue90_line_tests::{build_batch_of, env_with};
use wow_ui_sim::lua_api::WowLuaEnv;

/// A list from y 0 to 100 with one row that fills it.
const LIST: &str = r#"
    FadeRoot = CreateFrame("Frame", "FadeRoot", UIParent)
    FadeRoot:SetAllPoints(UIParent)
    FadeList = CreateFrame("Frame", nil, FadeRoot)
    FadeList:SetPoint("TOPLEFT", FadeRoot)
    FadeList:SetSize(100, 100)
    FadeRow = CreateFrame("Frame", nil, FadeList)
    FadeRow:SetAllPoints(FadeList)
    local texture = FadeRow:CreateTexture()
    texture:SetAllPoints(FadeRow)
    texture:SetColorTexture(1, 0.25, 0.5, 0.8)
"#;

fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.001
}

/// Position on `axis` and alpha of the drawn corners, sorted and each one once.
fn alphas(env: &WowLuaEnv, axis: usize) -> Vec<(f32, f32)> {
    let batch = build_batch_of(env, "FadeRoot");
    let drawn = batch.indices.iter().map(|&i| batch.vertices[i as usize]);
    let row = drawn.filter(|vertex| vertex.color[..3] == [1.0, 0.25, 0.5]);
    let mut found: Vec<_> = row.map(|v| (v.position[axis], v.color[3])).collect();
    found.sort_by(|a, b| a.partial_cmp(b).unwrap());
    found.dedup_by(|a, b| near(*a, *b));
    found
}

fn assert_alphas(env: &WowLuaEnv, axis: usize, expected: &[(f32, f32)]) {
    let found = alphas(env, axis);
    let same =
        found.len() == expected.len() && found.iter().zip(expected).all(|(a, b)| near(*a, *b));
    assert!(same, "{found:?}, expected {expected:?}");
}

#[test]
fn both_indexes_fade_their_own_edge_of_a_child_frame() {
    let env = env_with(LIST);
    let plain = [(0.0, 0.8), (100.0, 0.8)];
    assert_alphas(&env, 1, &plain);
    env.exec("FadeList:SetAlphaGradient(0, {x=0, y=20})")
        .unwrap();
    assert_alphas(&env, 1, &[(0.0, 0.0), (20.0, 0.8), (100.0, 0.8)]);
    env.exec("FadeList:SetAlphaGradient(1, {x=0, y=40})")
        .unwrap();
    let both = [(0.0, 0.0), (20.0, 0.8), (60.0, 0.8), (100.0, 0.0)];
    assert_alphas(&env, 1, &both);
    env.exec("FadeList:SetAlphaGradient(2, {x=0, y=90})")
        .unwrap();
    assert_alphas(&env, 1, &both);
    env.exec("FadeList:ClearAlphaGradient()").unwrap();
    assert_alphas(&env, 1, &plain);
}

#[test]
fn the_x_component_fades_the_left_edge_in_scaled_units() {
    let env = env_with(LIST);
    env.exec("FadeList:SetScale(2) FadeList:SetAlphaGradient(0, {x=10, y=0})")
        .unwrap();
    assert_alphas(&env, 0, &[(0.0, 0.0), (20.0, 0.8), (200.0, 0.8)]);
}

#[test]
fn a_child_with_its_own_gradient_does_not_use_the_one_of_its_parent() {
    let env = env_with(LIST);
    env.exec("FadeList:SetAlphaGradient(0, {x=0, y=20}) FadeRow:SetAlphaGradient(0, {x=0, y=0})")
        .unwrap();
    assert_alphas(&env, 1, &[(0.0, 0.8), (100.0, 0.8)]);
}

#[test]
fn has_alpha_gradient_reads_the_state_and_not_the_vectors() {
    let env = env_with(LIST);
    env.exec(
        r#"
        assert(not FadeList:HasAlphaGradient())
        FadeList:SetAlphaGradient(0, {x=0, y=0})
        assert(FadeList:HasAlphaGradient())
        FadeList:ClearAlphaGradient()
        assert(not FadeList:HasAlphaGradient())
        FadeList:SetAlphaGradient(5, {x=0, y=9})
        assert(FadeList:HasAlphaGradient())
        "#,
    )
    .unwrap();
}
