use crate::widget::EditBoxPresentation;
use cosmic_text::Buffer;
use cosmic_text::LayoutRun;

/// The first byte of a drawn row in its line.
pub fn row_start(run: &LayoutRun<'_>) -> usize {
    run.glyphs
        .iter()
        .map(|glyph| glyph.start)
        .min()
        .unwrap_or(0)
}

/// The first byte of each drawn row in the text without markup.
pub fn row_starts(buffer: &Buffer) -> Vec<usize> {
    let line_starts: Vec<usize> = buffer
        .lines
        .iter()
        .scan(0, |next, line| {
            let start = *next;
            *next += line.text().len() + line.ending().as_str().len();
            Some(start)
        })
        .collect();
    buffer
        .layout_runs()
        .map(|run| line_starts[run.line_i] + row_start(&run))
        .collect()
}

/// A place where the caret can stand.
pub struct CaretStop {
    /// The letters of the raw text before it.
    pub scalar: usize,
    /// The bytes of the text without markup before it.
    pub drawn_byte: usize,
}

/// The start of the text and the end of each drawn letter.
pub fn caret_stops(text: &str) -> Vec<CaretStop> {
    let (mut scalar, mut drawn_byte) = (0, 0);
    let mut stops = vec![CaretStop { scalar, drawn_byte }];
    for (part, visible) in super::display_parts(text) {
        scalar += part.chars().count();
        if visible {
            // `||` and `|n` draw one byte.
            drawn_byte += if part.len() > 1 && part.starts_with('|') {
                1
            } else {
                part.len()
            };
            stops.push(CaretStop { scalar, drawn_byte });
        }
    }
    stops
}

/// The place of the caret after Up (`backward`) or Down from the letter `cursor`, by
/// clean-room answer 636: the same count of letters from the start of the drawn row, at most
/// the last stop of that row. `None` on the first or last row, and without a layout.
pub(crate) fn caret_on_adjacent_row(
    presentation: &EditBoxPresentation,
    cursor: usize,
    backward: bool,
) -> Option<usize> {
    let text = presentation.input.as_ref()?.text.as_deref()?;
    let rows = row_starts(presentation.shaped_text.as_ref()?);
    let stops = caret_stops(text);
    let current = stops.partition_point(|stop| stop.scalar <= cursor) - 1;
    let row = rows
        .partition_point(|&start| start <= stops[current].drawn_byte)
        .checked_sub(1)?;
    let target = if backward {
        row.checked_sub(1)?
    } else {
        row + 1
    };
    let first_stop = |row: usize| {
        let start = rows.get(row)?;
        Some(stops.partition_point(|stop| stop.drawn_byte < *start))
    };
    let column = current - first_stop(row)?;
    let start = first_stop(target)?;
    let end = first_stop(target + 1).unwrap_or(stops.len());
    let place = (start + column).min(end.checked_sub(1)?);
    Some(stops[place].scalar)
}
