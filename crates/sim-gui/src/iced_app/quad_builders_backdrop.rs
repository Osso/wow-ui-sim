//! The pieces of a native `SetBackdrop` / `<Backdrop>` backdrop.
//!
//! Sizes, texture coordinates and repeat counts are those of the Lua
//! implementation in `Blizzard_SharedXML/Backdrop.lua`. The edge file is one
//! strip of eight square parts: left, right, top, bottom, then the corners top
//! left, top right, bottom left and bottom right.

use iced::{Point, Rectangle, Size};

use wow_ui_sim::render::{BlendMode, QuadBatch};
use wow_ui_sim::widget::{Color, Frame};

use super::super::tiling::crop_path_for_subregion;

/// `defaultEdgeSize` of `Backdrop.lua`.
const DEFAULT_EDGE_SIZE: f32 = 39.0;
/// `coordStart` of `Backdrop.lua`.
const COORD_START: f32 = 0.0625;
const COORD_END: f32 = 1.0 - COORD_START;
/// Width of one strip part, and the margin cut from each of its sides.
const PART_STEP: f32 = 0.125;
const PART_MARGIN: f32 = 1.0 / 128.0;

const LEFT: u8 = 0;
const RIGHT: u8 = 1;
const TOP: u8 = 2;
const BOTTOM: u8 = 3;
const TOP_LEFT: u8 = 4;
const TOP_RIGHT: u8 = 5;
const BOTTOM_LEFT: u8 = 6;
const BOTTOM_RIGHT: u8 = 7;

/// One rectangle of the backdrop. `across` and `down` are the texture
/// coordinates at its left and right, and at its top and bottom. A value
/// beyond 1 repeats the texture. `transposed` turns the art a quarter: `across`
/// then runs along V and `down` along U.
struct Piece {
    bounds: Rectangle,
    across: (f32, f32),
    down: (f32, f32),
    transposed: bool,
}

/// A part of one screen axis inside one texture repeat.
struct Segment {
    start: f32,
    length: f32,
    from: f32,
    to: f32,
}

pub(super) fn emit_backdrop_quads(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    frame: &Frame,
    alpha: f32,
) {
    let backdrop = &frame.backdrop;
    let edge = if backdrop.edge_size > 0.0 {
        backdrop.edge_size
    } else {
        DEFAULT_EDGE_SIZE
    };
    if let Some(file) = &backdrop.bg_file {
        let piece = background_piece(bounds, frame, edge);
        emit_piece(batch, &piece, file, tint(backdrop.bg_color, alpha));
    }
    if let Some(file) = &backdrop.edge_file {
        let color = tint(backdrop.border_color, alpha);
        let size = edge * frame.effective_scale;
        for (part, piece) in edge_pieces(bounds, edge, size) {
            emit_piece(batch, &piece, &part_path(file, part), color);
        }
    }
}

/// Without a color the texture is drawn untinted.
fn tint(color: Option<Color>, alpha: f32) -> [f32; 4] {
    color.map_or([1.0, 1.0, 1.0, alpha], |c| [c.r, c.g, c.b, c.a * alpha])
}

/// The background lies inside the insets. Its repeat count uses the size of
/// the whole frame, as `Backdrop.lua` does.
fn background_piece(bounds: Rectangle, frame: &Frame, edge: f32) -> Piece {
    let backdrop = &frame.backdrop;
    let [left, right, top, bottom] = backdrop.insets.map(|inset| inset * frame.effective_scale);
    let tile = if backdrop.tile_size > 0.0 {
        backdrop.tile_size
    } else {
        edge
    };
    let repeats = |length: f32| if backdrop.tile { length / tile } else { 1.0 };
    Piece {
        bounds: Rectangle::new(
            Point::new(bounds.x + left, bounds.y + top),
            Size::new(bounds.width - left - right, bounds.height - top - bottom),
        ),
        across: (0.0, repeats(bounds.width)),
        down: (0.0, repeats(bounds.height)),
        transposed: false,
    }
}

