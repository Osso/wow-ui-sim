//! The one converter for the values of `<KeyValue>` and `<Attribute>` (clean-room answers 386, 387, 390).
use super::{AttributeXml, KeyValueXml};

/// A converted value. The names of the last two need a lookup when the value is stored.
#[derive(Debug, PartialEq)]
pub(crate) enum XmlValue<'a> {
    Nil,
    Number(f64),
    Boolean(bool),
    Text(&'a str),
    Global(&'a str),
    Local(&'a str),
}

/// The key and the value to store, or `None` for an entry that the client logs and skips.
/// `keyType` converts the key as `type` converts the value (answer 390).
pub(crate) fn key_value(entry: &KeyValueXml) -> Option<(XmlValue<'_>, XmlValue<'_>)> {
    let Some(key_text) = entry.key.as_deref() else {
        tracing::warn!("KeyValue without key");
        return None;
    };
    let Some(text) = entry.value.as_deref() else {
        tracing::warn!("KeyValue {key_text:?} missing value");
        return None;
    };
    let key = typed_value(entry.key_type.as_deref(), key_text);
    if key == XmlValue::Nil || is_zero(&key) {
        tracing::warn!("KeyValue key {key_text:?} evaluated to nil or 0");
        return None;
    }
    Some((key, typed_value(entry.value_type.as_deref(), text)))
}

fn typed_value<'a>(kind: Option<&str>, text: &'a str) -> XmlValue<'a> {
    let kind = kind.unwrap_or_default();
    if kind.eq_ignore_ascii_case("nil") {
        XmlValue::Nil
    } else if kind.eq_ignore_ascii_case("global") {
        XmlValue::Global(text)
    } else if cfg!(modern_retail_api) && kind.eq_ignore_ascii_case("local") {
        XmlValue::Local(text)
    } else {
        plain_value(kind, text)
    }
}

/// The value of an attribute, or `None` for one that the client logs and skips.
pub(crate) fn attribute(entry: &AttributeXml) -> Option<XmlValue<'_>> {
    let kind = entry.attr_type.as_deref().unwrap_or_default();
    if kind.eq_ignore_ascii_case("nil") {
        return Some(XmlValue::Nil);
    }
    let Some(text) = entry.value.as_deref() else {
        tracing::warn!("attribute element named {:?} missing value", entry.name);
        return None;
    };
    Some(plain_value(kind, text))
}

fn plain_value<'a>(kind: &str, text: &'a str) -> XmlValue<'a> {
    if kind.eq_ignore_ascii_case("number") {
        XmlValue::Number(number(text))
    } else if kind.eq_ignore_ascii_case("boolean") {
        XmlValue::Boolean(boolean(text))
    } else {
        XmlValue::Text(text)
    }
}

/// The client refuses a key whose integer part is 0, also one in a string.
pub(crate) fn is_zero(key: &XmlValue<'_>) -> bool {
    match key {
        XmlValue::Number(number) => number.trunc() == 0.0,
        XmlValue::Text(text) => leading_number(text)
            .is_some_and(|(value, rest)| rest.trim().is_empty() && value.trunc() == 0.0),
        _ => false,
    }
}

fn boolean(text: &str) -> bool {
    text.starts_with(|first| matches!(first, '1'..='9' | 't' | 'T' | 'y' | 'Y'))
        || text.eq_ignore_ascii_case("on")
        || text.eq_ignore_ascii_case("enabled")
}

/// A 32-bit float. A result that is not finite or not normal is 0.
fn number(text: &str) -> f64 {
    let value = leading_number(text).map_or(0.0, |(value, _)| value);
    if !value.is_finite() {
        return 0.0;
    }
    let limit = f64::from(f32::MAX);
    let rounded = value.clamp(-limit, limit) as f32;
    if rounded.is_normal() {
        f64::from(rounded)
    } else {
        0.0
    }
}

/// The number at the start of a text, read as C `strtod` does, and the text after it.
fn leading_number(text: &str) -> Option<(f64, &str)> {
    let text = text.trim_start();
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    let (value, rest) = hexadecimal(digits).or_else(|| decimal(digits))?;
    Some((if text.starts_with('-') { -value } else { value }, rest))
}

fn hexadecimal(text: &str) -> Option<(f64, &str)> {
    let digits = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))?;
    let length = digits.bytes().take_while(u8::is_ascii_hexdigit).count();
    let value = digits[..length]
        .chars()
        .filter_map(|digit| digit.to_digit(16))
        .fold(0.0, |value, digit| value * 16.0 + f64::from(digit));
    (length > 0).then(|| (value, &digits[length..]))
}

fn decimal(text: &str) -> Option<(f64, &str)> {
    let whole = digit_count(text);
    let fraction = text[whole..].strip_prefix('.').map(digit_count);
    if whole + fraction.unwrap_or(0) == 0 {
        return None;
    }
    let mantissa = whole + fraction.map_or(0, |count| count + 1);
    let end = mantissa + exponent_length(&text[mantissa..]);
    Some((text[..end].parse().ok()?, &text[end..]))
}

fn exponent_length(text: &str) -> usize {
    let Some(exponent) = text.strip_prefix(['e', 'E']) else {
        return 0;
    };
    let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
    match digit_count(digits) {
        0 => 0,
        count => text.len() - digits.len() + count,
    }
}

fn digit_count(text: &str) -> usize {
    text.bytes().take_while(u8::is_ascii_digit).count()
}

#[cfg(test)]
mod tests {
    use super::{boolean, number};

    #[test]
    fn number_text_gives_a_single_precision_number() {
        for (text, expected) in [
            ("0", 0.0),
            ("0.5", 0.5),
            ("0.1", 0.10000000149011612),
            ("16777217", 16777216.0),
            ("1e39", 3.4028234663852886e38),
            ("-1e39", -3.4028234663852886e38),
            ("1e-39", 0.0),
            ("1e400", 0.0),
            ("inf", 0.0),
            ("nan", 0.0),
            ("", 0.0),
            ("abc", 0.0),
            (" 5px", 5.0),
            ("12abc", 12.0),
            ("3e", 3.0),
            (".5", 0.5),
            ("5.", 5.0),
            (".", 0.0),
            ("-0x10", -16.0),
        ] {
            assert_eq!(number(text), expected, "{text:?}");
        }
        assert!(number("-0").is_sign_positive());
    }

    #[test]
    fn boolean_text_follows_its_first_character() {
        for text in [
            "true", "T", "yes", "Y", "1", "9 lives", "on", "ON", "Enabled",
        ] {
            assert!(boolean(text), "{text:?}");
        }
        for text in [
            "", "0", "0.5", "-1", " true", "false", "no", "off", "once", "disabled",
        ] {
            assert!(!boolean(text), "{text:?}");
        }
    }
}
