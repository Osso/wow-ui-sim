//! The quads of the Wrath native backdrop on stock frames.
#![cfg(all(feature = "client-wrath", feature = "gui"))]

use crate::common;

use sim_gui::iced_app::{
    RegistryQuadBatchParams, build_quad_batch_for_registry, compute_frame_rect,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::{QuadBatch, QuadVertex};

const SCREEN: (f32, f32) = (1024.0, 768.0);
const CS: f32 = 0.0625;

struct Drawn {
    batch: QuadBatch,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    scale: f32,
}

fn draw(env: &WowLuaEnv, name: &str) -> Drawn {
    let mut state = env.state().borrow_mut();
    state.initialize_render_state();
    state.strata_buckets = None;
    let _ = state.get_strata_buckets();
    let buckets = state.strata_buckets.clone().expect("strata buckets");
    let id = state.widgets.get_id_by_name(name).expect("named frame");
    let rect = compute_frame_rect(&state.widgets, id, SCREEN.0, SCREEN.1);
    let scale = state.widgets.get(id).expect("widget").effective_scale;
    let params = RegistryQuadBatchParams::new(&state.widgets, SCREEN, &buckets);
    let batch = build_quad_batch_for_registry(params.root_name(Some(name)));
    Drawn {
        batch,
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
        scale,
    }
}

impl Drawn {
    /// Quads that sample `file`; for an edge file, the given strip part.
    fn quads(&self, file: &str, part: Option<u8>) -> Vec<&[QuadVertex]> {
        let left = part.map(|part| f32::from(part) * 0.125 + 1.0 / 128.0);
        self.batch
            .texture_requests
            .iter()
            .filter(|request| {
                let (path, crop) = match request.path.split_once("@crop:") {
                    Some((path, crop)) => (path, crop.split(',').next()),
                    None => (request.path.as_str(), None),
                };
                let crop: Option<f32> = crop.map(|value| value.parse().expect("crop"));
                path.ends_with(file)
                    && match (left, crop) {
                        (Some(left), Some(crop)) => (left - crop).abs() < 0.001,
                        (None, None) => true,
                        _ => false,
                    }
            })
            .map(|request| {
                let start = request.vertex_start as usize;
                &self.batch.vertices[start..start + request.vertex_count as usize]
            })
            .collect()
    }

    /// Left, top, right and bottom of the quads, relative to the frame.
    fn extent(&self, quads: &[&[QuadVertex]]) -> [f32; 4] {
        let mut extent = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for vertex in quads.iter().flat_map(|quad| quad.iter()) {
            let [x, y] = [vertex.position[0] - self.x, vertex.position[1] - self.y];
            extent = [
                extent[0].min(x),
                extent[1].min(y),
                extent[2].max(x),
                extent[3].max(y),
            ];
        }
        extent
    }
}

fn close(actual: &[f32], expected: &[f32]) {
    assert!(
        actual.len() == expected.len()
            && actual
                .iter()
                .zip(expected)
                .all(|(a, b)| (a - b).abs() < 0.01),
        "expected {expected:?}, got {actual:?}"
    );
}

/// Check every piece of a tiled backdrop. `insets` are left, right, top, bottom.
fn assert_backdrop(
    drawn: &Drawn,
    files: (&str, &str),
    edge: f32,
    insets: [f32; 4],
    colors: ([f32; 4], [f32; 4]),
) {
    let (width, height, size) = (drawn.width, drawn.height, edge * drawn.scale);
    let [left, right, top, bottom] = insets.map(|inset| inset * drawn.scale);

    let background = drawn.quads(files.0, None);
    close(
        &drawn.extent(&background),
        &[left, top, width - right, height - bottom],
    );
    // Tiles are as large as the edge here; the first one is a whole texture.
    let first = background[0];
    close(&first[0].tex_coords, &[0.0, 0.0]);
    close(&first[2].tex_coords, &[1.0, 1.0]);
    assert!(background.iter().all(|quad| quad[0].color == colors.0));

    let corners = [
        (4, [0.0, 0.0]),
        (5, [width - size, 0.0]),
        (6, [0.0, height - size]),
        (7, [width - size, height - size]),
    ];
    for (part, [x, y]) in corners {
        let quads = drawn.quads(files.1, Some(part));
        assert_eq!(quads.len(), 1, "corner {part}");
        close(&drawn.extent(&quads), &[x, y, x + size, y + size]);
        let uvs: Vec<f32> = quads[0].iter().flat_map(|v| v.tex_coords).collect();
        close(&uvs, &[0.0, CS, 1.0, CS, 1.0, 1.0 - CS, 0.0, 1.0 - CS]);
        assert_eq!(quads[0][0].color, colors.1);
    }

    let side = drawn.quads(files.1, Some(0));
    close(&drawn.extent(&side), &[0.0, size, size, height - size]);
    close(&side[0][0].tex_coords, &[0.0, CS]);
    let repeats: f32 = side
        .iter()
        .map(|q| q[3].tex_coords[1] - q[0].tex_coords[1])
        .sum();
    close(&[repeats], &[height / edge - 2.0 - 2.0 * CS]);
    let other_side = drawn.quads(files.1, Some(1));
    close(
        &drawn.extent(&other_side),
        &[width - size, size, width, height - size],
    );

    // The top and bottom art is turned: V runs right to left, U top to bottom.
    let cap = drawn.quads(files.1, Some(2));
    close(&drawn.extent(&cap), &[size, 0.0, width - size, size]);
    let start = width / edge - 2.0 - CS;
    close(&cap[0][0].tex_coords, &[0.0, start - start.floor()]);
    close(&cap[0][3].tex_coords, &[1.0, start - start.floor()]);
    close(&cap[cap.len() - 1][1].tex_coords, &[0.0, CS]);
    let foot = drawn.quads(files.1, Some(3));
    close(
        &drawn.extent(&foot),
        &[size, height - size, width - size, height],
    );
}

#[test]
fn wrath_game_menu_and_tooltip_backdrop_quads() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_size(SCREEN.0, SCREEN.1);
    common::load_profile_framexml(&env);
    env.apply_post_load_workarounds();
    env.exec(
        r#"
        GameMenuFrame:Show()
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetPoint("TOPLEFT", 40, -40)
        GameTooltip:SetText("Backdrop")
        GameTooltip:Show()
        GameTooltip:SetSize(200, 96)
        "#,
    )
    .expect("show the two frames");

    let white = [1.0, 1.0, 1.0, 1.0];
    let menu = draw(&env, "GameMenuFrame");
    let dialog = ("UI-DialogBox-Background", "UI-DialogBox-Border");
    assert_backdrop(
        &menu,
        dialog,
        32.0,
        [11.0, 12.0, 12.0, 11.0],
        (white, white),
    );
    // The backdrop is below the header art of the frame.
    let header = menu.quads("UI-DialogBox-Header", None);
    let last_backdrop = menu.quads("UI-DialogBox-Border", Some(7));
    assert!(last_backdrop[0].as_ptr() < header[0].as_ptr());

    let tooltip = draw(&env, "GameTooltip");
    let art = ("UI-Tooltip-Background", "UI-Tooltip-Border");
    let background = [0.09, 0.09, 0.19, 1.0];
    assert_backdrop(&tooltip, art, 16.0, [5.0; 4], (background, white));
}
