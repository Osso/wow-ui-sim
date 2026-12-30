//! Bounded p/h1/h2/h3/a tokenizer. Not an HTML browser or validator.
//! Hyperlinks come from native `|H` markup; `<a href>` is converted to it.
use crate::render::inline_markup::has_inline_icons;
use crate::render::{choose_plural_words, strip_wow_markup};
use crate::widget::TextJustify;
use regex::Regex;
use std::borrow::Cow;
use std::ops::Range;
use std::sync::LazyLock;

static TOKENS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>|[^<]+").unwrap());
static HREF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\bhref\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());

static ALIGN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\balign\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());

/// The alignment of a `<p>`, `<h1>`, `<h2>` or `<h3>`: LEFT without a valid
/// `align` attribute (clean-room answer 251).
fn tag_alignment(tag: &str) -> TextJustify {
    let value = ALIGN
        .captures(tag)
        .and_then(|capture| capture.get(1).or_else(|| capture.get(2)))
        .map_or("", |value| value.as_str());
    if value.eq_ignore_ascii_case("CENTER") {
        TextJustify::Center
    } else if value.eq_ignore_ascii_case("RIGHT") {
        TextJustify::Right
    } else {
        TextJustify::Left
    }
}

/// A native hyperlink, with the color and reset that enclose it.
static HYPERLINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)\|c(?:[0-9a-fA-F]{8}|n[^:|]*:)\|H([^|]*)\|h.*?\|h\|r|\|H([^|]*)\|h.*?\|h")
        .unwrap()
});

#[derive(Debug)]
pub struct Hyperlink {
    /// Byte range of the label in the block's visible text.
    pub range: Range<usize>,
    pub target: String,
    /// The full marked-up link.
    pub text: String,
}

#[derive(Debug)]
pub struct Block {
    pub role: String,
    /// The alignment that the block tag gives; `None` for text outside of one,
    /// which takes that of the style.
    pub align: Option<TextJustify>,
    pub text: String,
    /// `text` with its WoW markup, from which painting reads the `|c` colors.
    pub marked: String,
    pub links: Vec<Hyperlink>,
}

impl Block {
    fn new(role: &str, align: Option<TextJustify>) -> Self {
        Self {
            role: role.into(),
            align,
            text: String::new(),
            marked: String::new(),
            links: Vec::new(),
        }
    }
}

/// `SetHyperlinkFormat` turns an HTML anchor into hyperlink markup: its first
/// `%s` takes the target, its second the label.
fn format_hyperlink(format: &str, target: &str, label: &str) -> String {
    let mut parts = format.splitn(3, "%s");
    let mut link = parts.next().unwrap_or_default().to_string();
    for (value, literal) in [target, label].into_iter().zip(parts) {
        link.push_str(value);
        link.push_str(literal);
    }
    link
}

/// The hyperlinks of marked-up text, with their place in its visible text.
pub fn hyperlinks(marked: &str) -> Vec<Hyperlink> {
    let visible_length = |end: usize| strip_wow_markup(&marked[..end]).len();
    HYPERLINK
        .captures_iter(marked)
        .filter_map(|capture| {
            let link = capture.get(0)?;
            let target = capture.get(1).or_else(|| capture.get(2))?;
            Some(Hyperlink {
                range: visible_length(link.start())..visible_length(link.end()),
                target: target.as_str().to_string(),
                text: link.as_str().to_string(),
            })
        })
        .collect()
}

/// The characters of the visible text each link covers, in the order of `links`.
pub fn character_spans(visible: &str, links: &[Hyperlink]) -> Vec<Range<usize>> {
    let characters = |end: usize| {
        let before = visible.char_indices().take_while(|&(at, _)| at < end);
        before.count()
    };
    links
        .iter()
        .map(|link| characters(link.range.start)..characters(link.range.end))
        .collect()
}

