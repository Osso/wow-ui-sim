//! The search text of the housing catalog: `"a phrase"`, `-excluded` and `one|other`, without
//! regard to case and accents (`HousingCatalogSearcherAPIDocumentation.lua`, `SetSearchText`).

use icu_normalizer::DecomposingNormalizerBorrowed;

#[derive(Debug, PartialEq)]
struct Term {
    text: String,
    is_excluded: bool,
}

/// The alternatives between `|`; all terms of one alternative must hold.
#[derive(Debug, PartialEq)]
pub(super) struct SearchText(Vec<Vec<Term>>);

impl SearchText {
    pub(super) fn parse(text: &str) -> Self {
        let folded = fold(text);
        let alternatives = split_outside_quotes(&folded, |c| c == '|');
        Self(
            alternatives
                .into_iter()
                .map(|alternative| parse_terms(&alternative))
                .filter(|terms| !terms.is_empty())
                .collect(),
        )
    }

    /// `fields` are folded. A text without terms matches everything.
    pub(super) fn matches(&self, fields: &[String]) -> bool {
        let holds = |term: &Term| {
            let is_found = fields.iter().any(|field| field.contains(&term.text));
            is_found != term.is_excluded
        };
        self.0.is_empty() || self.0.iter().any(|terms| terms.iter().all(holds))
    }
}

fn parse_terms(alternative: &str) -> Vec<Term> {
    split_outside_quotes(alternative, char::is_whitespace)
        .into_iter()
        .map(|word| {
            let (is_excluded, text) = match word.strip_prefix('-') {
                Some(text) => (true, text),
                None => (false, word.as_str()),
            };
            Term {
                text: text.replace('"', ""),
                is_excluded,
            }
        })
        .filter(|term| !term.text.is_empty())
        .collect()
}

fn split_outside_quotes(text: &str, is_separator: fn(char) -> bool) -> Vec<String> {
    let mut is_quoted = false;
    text.split(|c| {
        is_quoted ^= c == '"';
        !is_quoted && is_separator(c)
    })
    .map(str::to_owned)
    .collect()
}

/// Lower case without accents.
pub(super) fn fold(text: &str) -> String {
    let is_accent = |c: &char| ('\u{300}'..='\u{36f}').contains(c);
    DecomposingNormalizerBorrowed::new_nfkd()
        .normalize(text)
        .chars()
        .filter(|c| !is_accent(c))
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn housing_search_text_reads_phrases_exclusions_and_alternatives() {
        let fields = [fold("Élégant Oak Chair"), fold("Seating")];
        for (text, expected) in [
            ("", true),
            ("  ", true),
            ("ELEGANT", true),
            ("chair oak", true),
            ("chair seating", true),
            ("\"oak chair\"", true),
            ("\"chair oak\"", false),
            ("chair -oak", false),
            ("chair -stone", true),
            ("-\"oak chair\"", false),
            ("table|seating", true),
            ("table|lamp", false),
            ("table|", false),
        ] {
            assert_eq!(SearchText::parse(text).matches(&fields), expected, "{text}");
        }
    }
}
