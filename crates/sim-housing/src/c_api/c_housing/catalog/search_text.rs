//! The search text of the housing catalog: `"a phrase"`, `-excluded` and `one|other`, without
//! regard to case. VERIFIED (clean-room answer 680c) on Retail.

#[derive(Debug, PartialEq)]
struct Term {
    text: String,
    is_excluded: bool,
}

/// The groups between `|`. All terms of one group must hold.
#[derive(Debug, PartialEq)]
pub(super) struct SearchText(Vec<Vec<Term>>);

impl SearchText {
    pub(super) fn parse(text: &str) -> Self {
        let mut parser = Parser::default();
        for c in text.to_lowercase().chars() {
            parser.read(c);
        }
        parser.end_group();
        Self(parser.groups)
    }

    /// `fields` are in lower case. A text without terms matches everything.
    pub(super) fn matches(&self, fields: &[String]) -> bool {
        let holds = |term: &Term| {
            let is_found = fields.iter().any(|field| field.contains(&term.text));
            is_found != term.is_excluded
        };
        self.0.is_empty() || self.0.iter().any(|terms| terms.iter().all(holds))
    }
}

#[derive(Default)]
struct Parser {
    groups: Vec<Vec<Term>>,
    terms: Vec<Term>,
    text: String,
    is_quoted: bool,
    is_excluded: bool,
}

impl Parser {
    fn read(&mut self, c: char) {
        match c {
            '"' => {
                self.end_term();
                self.is_quoted = !self.is_quoted;
            }
            _ if self.is_quoted => self.text.push(c),
            ' ' => self.end_term(),
            '-' => {
                self.end_term();
                self.is_excluded = true;
            }
            '|' => self.end_group(),
            _ => self.text.push(c),
        }
    }

    fn end_term(&mut self) {
        if !self.text.is_empty() {
            self.terms.push(Term {
                text: std::mem::take(&mut self.text),
                is_excluded: std::mem::take(&mut self.is_excluded),
            });
        }
    }

    /// INFERRED: a group without a term does not count.
    fn end_group(&mut self) {
        self.end_term();
        self.is_excluded = false;
        if !self.terms.is_empty() {
            self.groups.push(std::mem::take(&mut self.terms));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn housing_search_text_reads_phrases_exclusions_and_groups() {
        let fields = ["élégant oak chair", "seating"].map(String::from);
        for (text, expected) in [
            ("", true),
            (" -", true),
            ("ÉLÉGANT", true),
            ("elegant", false),
            ("chair oak", true),
            ("air seat", true),
            ("\"oak chair\"", true),
            ("\"chair oak\"", false),
            ("\"chair seating\"", false),
            ("chair -oak", false),
            ("chair - oak", false),
            ("chair-oak", false),
            ("chair -stone", true),
            ("-\"oak chair\"", false),
            ("table|seating", true),
            ("table|lamp", false),
            ("chair oak -seating | table", false),
            ("table - | chair", true),
            ("table|", false),
        ] {
            assert_eq!(SearchText::parse(text).matches(&fields), expected, "{text}");
        }
    }
}
