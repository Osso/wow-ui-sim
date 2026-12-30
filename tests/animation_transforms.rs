//! A1 supplied transform state and Translation presentation offsets.
//! Geometry, easing and restoration are simulator policy, not native parity.
use wow_ui_sim::LayoutRect;
use wow_ui_sim::layout::compute_frame_rect;
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

fn new_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        function near(actual, expected)
            assert(type(actual) == 'number', 'expected numeric value, got ' .. tostring(actual))
            assert(math.abs(actual - expected) < 0.00001,
                tostring(actual) .. ' differs from ' .. tostring(expected))
        end
        function pair(x, y, expectedX, expectedY)
            near(x, expectedX)
            near(y, expectedY)
        end
        function origin(animation, point, x, y)
            assert(select('#', animation:GetOrigin()) == 3)
            local actualPoint, actualX, actualY = animation:GetOrigin()
            assert(actualPoint == point)
            pair(actualX, actualY, x, y)
        end
        owner = CreateFrame('Frame', 'A1Owner', UIParent)
        owner:SetSize(120, 80)
        owner:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 100, -100)
        owner.Icon = owner:CreateTexture('A1Icon')
        owner.Icon:SetSize(20, 30)
        owner.Icon:SetPoint('TOPLEFT', owner, 'TOPLEFT', 40, -30)
        owner.Other = owner:CreateTexture('A1Other')
        owner.Other:SetSize(10, 15)
        owner.Other:SetPoint('TOPLEFT', owner, 'TOPLEFT', 70, -30)
        group = owner:CreateAnimationGroup()
        group:SetLooping('NONE')
        "#,
    )
    .unwrap();
    env
}

fn frame_rect(env: &WowLuaEnv, name: &str) -> LayoutRect {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(name).unwrap();
    compute_frame_rect(&state.widgets, id, 1024.0, 768.0)
}

/// The layout keeps `baseline`; the region is drawn moved by the animation
/// offsets `dx` and `dy`: y points up, screen y points down.
fn assert_shift(env: &WowLuaEnv, name: &str, baseline: LayoutRect, dx: f32, dy: f32) {
    assert_eq!(frame_rect(env, name), baseline, "{name}: layout");
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(name).unwrap();
    let [x, y] = state.widgets.drawn_offset(id);
    assert!((x - dx).abs() < 0.0001, "{name}: drawn x offset {x}");
    assert!((y + dy).abs() < 0.0001, "{name}: drawn y offset {y}");
}

fn load_xml(env: &WowLuaEnv, xml: &str) {
    let addon = tempfile::tempdir().unwrap();
    std::fs::write(
        addon.path().join("A1Stage.toc"),
        "## Title: A1Stage\nA1Stage.xml\n",
    )
    .unwrap();
    std::fs::write(addon.path().join("A1Stage.xml"), xml).unwrap();
    load_addon(&env.loader_env(), &addon.path().join("A1Stage.toc")).unwrap();
}

#[test]
fn a1_translation_offset_round_trips() {
    let env = new_env();
    env.exec(
        r#"
        local move = group:CreateAnimation('Translation')
        local other = group:CreateAnimation('Translation')
        move:SetOffset(-350, 12)
        other:SetOffset(9, -4)
        assert(select('#', move:GetOffset()) == 2)
        local x, y = move:GetOffset()
        pair(x, y, -350, 12)
        move:SetOffset(7.5, -18.25)
        x, y = move:GetOffset()
        pair(x, y, 7.5, -18.25)
        x, y = other:GetOffset()
        pair(x, y, 9, -4)
        "#,
    )
    .unwrap();
}