/// The four sides and four corners. `edge` is in frame units, `size` on screen.
fn edge_pieces(bounds: Rectangle, edge: f32, size: f32) -> [(u8, Piece); 8] {
    let repeat = |length: f32| (length / edge - 2.0 - COORD_START).max(0.0);
    let (repeat_x, repeat_y) = (repeat(bounds.width), repeat(bounds.height));
    let (left, top) = (bounds.x, bounds.y);
    let right = bounds.x + bounds.width - size;
    let bottom = bounds.y + bounds.height - size;
    let span = Size::new(bounds.width - 2.0 * size, bounds.height - 2.0 * size);
    let side = |x: f32| Piece {
        bounds: Rectangle::new(Point::new(x, top + size), Size::new(size, span.height)),
        across: (0.0, 1.0),
        down: (COORD_START, repeat_y),
        transposed: false,
    };
    let cap = |y: f32| Piece {
        bounds: Rectangle::new(Point::new(left + size, y), Size::new(span.width, size)),
        across: (repeat_x, COORD_START),
        down: (0.0, 1.0),
        transposed: true,
    };
    let corner = |x: f32, y: f32| Piece {
        bounds: Rectangle::new(Point::new(x, y), Size::new(size, size)),
        across: (0.0, 1.0),
        down: (COORD_START, COORD_END),
        transposed: false,
    };
    [
        (LEFT, side(left)),
        (RIGHT, side(right)),
        (TOP, cap(top)),
        (BOTTOM, cap(bottom)),
        (TOP_LEFT, corner(left, top)),
        (TOP_RIGHT, corner(right, top)),
        (BOTTOM_LEFT, corner(left, bottom)),
        (BOTTOM_RIGHT, corner(right, bottom)),
    ]
}

/// The atlas cannot wrap inside a slot, so each strip part gets its own slot.
fn part_path(file: &str, part: u8) -> String {
    let left = f32::from(part) * PART_STEP + PART_MARGIN;
    let width = PART_STEP - 2.0 * PART_MARGIN;
    let uvs = Rectangle::new(Point::new(left, 0.0), Size::new(width, 1.0));
    crop_path_for_subregion(file, &uvs).0
}

fn emit_piece(batch: &mut QuadBatch, piece: &Piece, path: &str, color: [f32; 4]) {
    let bounds = piece.bounds;
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }
    let uv = |across: f32, down: f32| {
        if piece.transposed {
            [down, across]
        } else {
            [across, down]
        }
    };
    let columns = wrap_segments(bounds.x, bounds.width, piece.across);
    for row in wrap_segments(bounds.y, bounds.height, piece.down) {
        for column in &columns {
            let tile = Rectangle::new(
                Point::new(column.start, row.start),
                Size::new(column.length, row.length),
            );
            let uvs = [
                uv(column.from, row.from),
                uv(column.to, row.from),
                uv(column.to, row.to),
                uv(column.from, row.to),
            ];
            batch.push_textured_path_uv4(tile, uvs, path, color, BlendMode::Alpha);
        }
    }
}

/// Cut a screen axis where its texture coordinate passes a whole number. The
/// coordinate runs from `from` to `to`, in either direction.
fn wrap_segments(start: f32, length: f32, (from, to): (f32, f32)) -> Vec<Segment> {
    if from == to {
        return Vec::new();
    }
    let position = |value: f32| start + length * (value - from) / (to - from);
    let first = from.min(to).floor() as i32;
    let last = from.max(to).ceil() as i32;
    let mut segments: Vec<Segment> = (first..last)
        .map(|repeat| {
            let low = repeat as f32;
            let near = from.clamp(low, low + 1.0);
            let far = to.clamp(low, low + 1.0);
            Segment {
                start: position(near),
                length: position(far) - position(near),
                from: near - low,
                to: far - low,
            }
        })
        .collect();
    segments.sort_by(|a, b| a.start.total_cmp(&b.start));
    segments
}
