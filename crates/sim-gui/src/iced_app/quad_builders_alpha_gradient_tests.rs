use super::*;
use wow_ui_sim::render::QuadVertex;

fn render_gradient_frame(frame: &wow_ui_sim::widget::Frame) -> QuadBatch {
    let mut batch = QuadBatch::new();
    let mut fonts = WowFontSystem::new_without_casc();
    let mut atlas = GlyphAtlas::new();
    emit_widget_text_quads(
        &mut WidgetTextRenderer {
            batch: &mut batch,
            font_sys: &mut fonts,
            glyph_atlas: &mut atlas,
        },
        frame,
        WidgetTextLayout {
            text: frame.text.as_deref().unwrap(),
            bounds: Rectangle::new(Point::ORIGIN, Size::new(200.0, 600.0)),
            justify_h: wow_ui_sim::widget::TextJustify::Left,
            justify_v: wow_ui_sim::widget::TextJustify::Left,
            word_wrap: true,
            max_lines: 0,
            alpha: 0.5,
        },
    );
    batch
}

fn glyph_alphas(batch: &QuadBatch) -> Vec<f32> {
    batch
        .vertices
        .chunks_exact(4)
        .filter(|q| q[0].tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|q| q[0].color[3])
        .collect()
}

/// Alpha bytes of the left and the right edge of a quad.
fn edge_bytes(quad: &[QuadVertex]) -> [i32; 2] {
    let [top_left, top_right, bottom_right, bottom_left] =
        [0, 1, 2, 3].map(|corner| (quad[corner].color[3] * 255.0).round() as i32);
    assert_eq!([top_left, top_right], [bottom_left, bottom_right]);
    [top_left, top_right]
}

/// The example of answer 447: start 10, length 5, full text alpha.
#[test]
fn each_letter_falls_by_two_steps_of_the_text_alpha() {
    let gradient = wow_ui_sim::widget::AlphaGradient {
        start: 10,
        length: 5,
    };
    let edges = |letter| {
        gradient
            .edge_alphas(letter, 1.0)
            .map(|alpha| (alpha * 255.0).round())
    };
    assert_eq!(edges(9), [255.0, 255.0]);
    assert_eq!(edges(10), [255.0, 204.0]);
    assert_eq!(edges(11), [153.0, 102.0]);
    assert_eq!(edges(12), [51.0, 0.0]);
    assert_eq!(edges(13), [0.0, 0.0]);
    assert_eq!(edges(15), [0.0, 0.0]);
}

/// A length above the alpha byte gives a step of 0: no fade, then a cut.
#[test]
fn a_length_above_the_alpha_cuts_the_text_at_the_end() {
    let gradient = wow_ui_sim::widget::AlphaGradient {
        start: 0,
        length: 300,
    };
    assert_eq!(gradient.edge_alphas(299, 1.0), [1.0, 1.0]);
    assert_eq!(gradient.edge_alphas(300, 1.0), [0.0, 0.0]);
}

#[test]
fn fontstring_gradient_wraps_multiplies_alpha_replaces_and_clears() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        T4Description = CreateFrame('Frame'):CreateFontString('T4Description')
        T4Description:SetSize(200, 600)
        T4Description:SetText(string.rep('H', 80))
        T4Description:SetTextColor(1, 0.25, 0.5, 0.8)
        T4Description:SetAlphaGradient(0, 30)
    "#,
    )
    .unwrap();
    let render = || {
        let state = env.state().borrow();
        let id = state.widgets.get_id_by_name("T4Description").unwrap();
        render_gradient_frame(state.widgets.get(id).unwrap())
    };
    let first = render();
    let alphas = glyph_alphas(&first);
    assert_eq!(alphas.len(), 80, "all wrapped glyphs must exist");
    for (index, alpha) in alphas.iter().enumerate() {
        let expected = (102 - 6 * index as i32).max(0) as f32 / 255.0;
        assert!(
            (alpha - expected).abs() < 0.0001,
            "glyph {index}: {alpha} != {expected}"
        );
    }
    env.exec("T4Description:SetAlphaGradient(80, 30)").unwrap();
    let complete = render();
    assert!(
        glyph_alphas(&complete)
            .iter()
            .all(|a| (*a - 0.4).abs() < 0.0001)
    );
    let refused: bool = env
        .eval("return not pcall(T4Description.SetAlphaGradient, T4Description, 0, 0)")
        .unwrap();
    assert_eq!(refused, !cfg!(feature = "client-wrath"));
    assert_eq!(
        glyph_alphas(&render()),
        glyph_alphas(&complete),
        "a length of 0 hides no text"
    );
    env.exec("T4Description:ClearAlphaGradient()").unwrap();
    assert_eq!(
        glyph_alphas(&render()),
        glyph_alphas(&complete),
        "clear restores ordinary text alpha"
    );
    assert_eq!(
        first
            .vertices
            .iter()
            .map(|v| v.position)
            .collect::<Vec<_>>(),
        complete
            .vertices
            .iter()
            .map(|v| v.position)
            .collect::<Vec<_>>(),
        "gradient cannot move text"
    );
}