#[test]
fn a1_scale_pairs_and_origin_round_trip() {
    let env = new_env();
    env.exec(
        r#"
        local scale = group:CreateAnimation('Scale')
        local other = group:CreateAnimation('Scale')
        scale:SetScaleFrom(0.15, 1)
        scale:SetScaleTo(0.2, 2)
        scale:SetOrigin('LEFT', -3, 4)
        other:SetScaleFrom(3, 4)
        other:SetOrigin('RIGHT', 5, -6)
        assert(select('#', scale:GetScaleFrom()) == 2)
        local x, y = scale:GetScaleFrom()
        pair(x, y, 0.15, 1)
        assert(select('#', scale:GetScaleTo()) == 2)
        x, y = scale:GetScaleTo()
        pair(x, y, 0.2, 2)
        origin(scale, 'LEFT', -3, 4)
        scale:SetScaleFrom(0.5, 0.75)
        scale:SetScaleTo(1.25, 1.5)
        x, y = scale:GetScaleFrom()
        pair(x, y, 0.5, 0.75)
        x, y = scale:GetScaleTo()
        pair(x, y, 1.25, 1.5)
        x, y = other:GetScaleFrom()
        pair(x, y, 3, 4)
        origin(other, 'RIGHT', 5, -6)

        -- SetScale selects the other mode of the same storage. It must not
        -- invoke the scalar Frame:SetScale on the animation wrapper.
        scale:SetScale(2, 3)
        assert(select('#', scale:GetScale()) == 2)
        x, y = scale:GetScale()
        pair(x, y, 2, 3)
        near(owner:GetScale(), 1)
        x, y = scale:GetScaleFrom()
        pair(x, y, 0, 0)
        x, y = scale:GetScaleTo()
        pair(x, y, 0, 0)
        "#,
    )
    .unwrap();
}

#[test]
fn a1_rotation_units_and_origin_round_trip() {
    let env = new_env();
    env.exec(
        r#"
        local turn = group:CreateAnimation('Rotation')
        local other = group:CreateAnimation('Rotation')
        turn:SetDegrees(-270)
        turn:SetOrigin('BOTTOMRIGHT', -8, 6)
        other:SetDegrees(45)
        other:SetOrigin('CENTER', 1, 2)
        near(turn:GetDegrees(), -270)
        near(turn:GetRadians(), -1.5 * math.pi)
        origin(turn, 'BOTTOMRIGHT', -8, 6)
        turn:SetRadians(2.5 * math.pi)
        near(turn:GetRadians(), 2.5 * math.pi)
        near(turn:GetDegrees(), 450)
        turn:SetOrigin('TOPLEFT', 3, -4)
        origin(turn, 'TOPLEFT', 3, -4)
        near(other:GetDegrees(), 45)
        near(other:GetRadians(), math.pi / 4)
        origin(other, 'CENTER', 1, 2)
        "#,
    )
    .unwrap();
}

#[test]
fn a1_xml_transform_values_reach_queries() {
    let env = new_env();
    load_xml(
        &env,
        r#"<Ui><Frame name="A1XmlOwner" parent="UIParent">
        <Animations><AnimationGroup parentKey="Motion">
            <Translation parentKey="Move" offsetX="-350" offsetY="12" duration="2"/>
            <Scale parentKey="Grow" scaleX="2" scaleY="3" fromScaleX="0.15"
                fromScaleY="1" toScaleX="0.2" toScaleY="2" duration="2">
                <Origin point="LEFT" x="-3" y="4"/>
            </Scale>
            <Rotation parentKey="Turn" degrees="-180" duration="2">
                <Origin point="BOTTOMRIGHT" x="5" y="-6"/>
            </Rotation>
        </AnimationGroup></Animations></Frame></Ui>"#,
    );
    env.exec(
        r#"
        local motion = A1XmlOwner.Motion
        local x, y = motion.Move:GetOffset()
        pair(x, y, -350, 12)
        x, y = motion.Grow:GetScaleFrom()
        pair(x, y, 0.15, 1)
        x, y = motion.Grow:GetScaleTo()
        pair(x, y, 0.2, 2)
        x, y = motion.Grow:GetScale()
        pair(x, y, 0, 0)
        origin(motion.Grow, 'LEFT', -3, 4)
        near(motion.Turn:GetDegrees(), -180)
        near(motion.Turn:GetRadians(), -math.pi)
        origin(motion.Turn, 'BOTTOMRIGHT', 5, -6)
        "#,
    )
    .unwrap();
}