impl Block {
    /// The characters of `text` each link covers, in the order of `links`.
    pub fn link_spans(&self) -> Vec<Range<usize>> {
        character_spans(&self.text, &self.links)
    }
}

struct DocumentParser<'a> {
    blocks: Vec<Block>,
    current: Block,
    /// Start in `current.marked` and target of the open `<a href>`.
    anchor: Option<(usize, String)>,
    hyperlink_format: &'a str,
}

impl DocumentParser<'_> {
    fn finish_anchor(&mut self) {
        let Some((start, target)) = self.anchor.take() else {
            return;
        };
        let label = self.current.marked.split_off(start);
        let link = format_hyperlink(self.hyperlink_format, &target, &label);
        self.current.marked.push_str(&link);
        self.current.text = strip_wow_markup(&self.current.marked);
    }

    fn finish_block(&mut self, next: Block) {
        self.finish_anchor();
        let mut block = std::mem::replace(&mut self.current, next);
        if let Cow::Owned(marked) = choose_plural_words(&block.marked) {
            block.text = strip_wow_markup(&marked);
            block.marked = marked;
        }
        block.links = hyperlinks(&block.marked);
        if !block.text.trim().is_empty() || has_inline_icons(&block.marked) {
            self.blocks.push(block);
        }
    }

    fn read_text(&mut self, token: &str) {
        let marked = decode_entities(token);
        let text = strip_wow_markup(&marked);
        // Ignore formatting whitespace between top-level blocks, not content
        // whitespace. A lone color escape has no text and stays in `marked`,
        // as does an icon with the whitespace around it.
        let formatting = !text.is_empty() && text.trim().is_empty() && !has_inline_icons(&marked);
        if self.current.text.is_empty() && formatting {
            return;
        }
        self.push_text(&marked, &text);
    }

    fn push_text(&mut self, marked: &str, text: &str) {
        self.current.marked.push_str(marked);
        self.current.text.push_str(text);
    }

    fn read_tag(&mut self, token: &str) {
        let tag = token.trim_start_matches('<').trim_end_matches('>').trim();
        let name = tag
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match name.as_str() {
            "p" | "h1" | "h2" | "h3" => {
                self.finish_block(Block::new(&name, Some(tag_alignment(tag))));
            }
            "/p" | "/h1" | "/h2" | "/h3" => self.finish_block(Block::new("p", None)),
            "br" | "br/" => self.push_text("\n", "\n"),
            "a" => {
                self.finish_anchor();
                if let Some(capture) = HREF.captures(tag) {
                    let value = capture.get(1).or_else(|| capture.get(2)).unwrap().as_str();
                    self.anchor = Some((self.current.marked.len(), decode_entities(value)));
                }
            }
            "/a" => self.finish_anchor(),
            _ => {} // No styling, fetching or execution semantics for other tags.
        }
    }
}

fn decode_entities(text: &str) -> String {
    // Only well-formed entity tokens are decoded; unknown entities remain literal.
    static ENTITIES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"&(?:#x[0-9a-fA-F]+|#[0-9]+|amp|lt|gt|quot|apos|nbsp);").unwrap()
    });
    ENTITIES
        .replace_all(text, |capture: &regex::Captures<'_>| {
            if &capture[0] == "&nbsp;" {
                return "\u{a0}".to_string();
            }
            match quick_xml::escape::unescape(&capture[0]) {
                Ok(decoded) => decoded.into_owned(),
                Err(_) => capture[0].to_string(),
            }
        })
        .into_owned()
}

pub fn parse_document(source: &str, hyperlink_format: &str) -> Vec<Block> {
    let mut parser = DocumentParser {
        blocks: Vec::new(),
        current: Block::new("p", None),
        anchor: None,
        hyperlink_format,
    };
    for token in TOKENS.find_iter(source) {
        let token = token.as_str();
        if token.starts_with('<') {
            parser.read_tag(token);
        } else {
            parser.read_text(token);
        }
    }
    parser.finish_block(Block::new("p", None));
    parser.blocks
}