#[test]
fn fontstring_gradient_counts_unicode_and_space_but_no_line_break() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        T4Unicode = CreateFrame('Frame'):CreateFontString('T4Unicode')
        T4Unicode:SetSize(200, 600)
        T4Unicode:SetText('Hé H\nH')
        T4Unicode:SetAlphaGradient(0, 10)
    "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("T4Unicode").unwrap();
    let batch = render_gradient_frame(state.widgets.get(id).unwrap());
    let alphas = glyph_alphas(&batch);
    // Letters 0, 1, 3 and 4 of 128 with a step of 12.
    let expected = [128.0, 104.0, 56.0, 32.0].map(|byte: f32| byte / 255.0);
    assert_eq!(alphas, expected);
}

#[test]
fn fontstring_gradient_continues_across_color_segments_and_paint_passes() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        T4Styled = CreateFrame('Frame'):CreateFontString('T4Styled')
        T4Styled:SetSize(200, 600)
        T4Styled:SetText('HHHH')
        T4Styled:SetShadowColor(0, 0, 0, 0.4)
        T4Styled:SetShadowOffset(1, -1)
        T4Styled:SetFont('Fonts/FRIZQT__.TTF', 12, 'OUTLINE')
        T4Styled:SetAlphaGradient(0, 8)
    "#,
    )
    .unwrap();
    {
        // Feed the renderer's existing colored-segment representation directly.
        let mut state = env.state().borrow_mut();
        let id = state.widgets.get_id_by_name("T4Styled").unwrap();
        state.widgets.get_mut(id).unwrap().text_segments = vec![
            wow_ui_sim::widget::TextSegment {
                text: "HH".to_string(),
                color: Some(wow_ui_sim::widget::Color::new(1.0, 0.0, 0.0, 1.0)),
            },
            wow_ui_sim::widget::TextSegment {
                text: "HH".to_string(),
                color: Some(wow_ui_sim::widget::Color::new(1.0, 1.0, 1.0, 1.0)),
            },
        ];
    }
    let render = || {
        let state = env.state().borrow();
        let id = state.widgets.get_id_by_name("T4Styled").unwrap();
        render_gradient_frame(state.widgets.get(id).unwrap())
    };
    let gradient = render();
    env.exec("T4Styled:ClearAlphaGradient()").unwrap();
    let ordinary = render();
    // Two letters per segment: eight outline copies, the shadow, the text. Text with
    // a gradient has no shadow.
    assert_eq!(ordinary.vertices.len() / 4, 2 * 2 * (8 + 1 + 1));
    let without_shadow = ordinary
        .vertices
        .chunks_exact(4)
        .enumerate()
        .filter(|(index, _)| !(16..18).contains(&(index % 20)))
        .map(|(_, quad)| quad);
    let faded: Vec<_> = gradient.vertices.chunks_exact(4).collect();
    assert_eq!(faded.len(), 2 * 2 * (8 + 1));
    for (index, (faded, plain)) in faded.into_iter().zip(without_shadow).enumerate() {
        let letter = index / 18 * 2 + index % 2;
        for (faded, plain) in faded.iter().zip(plain) {
            assert_eq!(faded.position, plain.position);
            assert_eq!(&faded.color[..3], &plain.color[..3]);
        }
        assert_eq!(
            edge_bytes(faded),
            [[128, 112], [96, 80], [64, 48], [32, 16]][letter]
        );
    }
}