#[test]
fn a1_translation_ticks_restore_and_replay() {
    let env = new_env();
    env.exec(
        r#"
        move = group:CreateAnimation('Translation')
        move:SetChildKey('Icon')
        move:SetOffset(-40, 20)
        move:SetDuration(2)
        move:SetSmoothing('NONE')
        group:SetToFinalAlpha(true) -- alpha-only flag, not retain-translation
        assert(move:GetTarget() == owner.Icon)
        "#,
    )
    .unwrap();
    let icon = frame_rect(&env, "A1Icon");
    let owner = frame_rect(&env, "A1Owner");
    let other = frame_rect(&env, "A1Other");
    env.exec("group:Play()").unwrap();
    assert_shift(&env, "A1Icon", icon, 0.0, 0.0);
    env.fire_on_update(1.0).unwrap();
    assert_shift(&env, "A1Icon", icon, -20.0, 10.0);
    assert_shift(&env, "A1Owner", owner, 0.0, 0.0);
    assert_shift(&env, "A1Other", other, 0.0, 0.0);
    env.exec("group:Pause()").unwrap();
    env.fire_on_update(0.25).unwrap();
    assert_shift(&env, "A1Icon", icon, -20.0, 10.0);
    env.exec("group:Play()").unwrap();
    env.fire_on_update(0.5).unwrap();
    assert_shift(&env, "A1Icon", icon, -30.0, 15.0);
    env.exec("group:Stop()").unwrap();
    assert_shift(&env, "A1Icon", icon, 0.0, 0.0);
    let replay = frame_rect(&env, "A1Icon");
    env.exec("group:Play()").unwrap();
    env.fire_on_update(0.5).unwrap();
    assert_shift(&env, "A1Icon", replay, -10.0, 5.0);
    env.fire_on_update(1.5).unwrap();
    env.exec("assert(group:IsDone())").unwrap();
    assert_shift(&env, "A1Icon", replay, 0.0, 0.0);
}

#[test]
fn a1_translation_xml_out_moves_only_declared_child() {
    let env = new_env();
    // Literal public CatalogShop tag (Retail line335); only its surrounding scene
    // is reduced. This is not a claim that the full vendor template was executed.
    load_xml(
        &env,
        r#"<Ui><Frame name="A1GlowOwner" parent="UIParent">
        <Size x="120" y="80"/>
        <Anchors><Anchor point="TOPLEFT" relativeTo="UIParent" relativePoint="TOPLEFT" x="100" y="-100"/></Anchors>
        <Layers><Layer level="ARTWORK"><Texture name="A1Glow" parentKey="Glow1">
            <Size x="20" y="30"/>
            <Anchors><Anchor point="TOPLEFT" x="40" y="-30"/></Anchors>
        </Texture></Layer></Layers>
        <Animations><AnimationGroup parentKey="Motion" setToFinalAlpha="true">
            <Translation childKey="Glow1" duration="0.75" order="1" smoothing="OUT" offsetX="-350" offsetY="0"/>
        </AnimationGroup></Animations></Frame></Ui>"#,
    );
    let glow = frame_rect(&env, "A1Glow");
    let owner = frame_rect(&env, "A1GlowOwner");
    env.exec("A1GlowOwner.Motion:Play()").unwrap();
    env.fire_on_update(0.375).unwrap();
    // VERIFIED (clean-room 257): OUT is sin(progress * pi / 2).
    assert_shift(&env, "A1Glow", glow, -247.487_37, 0.0);
    assert_shift(&env, "A1GlowOwner", owner, 0.0, 0.0);
    env.fire_on_update(0.375).unwrap();
    env.exec("assert(A1GlowOwner.Motion:IsDone())").unwrap();
    assert_shift(&env, "A1Glow", glow, 0.0, 0.0);
}

#[test]
fn a1_translation_goes_on_when_the_owner_is_hidden() {
    let env = new_env();
    env.exec(
        r#"
        move = group:CreateAnimation('Translation')
        move:SetOffset(24, -16)
        move:SetDuration(2)
        move:SetSmoothing('NONE')
        assert(move:GetTarget() == owner)
        "#,
    )
    .unwrap();
    let owner = frame_rect(&env, "A1Owner");
    env.exec("group:Play()").unwrap();
    env.fire_on_update(1.0).unwrap();
    assert_shift(&env, "A1Owner", owner, 12.0, -8.0);
    env.exec("owner:Hide(); assert(group:IsPlaying())").unwrap();
    assert_shift(&env, "A1Owner", owner, 12.0, -8.0);
    env.fire_on_update(0.5).unwrap();
    assert_shift(&env, "A1Owner", owner, 18.0, -12.0);
}