#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
mod consumer {
    use super::*;
    use wow_ui_sim::lua_api::WowLuaEnv;

    /// `IsEnabled` gives 1 or 0 on 3.3.5 (`FrameXML/TutorialFrame.lua:835`), else a boolean.
    fn assert_accept_enabled(env: &WowLuaEnv, enabled: bool) {
        let expected = if cfg!(feature = "client-wrath") {
            i32::from(enabled).to_string()
        } else {
            enabled.to_string()
        };
        let found: String = env
            .eval("return tostring(QuestFrameAcceptButton:IsEnabled())")
            .unwrap();
        assert_eq!(found, expected);
    }

    /// Publish the profile's pinned `SOUNDKIT` table before the consumer files
    /// run, because the real client loads it first.
    ///
    /// `Blizzard_UIPanels_Game_Classic.toc:41` loads `Classic\QuestFrame.lua`,
    /// whose `:802` calls `PlaySound(SOUNDKIT.IG_WRITE_QUEST)`, and that addon
    /// depends on the always-loaded `Blizzard_SharedXML`, whose TOC selects the
    /// sound-kit file per profile (`Blizzard_SharedXML_Mists.toc:5`
    /// `## AllowLoadGameType: mists`, `:45` `Wrath\SoundKitConstants.lua`).
    /// The hand-picked file list below would otherwise omit that global.
    #[cfg(feature = "client-mists")]
    fn load_pinned_sound_kit_constants(root: &std::path::Path, env: &WowLuaEnv) {
        let addon_dir = root.join("mists/AddOns/Blizzard_SharedXML");
        let toc_path = wow_ui_sim::loader::find_toc_file(&addon_dir)
            .expect("pinned Blizzard_SharedXML TOC required");
        let toc = wow_ui_sim::toc::TocFile::from_file(&toc_path)
            .unwrap_or_else(|error| panic!("{}: {error}", toc_path.display()));
        let entries: Vec<&std::path::PathBuf> = toc
            .files
            .iter()
            .filter(|file| {
                file.file_name().and_then(|name| name.to_str()) == Some("SoundKitConstants.lua")
            })
            .collect();
        assert_eq!(
            entries.len(),
            1,
            "{}: expected one SoundKitConstants entry, got {entries:?}",
            toc_path.display()
        );
        let path = addon_dir.join(entries[0]);
        let source = std::fs::read_to_string(&path).expect("pinned sound-kit table required");
        env.exec(&source)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    }

    fn load_cached_consumer(env: &WowLuaEnv) {
        // Production cache root (`%LOCALAPPDATA%`-based on Windows), shared by profiles.
        let root = wow_ui_sim::blizzard_ui_sync::default_cache_root_path()
            .expect("Blizzard UI cache root should be resolvable");
        // Original whole public sources; no copied/reconstructed callback or vendor patch.
        // Wrath: FrameXML/QuestInfo.lua:3-16,479-492; QuestFrame.lua:4-6.
        // Mists: AddOns/Blizzard_UIPanels_Game/Classic/QuestFrame.lua:4-6,799-814.
        // Mists helper: AddOns/Blizzard_UIPanels_Game/Wrath/QuestInfo.lua:919-945.
        // Explicit Classic fixture does NOT establish Mists automatic branch selection.
        #[cfg(feature = "client-mists")]
        load_pinned_sound_kit_constants(&root, env);
        #[cfg(feature = "client-wrath")]
        let files = [
            "wrath/FrameXML/QuestFrame.lua",
            "wrath/FrameXML/QuestInfo.lua",
        ];
        #[cfg(feature = "client-mists")]
        let files = [
            "mists/AddOns/Blizzard_UIPanels_Game/Classic/QuestFrame.lua",
            "mists/AddOns/Blizzard_UIPanels_Game/Wrath/QuestInfo.lua",
        ];
        for file in files {
            let path = root.join(file);
            let source = std::fs::read_to_string(&path).expect("original profile cache required");
            env.exec(&source)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        }
    }

    fn prepare_consumer() -> WowLuaEnv {
        let env = WowLuaEnv::new().unwrap();
        load_cached_consumer(&env);
        env.exec(
            r#"
            QuestInfoFrame = CreateFrame('Frame')
            QuestFrameAcceptButton = CreateFrame('Button')
            QuestInfoFrame.acceptButton = QuestFrameAcceptButton
            QuestFrameAcceptButton:Disable()
            T4Fade = CreateFrame('Frame')
            T4Fade:SetAlpha(0)
            T4Dependent = CreateFrame('Frame')
            T4Dependent:SetAlpha(0)
            QuestDetailScrollChildFrame = CreateFrame('Frame')
            QuestDetailScrollChildFrame.alphaDependentText = {T4Dependent}
            QuestInfoDescriptionText = QuestInfoFrame:CreateFontString('QuestInfoDescriptionText')
            QuestInfoDescriptionText:SetSize(200, 600)
            QuestInfoDescriptionText:SetText(string.rep('H', 80))
            QuestInfoDescriptionText:SetAlphaGradient(0, QUEST_DESCRIPTION_GRADIENT_LENGTH)
            T4Fade.fading = 1
            T4Fade.fadingProgress = 0
            -- Select immediate dependent-control reveal, not the separate fade scheduler.
            QUEST_FADING_DISABLE = '1'
            SetCVar('instantQuestText', '1')
        "#,
        )
        .unwrap();
        #[cfg(feature = "client-wrath")]
        env.exec("T4Fade:SetScript('OnUpdate', QuestInfoFadingFrame_OnUpdate)")
            .unwrap();
        #[cfg(feature = "client-mists")]
        env.exec("T4Fade:SetScript('OnUpdate', QuestFrameDetailPanel_OnUpdate)")
            .unwrap();
        env
    }

    fn update(env: &WowLuaEnv, elapsed: f32) {
        env.exec(&format!("T4Fade:GetScript('OnUpdate')(T4Fade, {elapsed})"))
            .unwrap();
    }

    #[test]
    fn cached_quest_consumer_progress_changes_rendered_glyph_alpha() {
        let env = prepare_consumer();
        let render = || {
            let state = env.state().borrow();
            let id = state
                .widgets
                .get_id_by_name("QuestInfoDescriptionText")
                .unwrap();
            render_gradient_frame(state.widgets.get(id).unwrap())
        };
        let before = glyph_alphas(&render());
        assert_eq!(before.len(), 80);
        update(&env, 0.1);
        let after = glyph_alphas(&render());
        assert_eq!(before.len(), after.len());
        assert!(
            after.iter().sum::<f32>() > before.iter().sum::<f32>(),
            "consumer progress must reveal glyphs"
        );
        assert!(
            after.iter().any(|a| *a == 0.0),
            "unreached wrapped tail stays hidden"
        );
        env.exec("assert(T4Fade.fading)").unwrap();
        assert_accept_enabled(&env, false);
    }

    #[test]
    fn cached_quest_consumer_finishes_and_enables_accept_including_instant_progress() {
        for instant in [false, true] {
            let env = prepare_consumer();
            if instant {
                env.exec("T4Fade.fadingProgress = 1024").unwrap();
            }
            update(&env, if instant { 0.0 } else { 2.0 });
            env.exec("assert(T4Fade.fading == nil, 'completion branch not reached')")
                .unwrap();
            assert_accept_enabled(&env, true);
            #[cfg(feature = "client-wrath")]
            env.exec("assert(T4Fade:GetAlpha() == 1)").unwrap();
            #[cfg(feature = "client-mists")]
            env.exec("assert(T4Dependent:GetAlpha() == 1)").unwrap();
            assert!(
                glyph_alphas(&{
                    let state = env.state().borrow();
                    let id = state
                        .widgets
                        .get_id_by_name("QuestInfoDescriptionText")
                        .unwrap();
                    render_gradient_frame(state.widgets.get(id).unwrap())
                })
                .iter()
                .all(|a| *a == 0.5)
            );
        }
    }
}