/// VERIFIED (clean-room 132): positive y moves up, at the effective scale of the
/// region itself; a frame passes the translation to its regions and children.
#[test]
fn translation_moves_up_at_the_effective_scale_of_each_region() {
    let env = new_env();
    env.exec(
        r#"
        owner:SetScale(0.5)
        local big = CreateFrame('Frame', 'A1Big', owner)
        big:SetSize(10, 10)
        big:SetScale(4)
        big:SetPoint('TOPLEFT', owner, 'TOPLEFT', 0, 0)
        local move = group:CreateAnimation('Translation')
        move:SetOffset(10, 20)
        move:SetDuration(2)
        "#,
    )
    .unwrap();
    let names = ["A1Owner", "A1Icon", "A1Big"];
    let before = names.map(|name| frame_rect(&env, name));
    env.exec("group:Play()").unwrap();
    env.fire_on_update(1.0).unwrap();
    assert_shift(&env, "A1Owner", before[0], 2.5, 5.0);
    assert_shift(&env, "A1Icon", before[1], 2.5, 5.0);
    assert_shift(&env, "A1Big", before[2], 10.0, 20.0);
}

/// VERIFIED (clean-room 132): a frame passes the translation to its children, each
/// at its own effective scale. The anchors do not matter, because only the drawing
/// moves: `Free` is anchored to UIParent.
#[test]
fn translation_reaches_a_child_anchored_elsewhere() {
    let env = new_env();
    env.exec(
        r#"
        local free = CreateFrame('Frame', 'A1Free', owner)
        free:SetSize(10, 10)
        free:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 300, -300)
        local child = CreateFrame('Frame', 'A1FreeChild', free)
        child:SetSize(10, 10)
        child:SetScale(2)
        child:SetPoint('TOPLEFT', free, 'TOPLEFT', 0, 0)
        local move = group:CreateAnimation('Translation')
        move:SetOffset(10, 20)
        move:SetDuration(2)
        "#,
    )
    .unwrap();
    let names = ["A1Free", "A1FreeChild"];
    let before = names.map(|name| frame_rect(&env, name));
    env.exec("group:Play()").unwrap();
    env.fire_on_update(1.0).unwrap();
    assert_shift(&env, "A1Free", before[0], 5.0, 10.0);
    assert_shift(&env, "A1FreeChild", before[1], 10.0, 20.0);
}

/// VERIFIED (clean-room 132): a later order applies nothing while an earlier one
/// plays, and a finished order keeps its final values.
#[test]
fn translation_orders_add_up() {
    let env = new_env();
    env.exec(
        r#"
        local first = group:CreateAnimation('Translation')
        first:SetOffset(10, 0)
        first:SetDuration(1)
        local second = group:CreateAnimation('Translation')
        second:SetOrder(2)
        second:SetOffset(0, 20)
        second:SetDuration(1)
        "#,
    )
    .unwrap();
    let owner = frame_rect(&env, "A1Owner");
    env.exec("group:Play()").unwrap();
    env.fire_on_update(0.5).unwrap();
    assert_shift(&env, "A1Owner", owner, 5.0, 0.0);
    env.fire_on_update(1.0).unwrap();
    assert_shift(&env, "A1Owner", owner, 10.0, 10.0);
}

#[test]
fn finished_alpha_order_keeps_its_final_value() {
    let env = new_env();
    env.exec(
        r#"
        for index, key in ipairs({'Icon', 'Other'}) do
            local fade = group:CreateAnimation('Alpha')
            fade:SetOrder(index)
            fade:SetChildKey(key)
            fade:SetFromAlpha(1)
            fade:SetToAlpha(0.2)
            fade:SetDuration(1)
        end
        group:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec("near(owner.Icon:GetAlpha(), 0.6); near(owner.Other:GetAlpha(), 1)")
        .unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec("near(owner.Icon:GetAlpha(), 0.2); near(owner.Other:GetAlpha(), 0.6)")
        .unwrap();
}

#[test]
fn later_color_and_flipbook_orders_wait_for_their_turn() {
    let env = new_env();
    env.exec(
        r#"
        owner.Icon:SetTexCoord(0, 1, 0, 1)
        local wait = group:CreateAnimation('Animation')
        wait:SetDuration(1)
        local color = group:CreateAnimation('VertexColor')
        color:SetStartColor({ r = 1, g = 0, b = 0, a = 1 })
        color:SetEndColor({ r = 0, g = 0, b = 1, a = 1 })
        local book = group:CreateAnimation('FlipBook')
        book:SetFlipBookRows(2)
        book:SetFlipBookColumns(2)
        book:SetFlipBookFrames(4)
        for _, animation in ipairs({ color, book }) do
            animation:SetOrder(2)
            animation:SetChildKey('Icon')
            animation:SetDuration(1)
        end
        group:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        local r, g, b = owner.Icon:GetVertexColor()
        near(r, 1); near(g, 1); near(b, 1)
        local left, top, _, _, _, _, right, bottom = owner.Icon:GetTexCoord()
        pair(left, top, 0, 0); pair(right, bottom, 1, 1)
        "#,
    )
    .unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec(
        r#"
        local left, top, _, _, _, _, right, bottom = owner.Icon:GetTexCoord()
        pair(left, top, 0, 0.5); pair(right, bottom, 0.5, 1)
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean-room 140): one storage with a mode, for both Scale types.
#[test]
fn scale_getters_follow_the_mode() {
    let env = new_env();
    env.exec(
        r#"
        local S, A, B, I, Z = { 2, 3 }, { 0.5, 0.75 }, { 1.25, 1.5 }, { 1, 1 }, { 0, 0 }
        local function plain(anim) anim:SetScale(unpack(S)) end
        local function from(anim) anim:SetScaleFrom(unpack(A)) end
        local function to(anim) anim:SetScaleTo(unpack(B)) end
        -- Calls on a fresh animation, then GetScale, GetScaleFrom, GetScaleTo.
        local rows = {
            { {}, I, Z, Z },
            { { plain }, S, Z, Z },
            { { from }, Z, A, I },
            { { to }, Z, I, B },
            { { from, to }, Z, A, B },
            { { plain, from }, Z, A, S },
            { { plain, to }, Z, I, B },
            { { from, to, plain }, S, Z, Z },
        }
        for _, kind in ipairs({ 'Scale', 'LineScale' }) do
            for _, row in ipairs(rows) do
                local anim = group:CreateAnimation(kind)
                for _, call in ipairs(row[1]) do call(anim) end
                for index, name in ipairs({ 'GetScale', 'GetScaleFrom', 'GetScaleTo' }) do
                    assert(select('#', anim[name](anim)) == 2, name)
                    local x, y = anim[name](anim)
                    pair(x, y, unpack(row[index + 1]))
                end
            end
        end
        local anim = group:CreateAnimation('Scale')
        anim:SetScale(0, -4)
        local x, y = anim:GetScale()
        pair(x, y, 0.001, 0.001)
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean-room 140): the attribute table of XML `Scale`.
#[test]
fn scale_xml_attributes_follow_the_native_table() {
    let env = new_env();
    load_xml(
        &env,
        r#"<Ui><Frame name="A1ScaleXml" parent="UIParent">
        <Animations><AnimationGroup parentKey="Motion">
            <Scale parentKey="PlainX" scaleX="2"/>
            <Scale parentKey="PlainY" scaleY="2"/>
            <Scale parentKey="FromX" fromScaleX="2"/>
            <Scale parentKey="ToX" toScaleX="2"/>
            <Scale parentKey="Both" fromScaleX="2" toScaleX="3"/>
            <Scale parentKey="Mixed" toScaleX="3" scaleX="2" scaleY="4"/>
        </AnimationGroup></Animations></Frame></Ui>"#,
    );
    env.exec(
        r#"
        local motion = A1ScaleXml.Motion
        local function check(name, getter, x, y)
            local actualX, actualY = motion[name][getter](motion[name])
            pair(actualX, actualY, x, y)
        end
        check('PlainX', 'GetScale', 2, 0.001)
        check('PlainY', 'GetScale', 0.001, 2)
        check('FromX', 'GetScaleFrom', 2, 0.001)
        check('FromX', 'GetScaleTo', 1, 1)
        check('ToX', 'GetScaleFrom', 1, 1)
        check('ToX', 'GetScaleTo', 2, 0.001)
        check('Both', 'GetScaleFrom', 2, 0.001)
        check('Both', 'GetScaleTo', 3, 0.001)
        check('Mixed', 'GetScaleFrom', 1, 1)
        check('Mixed', 'GetScaleTo', 3, 4)
        "#,
    )
    .unwrap();
}

/// Factors of screen x and y with which a 20x30 quad of the child is drawn.
fn drawn_factors(env: &WowLuaEnv, key: &str) -> [f32; 2] {
    let state = env.state().borrow();
    let owner = state.widgets.get_id_by_name("A1Owner").unwrap();
    let id = state.widgets.get(owner).unwrap().children_keys[key];
    let quad = [[0.0, 0.0], [20.0, 0.0], [20.0, 30.0], [0.0, 30.0]];
    let map = state.widgets.drawn_transform(id, quad).unwrap();
    let [left, top] = map.apply(quad[0]);
    let [right, bottom] = map.apply(quad[2]);
    [(right - left) / 20.0, (bottom - top) / 30.0]
}

/// VERIFIED (clean-room 140): factors of successive orders multiply on a
/// texture; a FontString takes the current X factor only.
/// Clean-room 257: an order that starts without time left makes no step yet.
#[test]
fn scale_factors_of_successive_orders_multiply() {
    let env = new_env();
    env.exec(
        r#"
        owner.Label = owner:CreateFontString('A1Label', 'OVERLAY')
        for _, key in ipairs({ 'Icon', 'Label' }) do
            for order, factors in ipairs({ { 1.5, 3 }, { 0.667, 4 } }) do
                local scale = group:CreateAnimation('Scale')
                scale:SetChildKey(key)
                scale:SetOrder(order)
                scale:SetScale(unpack(factors))
                scale:SetDuration(1)
            end
        end
        group:Play()
        "#,
    )
    .unwrap();
    for (tick, icon, label) in [(1.0, [1.5, 3.0], 1.5), (0.5, [1.25025, 7.5], 0.8335)] {
        env.fire_on_update(tick).unwrap();
        for (key, expected) in [("Icon", icon), ("Label", [label; 2])] {
            let actual = drawn_factors(&env, key);
            for axis in 0..2 {
                assert!(
                    (actual[axis] - expected[axis]).abs() < 0.0001,
                    "{key} {actual:?}"
                );
            }
        }
    }
}

/// Two Translations of `owner.Icon`: 10 right in order 1, 20 up in order 2.
fn two_order_translation(env: &WowLuaEnv) {
    env.exec(
        r#"
        first = group:CreateAnimation('Translation')
        second = group:CreateAnimation('Translation')
        for order, animation in ipairs({ first, second }) do
            animation:SetChildKey('Icon')
            animation:SetOrder(order)
            animation:SetDuration(1)
        end
        first:SetOffset(10, 0)
        second:SetOffset(0, 20)
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean-room 136): reverse play starts at the highest order with every
/// stored progress 1; a lower order applies nothing while order 2 plays back.
#[test]
fn reverse_play_unwinds_from_the_highest_order() {
    let env = new_env();
    let icon = frame_rect(&env, "A1Icon");
    two_order_translation(&env);
    env.exec(
        r#"
        group:Play(true)
        near(first:GetProgress(), 1)
        near(second:GetProgress(), 1)
        "#,
    )
    .unwrap();
    assert_shift(&env, "A1Icon", icon, 0.0, 20.0);
    for (tick, dx, dy) in [(0.5, 0.0, 10.0), (1.0, 5.0, 0.0), (1.0, 0.0, 0.0)] {
        env.fire_on_update(tick).unwrap();
        assert_shift(&env, "A1Icon", icon, dx, dy);
    }
}

/// VERIFIED (clean-room 136): an order that reverse play has not reached writes
/// no alpha.
#[test]
fn reverse_alpha_of_a_lower_order_does_not_apply() {
    let env = new_env();
    env.exec(
        r#"
        for order, key in ipairs({ 'Icon', 'Other' }) do
            local fade = group:CreateAnimation('Alpha')
            fade:SetChildKey(key)
            fade:SetOrder(order)
            fade:SetDuration(1)
            fade:SetFromAlpha(0.2)
            fade:SetToAlpha(0.6)
        end
        group:Play(true)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec("near(owner.Icon:GetAlpha(), 1); near(owner.Other:GetAlpha(), 0.4)")
        .unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec("near(owner.Icon:GetAlpha(), 0.4); near(owner.Other:GetAlpha(), 0.2)")
        .unwrap();
}

/// VERIFIED (clean-room 157): the last sampled cell stays after a stop during the
/// FlipBook order, after its end and while an earlier order plays again.
/// VERIFIED (clean-room 257): an order samples its end before the next cycle.
#[test]
fn flipbook_cell_of_a_later_order_stays_until_its_next_sample() {
    let env = new_env();
    env.exec(
        r#"
        owner.Icon:SetTexture('Interface/Icons/INV_Misc_QuestionMark')
        local wait = group:CreateAnimation('Alpha')
        wait:SetChildKey('Icon')
        wait:SetDuration(1)
        wait:SetFromAlpha(1)
        wait:SetToAlpha(1)
        local flip = group:CreateAnimation('FlipBook')
        flip:SetChildKey('Icon')
        flip:SetOrder(2)
        flip:SetFlipBookRows(2)
        flip:SetFlipBookColumns(2)
        flip:SetFlipBookFrames(4)
        flip:SetDuration(1)
        function cell(left, top)
            local ulx, uly = owner.Icon:GetTexCoord()
            pair(ulx, uly, left, top)
        end
        group:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(1.3).unwrap();
    env.exec("cell(0.5, 0); group:Stop(); cell(0.5, 0); group:Play(); cell(0.5, 0)")
        .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec("cell(0.5, 0)").unwrap();
    env.fire_on_update(2.0).unwrap();
    env.exec(
        r#"
        assert(not group:IsPlaying()); cell(0.5, 0.5)
        group:Stop(); cell(0.5, 0.5)
        group:SetLooping('REPEAT'); group:Play(); cell(0.5, 0.5)
        "#,
    )
    .unwrap();
    env.fire_on_update(1.6).unwrap();
    env.exec("cell(0, 0.5)").unwrap();
    env.fire_on_update(0.7).unwrap();
    env.exec("assert(group:IsPlaying()); cell(0.5, 0.5)")
        .unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec("cell(0.5, 0)").unwrap();
}

/// VERIFIED (clean-room 157): on one target the order that reverse play is in
/// samples alone, also while its delay keeps it from writing. A texture holds alpha
/// as a byte; each expected value is a whole number of 255ths.
#[test]
fn reverse_alpha_on_one_target_takes_only_the_current_order() {
    let env = new_env();
    env.exec(
        r#"
        for order, range in ipairs({ { 0, 0.4 }, { 0, 0.8 } }) do
            local fade = group:CreateAnimation('Alpha')
            fade:SetChildKey('Icon')
            fade:SetOrder(order)
            fade:SetDuration(1)
            fade:SetFromAlpha(range[1])
            fade:SetToAlpha(range[2])
            if order == 2 then fade:SetEndDelay(0.5) end
        end
        group:Play(true)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.25).unwrap();
    env.exec("near(owner.Icon:GetAlpha(), 1)").unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec("near(owner.Icon:GetAlpha(), 0.6)").unwrap();
    env.fire_on_update(1.25).unwrap();
    env.exec("near(owner.Icon:GetAlpha(), 0.2)").unwrap();
}

fn line_length_factor(env: &WowLuaEnv) -> f32 {
    let state = env.state().borrow();
    let owner = state.widgets.get_id_by_name("A1Owner").unwrap();
    let line = state.widgets.get(owner).unwrap().children_keys["Line"];
    state.widgets.get(line).unwrap().line_presentation.scale[0]
}

/// VERIFIED (clean-room 136): `REPEAT` sets all orders back in each cycle and the
/// time that is left goes into the new one; Translation and Line animations draw.
#[test]
fn repeat_sets_all_orders_back_and_keeps_drawing() {
    let env = new_env();
    let icon = frame_rect(&env, "A1Icon");
    two_order_translation(&env);
    env.exec(
        r#"
        owner.Line = owner:CreateLine()
        owner.Line:SetStartPoint('CENTER', owner)
        owner.Line:SetEndPoint('TOPRIGHT', owner)
        local grow = group:CreateAnimation('LineScale')
        grow:SetChildKey('Line')
        grow:SetOrder(1)
        grow:SetDuration(1)
        grow:SetScaleFrom(1, 1)
        grow:SetScaleTo(3, 1)
        group:SetLooping('REPEAT')
        group:Play()
        "#,
    )
    .unwrap();
    for (tick, dx, dy, length) in [(0.5, 5.0, 0.0, 2.0), (1.0, 10.0, 10.0, 3.0)] {
        env.fire_on_update(tick).unwrap();
        assert_shift(&env, "A1Icon", icon, dx, dy);
        assert!((line_length_factor(&env) - length).abs() < 0.0001);
    }
    env.fire_on_update(0.75).unwrap();
    env.exec("near(first:GetProgress(), 0.25); near(second:GetProgress(), 0)")
        .unwrap();
    assert_shift(&env, "A1Icon", icon, 2.5, 0.0);
    assert!((line_length_factor(&env) - 1.5).abs() < 0.0001);
    env.exec("group:Stop()").unwrap();
    assert_shift(&env, "A1Icon", icon, 0.0, 0.0);
}

/// VERIFIED (clean-room 136): without an atlas the cells come from the whole
/// file, and the last sampled cell stays after a stop and after the end.
#[test]
fn flipbook_cells_come_from_the_whole_file_and_stay() {
    let env = new_env();
    env.exec(
        r#"
        owner.Icon:SetTexture('Interface/Icons/INV_Misc_QuestionMark')
        owner.Icon:SetTexCoord(0.5, 0.75, 0.5, 0.75)
        local flip = group:CreateAnimation('FlipBook')
        flip:SetChildKey('Icon')
        flip:SetFlipBookRows(2)
        flip:SetFlipBookColumns(2)
        flip:SetFlipBookFrames(4)
        flip:SetDuration(1)
        function cell(left, top)
            local ulx, uly, _, _, _, _, lrx, lry = owner.Icon:GetTexCoord()
            pair(ulx, uly, left, top)
            pair(lrx, lry, left + 0.5, top + 0.5)
        end
        group:Play()
        cell(0, 0)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.3).unwrap();
    env.exec("cell(0.5, 0)").unwrap();
    env.fire_on_update(0.3).unwrap();
    env.exec("cell(0, 0.5); group:Stop(); cell(0, 0.5); group:Play(); cell(0, 0)")
        .unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec("assert(not group:IsPlaying()); cell(0.5, 0.5)")
        .unwrap();
}

/// wowless `uiobjects.yaml` lists these methods on the type, for every client product.
#[test]
fn transform_methods_are_on_the_type_and_not_on_the_object() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local group = CreateFrame('Frame'):CreateAnimationGroup()
        local path = group:CreateAnimation('Path')
        local function check(object, names)
            local index = getmetatable(object).__index
            for _, name in ipairs(names) do
                local label = object:GetObjectType() .. ':' .. name
                assert(type(index[name]) == 'function', label .. ' is not on the type')
                assert(rawget(object, name) == nil, label .. ' is on the object')
            end
        end
        for _, kind in ipairs({ 'Translation', 'LineTranslation', 'TextureCoordTranslation' }) do
            check(group:CreateAnimation(kind), { 'SetOffset', 'GetOffset' })
        end
        for _, kind in ipairs({ 'Scale', 'LineScale' }) do
            check(group:CreateAnimation(kind), { 'GetScale', 'GetScaleFrom', 'GetScaleTo', 'GetOrigin' })
        end
        check(group:CreateAnimation('Rotation'), { 'GetDegrees', 'GetRadians', 'GetOrigin' })
        check(path, { 'CreateControlPoint', 'GetControlPoints', 'GetMaxControlPointOrder', 'GetCurveType' })
        check(path:CreateControlPoint(), { 'GetOffset', 'GetOrder' })
        assert(getmetatable(group:CreateAnimation('Alpha')).__index.GetOffset == nil)
        assert(getmetatable(CreateFrame('Frame')).__index.GetControlPoints == nil)
        "#,
    )
    .unwrap();
}
